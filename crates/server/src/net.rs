//! Sockets: accepting, handshakes, health checks and the two IO tasks behind every player.
//! Nothing here touches the world; messages go to the game loop through a bounded channel.

use crate::{
    Guests, Shared,
    flow::Flow,
    proof::{Watchword, has_signed},
    save::TokenHash,
    text::Bucket,
};
use anyhow::Context;
use futures_util::{SinkExt, StreamExt, stream::SplitSink, stream::SplitStream};
use hm_protocol::*;
use hm_words::{known, mark, say};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io::Cursor,
    net::{IpAddr, Ipv6Addr, SocketAddr},
    sync::{
        Arc, Mutex, Once,
        atomic::{AtomicU16, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::{Semaphore, mpsc},
    time::{sleep, timeout},
};
use tokio_tungstenite::{
    WebSocketStream, accept_async_with_config,
    tungstenite::{self, Bytes, Message, protocol::WebSocketConfig},
};
use tokio_util::sync::CancellationToken;

pub type ConnId = u64;

/// Longest HTTP request head we are willing to read.
const MAX_HEAD: usize = 8 * 1024;
/// Messages that may wait for a client, and their total size, before it is considered lost.
const QUEUE_MESSAGES: usize = 1024;
const QUEUE_BYTES: u64 = 4 * 1024 * 1024;
/// How often to see whether it is time for a ping.
const PULSE: Duration = Duration::from_millis(100);
/// Connections that one guest may have. One to play, one that is dead but not known to be, and one to spare.
const GUEST_CONNECTIONS: u32 = 3;
/// How long a client may take to hang up after our goodbye. Those who hear it do so at once. This is for those who are behind: if we
/// closed the socket before, their next word would make the system drop what is still under way to them, the goodbye with it.
const LINGER: Duration = Duration::from_secs(5);
/// Longest list a single order may carry.
const MAX_LIST: usize = 1024;

pub enum ToGame {
    Hello {
        conn: ConnId,
        hello: Greeting,
    },
    Msg(ConnId, ClientMsg),
    Gone(ConnId),
    /// Whoever has come from this stand-in address is not welcome any more.
    Banish(IpAddr),
    /// Whoever is only at the door and came from this stand-in address has to go, because there is no room.
    ShowOut(IpAddr),
    /// The door for guests closes, for this reason.
    Dismiss(String),
}

/// A client that passed version and password checks.
pub struct Greeting {
    pub token: TokenHash,
    pub name: String,
    pub culture: hm_content::Culture,
    pub peer: Peer,
    pub out: Outbox,
    pub ping_ms: Arc<AtomicU16>,
}

/// Where a connection really comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peer {
    pub ip: IpAddr,
    /// The player whose own game runs this server, or someone else on their machine. Never on a dedicated server:
    /// there a tunnel or a proxy that does not say so would make strangers look local.
    pub local: bool,
    /// Came with a code, through [`crate::online`].
    pub guest: bool,
}

/// Who comes in through a listener.
pub enum Entrance {
    /// Players on this computer or the network, and a reverse proxy if the settings say so. Addresses are what they seem.
    Ordinary,
    /// Strangers whom something on this computer passes on. They all seem to come from this computer. Nobody here is local, and
    /// no header is believed, whatever the settings say.
    Guests(Guests),
}

/// Somebody at the door, by the only address that anything may look at from here on.
struct Caller<'a> {
    ip: IpAddr,
    guests: Option<&'a Guests>,
}

/// What a guest has to answer.
struct Riddle<'a> {
    world: [u8; 32],
    nonce: [u8; 32],
    guests: &'a Guests,
}

pub fn random<const N: usize>() -> Option<[u8; N]> {
    use ring::rand::SecureRandom;
    let mut bytes = [0; N];
    ring::rand::SystemRandom::new().fill(&mut bytes).ok()?;
    Some(bytes)
}

/// Queue to one client. Sending never blocks: a client that lets it overflow is disconnected.
#[derive(Clone)]
pub struct Outbox {
    tx: mpsc::Sender<Message>,
    flow: Arc<Flow>,
    kill: CancellationToken,
}

impl Outbox {
    pub fn new() -> (Self, mpsc::Receiver<Message>) {
        let (tx, rx) = mpsc::channel(QUEUE_MESSAGES);
        let out = Self {
            tx,
            flow: Arc::default(),
            kill: CancellationToken::new(),
        };
        (out, rx)
    }

    pub fn send(&self, msg: &ServerMsg) {
        self.send_bytes(encode(msg).into());
    }

    pub fn send_bytes(&self, bytes: Bytes) {
        let len = bytes.len();
        if self.flow.queue(len) > QUEUE_BYTES || self.tx.try_send(Message::Binary(bytes)).is_err() {
            self.kill.cancel();
        }
    }

    /// The client gets no news of the world until it has caught up.
    pub fn congested(&self) -> bool {
        self.room() == 0
    }

    /// Bytes that can be sent without making the client fall behind.
    pub fn room(&self) -> usize {
        self.flow.room(Instant::now())
    }

    /// To be called when the client has been sent the newest state, see [`Flow::told`].
    pub fn told(&self) {
        self.flow.told(Instant::now());
    }

    /// Closes the connection once everything queued has been sent.
    pub fn close(&self) {
        self.flow.finish();
        if self.tx.try_send(Message::Close(None)).is_err() {
            self.kill.cancel();
        }
    }

    /// Hangs up for good.
    pub fn goodbye(&self, reason: &str) {
        self.hang_up(reason, false);
    }

    /// Hangs up; `back_soon` asks the client to keep trying to come back.
    pub fn hang_up(&self, reason: &str, back_soon: bool) {
        self.flow.finish();
        self.send(&ServerMsg::Goodbye {
            reason: reason.into(),
            back_soon,
        });
        self.close();
    }

    pub async fn closed(&self) {
        self.tx.closed().await;
    }
}

/// Connections per address, so that one stranger cannot use up all the seats.
#[derive(Default)]
pub struct IpCounts(Mutex<HashMap<IpAddr, u32>>);

struct IpGuard<'a>(&'a IpCounts, IpAddr);

impl IpCounts {
    fn enter(&self, ip: IpAddr, limit: u32) -> Option<IpGuard<'_>> {
        let ip = subnet(ip);
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let n = map.entry(ip).or_default();
        (*n < limit).then(|| {
            *n += 1;
            IpGuard(self, ip)
        })
    }
}

impl IpCounts {
    pub fn has(&self, ip: IpAddr) -> bool {
        let map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        map.contains_key(&subnet(ip))
    }
}

impl Drop for IpGuard<'_> {
    fn drop(&mut self) {
        let mut map = self.0.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = map.get_mut(&self.1) {
            *n -= 1;
            if *n == 0 {
                map.remove(&self.1);
            }
        }
    }
}

/// IPv6 customers usually own a whole /64, so count that as one address.
pub fn subnet(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => Ipv6Addr::from_bits(v6.to_bits() >> 64 << 64).into(),
        v4 => v4,
    }
}

pub async fn accept_loop(listener: TcpListener, entrance: Entrance, shared: Arc<Shared>, game: mpsc::Sender<ToGame>) {
    let entrance = Arc::new(entrance);
    let seats = match &*entrance {
        Entrance::Ordinary => shared.max_players.load(Relaxed) as usize * 2 + 64,
        // Everybody whom Lilypad lets in finds a place here, however many connections the others have.
        Entrance::Guests(g) => crate::online::max_guests(g.seats) * GUEST_CONNECTIONS as usize,
    };
    let seats = Arc::new(Semaphore::new(seats));
    loop {
        let Ok(seat) = seats.clone().acquire_owned().await else {
            return;
        };
        let (stream, addr) = match listener.accept().await {
            Ok(x) => x,
            Err(e) => {
                // Usually out of file descriptors; do not spin.
                tracing::warn!("accept failed: {e}");
                sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        let id: ConnId = shared.last_conn.fetch_add(1, Relaxed) + 1;
        // Now, while it is certain whose connection this is. The address they seem to have goes no further.
        let ip = entrance.address(addr);
        let (entrance, shared, game) = (entrance.clone(), shared.clone(), game.clone());
        tokio::spawn(async move {
            let _seat = seat;
            let caller = Caller {
                ip,
                guests: match &*entrance {
                    Entrance::Ordinary => None,
                    Entrance::Guests(g) => Some(g),
                },
            };
            if let Err(e) = connection(id, stream, caller, &shared, &game).await {
                tracing::debug!(%ip, "connection {id}: {e:#}");
            }
        });
    }
}

impl Entrance {
    fn address(&self, from: SocketAddr) -> IpAddr {
        match self {
            Entrance::Ordinary => from.ip(),
            Entrance::Guests(g) => (g.who)(from),
        }
        .to_canonical()
    }
}

async fn connection(
    id: ConnId,
    mut stream: TcpStream,
    caller: Caller<'_>,
    shared: &Shared,
    game: &mpsc::Sender<ToGame>,
) -> anyhow::Result<()> {
    let tuning = &shared.tuning;
    let (peer, guest) = (caller.ip, caller.guests.is_some());
    // Lilypad passes on whatever the guest sends, so for guests this header is only a claim.
    let trust_proxy = tuning.trust_proxy && !guest;
    let limit = match guest {
        true => tuning.connections_per_ip.min(GUEST_CONNECTIONS),
        false => tuning.connections_per_ip,
    };
    let limited = |ip| shared.ips.enter(ip, limit);
    let crowded = || anyhow::anyhow!("too many connections from this address");
    let _direct = match peer.is_loopback() && !guest || trust_proxy {
        true => None,
        false => Some(limited(peer).ok_or_else(crowded)?),
    };
    stream.set_nodelay(true)?;
    let deadline = Instant::now() + tuning.handshake_timeout;
    let head = timeout(tuning.handshake_timeout, read_head(&mut stream)).await??;
    let request = Request::parse(&head);

    if !request.upgrade {
        let body = shared.stats.json();
        let (status, body) = match request.path {
            "/healthz" => ("200 OK", body.as_str()),
            _ => (
                "404 Not Found",
                "This is a Hearthmoor game server. Connect with the game.\n",
            ),
        };
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            if status.starts_with('2') {
                "application/json"
            } else {
                "text/plain"
            },
            body.len(),
        );
        let body = if request.head_only { "" } else { body };
        timeout(tuning.handshake_timeout, async {
            stream.write_all((response + body).as_bytes()).await?;
            stream.shutdown().await
        })
        .await??;
        return Ok(());
    }
    if request.has_origin {
        // Only browsers send this. Without the check any web page could drive a game running on this machine.
        stream
            .write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .await?;
        anyhow::bail!("refused a web page");
    }

    if trust_proxy && request.forwarded_for.is_none() {
        static WARNING: Once = Once::new();
        WARNING.call_once(|| {
            tracing::warn!(
                "the proxy does not send X-Forwarded-For, so all players share the limits of one address; \
                 see docs/HOSTING.md"
            );
        });
    }
    let peer = Peer {
        ip: request.forwarded_for.filter(|_| trust_proxy).unwrap_or(peer),
        local: shared.solo && !guest && !tuning.trust_proxy && peer.is_loopback() && !request.forwarded,
        guest,
    };
    let _seat = match peer.local || _direct.is_some() {
        true => None,
        false => Some(limited(peer.ip).ok_or_else(crowded)?),
    };

    let (r, w) = stream.into_split();
    let stream = tokio::io::join(Cursor::new(head).chain(r), w);
    let config = WebSocketConfig::default()
        .read_buffer_size(8 * 1024)
        .write_buffer_size(16 * 1024)
        .max_message_size(Some(MAX_CLIENT_FRAME))
        .max_frame_size(Some(MAX_CLIENT_FRAME));
    let left = || deadline.saturating_duration_since(Instant::now());
    let ws = timeout(left(), accept_async_with_config(stream, Some(config))).await??;
    let (sink, mut source) = ws.split();
    let (out, mut queue) = Outbox::new();
    let ping_ms = Arc::new(AtomicU16::new(0));
    let kill = out.kill.clone();
    let flow = out.flow.clone();
    let ping_every = tuning.ping_interval;
    let stall = tuning.idle_timeout;
    let hung_up = CancellationToken::new();
    let peer_gone = hung_up.clone();
    let writer = tokio::spawn(async move {
        let done = tokio::select! {
            r = write_loop(sink, &mut queue, &flow, ping_every, stall) => r,
            () = kill.cancelled() => Err(anyhow::anyhow!("cut off")),
        };
        match done {
            // Let it hang up first.
            Ok(()) => drop(timeout(LINGER, peer_gone.cancelled()).await),
            Err(e) => tracing::debug!("connection {id}: {e:#}"),
        }
        drop(queue);
        kill.cancel();
    });

    let mut joined = false;
    let result = async {
        let riddle = match caller.guests {
            None => None,
            Some(guests) => Some(Riddle {
                world: shared.world.get().context("no world yet")?.number(),
                nonce: random().context("no random numbers")?,
                guests,
            }),
        };
        if let Some(r) = &riddle {
            out.send(&ServerMsg::Challenge {
                world: r.world,
                nonce: r.nonce,
                deed: r.deed(shared).context("not online")?,
                lasting: r.guests.lasting,
            });
        }
        let hello = tokio::select! {
            r = timeout(left(), next_binary(&mut source)) => r??,
            () = out.kill.cancelled() => return Ok(()),
        };
        // Every guest may guess as often as they like by coming again, so only so many of them at a time.
        let turn = match guest && shared.password.is_some() {
            true => Some(timeout(left(), shared.guesses.acquire()).await??),
            false => None,
        };
        let checked = match (&riddle, &shared.password) {
            (Some(r), Some(p)) => {
                let (p, world) = (p.clone(), r.world);
                // Slow by design, but only the first time.
                let key = tokio::task::spawn_blocking(move || p.key(&world)).await?;
                check_hello(&hello, shared, Some((r, Some(&key))))
            }
            (r, _) => check_hello(&hello, shared, r.as_ref().map(|r| (r, None))),
        };
        let (token, hello) = match checked {
            Ok(x) => x,
            Err(reason) => {
                // Slows down password guessing.
                sleep(tuning.refusal_delay).await;
                out.send(&ServerMsg::Refused { reason });
                out.close();
                return Ok(());
            }
        };
        drop(turn);
        let hello = Greeting {
            token,
            name: hello.name,
            culture: hello.culture,
            peer,
            out: out.clone(),
            ping_ms: ping_ms.clone(),
        };
        tracing::debug!("connection {id} from {} says hello", peer.ip);
        game.send(ToGame::Hello { conn: id, hello }).await?;
        joined = true;
        read_loop(id, &mut source, &out, game, &ping_ms, stall).await
    }
    .await;
    if joined {
        let _ = game.send(ToGame::Gone(id)).await;
    }
    if result.is_err() {
        out.close();
    }
    // If it was us who ended it, the client may still be talking. What it says is of no interest, but has to be read, or closing the
    // socket would reset the connection.
    let hear_out = async {
        while let Some(Ok(_)) = source.next().await {}
        hung_up.cancel();
        std::future::pending::<()>().await;
    };
    // The writer stops by itself after a close; do not wait forever for a dead peer.
    let abort = writer.abort_handle();
    tokio::select! {
        r = timeout(LINGER + Duration::from_secs(1), writer) => if r.is_err() { abort.abort() },
        () = hear_out => {}
    }
    result
}

type Source<S> = SplitStream<WebSocketStream<S>>;

async fn next_binary<S: AsyncRead + AsyncWrite + Unpin>(source: &mut Source<S>) -> anyhow::Result<Bytes> {
    loop {
        match source.next().await {
            Some(Ok(Message::Binary(b))) => return Ok(b),
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
            Some(Ok(Message::Text(_) | Message::Frame(_))) => anyhow::bail!("unexpected frame"),
            Some(Ok(Message::Close(_))) | None => anyhow::bail!("closed"),
            Some(Err(e)) => return Err(e.into()),
        }
    }
}

/// The next frame, unless none comes for `idle`. Time is counted in short naps, so that a computer that was put to sleep, and
/// this server with it, does not wake up to find everybody timed out: however long it slept, that was one nap.
async fn quiet<S: AsyncRead + AsyncWrite + Unpin>(
    idle: Duration,
    source: &mut Source<S>,
) -> anyhow::Result<Option<Result<Message, tungstenite::Error>>> {
    const NAPS: u32 = 10;
    for _ in 0..NAPS {
        if let Ok(frame) = timeout(idle / NAPS, source.next()).await {
            return Ok(frame);
        }
    }
    anyhow::bail!("nothing heard for {} seconds", idle.as_secs())
}

async fn read_loop<S: AsyncRead + AsyncWrite + Unpin>(
    id: ConnId,
    source: &mut Source<S>,
    out: &Outbox,
    game: &mpsc::Sender<ToGame>,
    ping_ms: &AtomicU16,
    idle: Duration,
) -> anyhow::Result<()> {
    // Any frame at all, and orders weighted by size. Generous enough for painting roads and houses.
    let mut frames = Bucket::new(200.0, 1000.0);
    let mut orders = Bucket::new(60.0, 300.0);
    loop {
        let frame = tokio::select! {
            f = quiet(idle, source) => f?,
            () = out.kill.cancelled() => return Ok(()),
        };
        if !frames.take(1.0) {
            out.goodbye(&say!("Your game is sending too much"));
            return Ok(());
        }
        let bytes = match frame {
            None | Some(Ok(Message::Close(_))) => return Ok(()),
            Some(Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed)) => return Ok(()),
            Some(Err(e)) => return Err(e.into()),
            Some(Ok(Message::Pong(number))) => {
                let number = number[..].try_into().map(u64::from_le_bytes);
                if let Some(took) = number.ok().and_then(|n| out.flow.answer(n, Instant::now())) {
                    ping_ms.store(took.as_millis().min(9999) as u16, Relaxed);
                }
                continue;
            }
            Some(Ok(Message::Binary(b))) => b,
            Some(Ok(Message::Ping(_))) => continue,
            Some(Ok(_)) => {
                out.goodbye(&say!("Your game sent something this server does not understand"));
                return Ok(());
            }
        };
        match decode::<ClientMsg>(&bytes) {
            Err(e) => {
                tracing::debug!("connection {id}: {e}");
                out.goodbye(&say!("Your game sent something this server does not understand"));
                return Ok(());
            }
            Ok(ClientMsg::Ping { nonce }) => out.send(&ServerMsg::Pong { nonce }),
            Ok(ClientMsg::Command { seq, command }) => {
                let result = match vet(&command) {
                    Some(len) if orders.take(1.0 + len as f32 / 32.0) => {
                        game.send(ToGame::Msg(id, ClientMsg::Command { seq, command })).await?;
                        continue;
                    }
                    Some(_) => CommandError::NotNow,
                    None => CommandError::Invalid,
                };
                out.send(&ServerMsg::CommandResult {
                    seq,
                    result: Err(result),
                });
            }
            // Cosmetic, so drop it when busy.
            Ok(msg @ ClientMsg::Cursor { .. }) => drop(game.try_send(ToGame::Msg(id, msg))),
            Ok(msg) => game.send(ToGame::Msg(id, msg)).await?,
        }
    }
}

async fn write_loop<S: AsyncRead + AsyncWrite + Unpin>(
    mut sink: SplitSink<WebSocketStream<S>, Message>,
    queue: &mut mpsc::Receiver<Message>,
    flow: &Flow,
    ping_every: Duration,
    stall: Duration,
) -> anyhow::Result<()> {
    let mut pulse = tokio::time::interval(PULSE);
    pulse.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let ping = || {
        let number = flow.ask(Instant::now(), ping_every)?;
        Some(Message::Ping(number.to_le_bytes().to_vec().into()))
    };
    loop {
        let mut next = tokio::select! {
            m = queue.recv() => m,
            _ = pulse.tick() => match ping() {
                Some(ping) => Some(ping),
                None => continue,
            },
        };
        if next.is_none() {
            next = Some(Message::Close(None));
        }
        let mut sent = 0;
        while let Some(msg) = next {
            let closing = msg.is_close();
            if msg.is_binary() {
                sent += msg.len();
            }
            timeout(stall, sink.feed(msg)).await??;
            if closing {
                timeout(stall, sink.close()).await??;
                return Ok(());
            }
            next = queue.try_recv().ok();
        }
        flow.wrote(sent);
        // Right behind the news, so that the answer tells when that has arrived.
        if let Some(ping) = ping() {
            timeout(stall, sink.feed(ping)).await??;
        }
        timeout(stall, sink.flush()).await??;
    }
}

/// Whose seat this is, and what they said.
///
/// Guests come with a riddle, and with the key that the password of this world makes if it has one.
fn check_hello(
    frame: &[u8],
    shared: &Shared,
    riddle: Option<(&Riddle, Option<&Watchword>)>,
) -> Result<(TokenHash, Hello), String> {
    // The version leads the message, so it can be read even if the rest has changed shape.
    let version = match postcard::take_from_bytes::<(u32, u32)>(frame) {
        Ok(((0, version), _)) => version,
        _ => return Err("This does not look like a Hearthmoor client".into()),
    };
    if version != PROTOCOL_VERSION {
        let who = if version < PROTOCOL_VERSION {
            // In plain English: another version may not know how to read messages.
            "Your game is older than this server. Please update your game"
        } else {
            "This server is older than your game. Its owner has to update it"
        };
        // Newer games put it in their own words, and know the numbers by what stands before them.
        return Err(format!("{who}. (Game protocol {version}, server {PROTOCOL_VERSION})"));
    }
    let Ok(ClientMsg::Hello(hello)) = decode(frame) else {
        return Err(say!("Your game sent something this server does not understand"));
    };
    const WANTED: &str = mark!("This server needs a password");
    const WRONG: &str = mark!("Wrong password");
    let token = match riddle {
        None => {
            match (&shared.password, &hello.password) {
                (None, _) => {}
                (Some(want), Some(got)) if want.is(got) => {}
                (Some(_), None) => return Err(known(WANTED, &[])),
                (Some(_), Some(_)) => return Err(known(WRONG, &[])),
            }
            if hello.signature.is_some() {
                return Err(say!("Nobody has asked for a signature here"));
            }
            Sha256::digest(hello.token).into()
        }
        Some((r, key)) => {
            let token = r.solved(&hello)?;
            match (key, &hello.watchword) {
                (None, _) => {}
                (Some(key), Some(said)) if r.knows(key, said) => {}
                (Some(_), None) => return Err(known(WANTED, &[])),
                (Some(_), Some(_)) => return Err(known(WRONG, &[])),
            }
            token
        }
    };
    Ok((token, hello))
}

impl Riddle<'_> {
    /// Shows that this is the world it says it is, on our own key.
    fn deed(&self, shared: &Shared) -> Option<Vec<u8>> {
        Some(shared.world.get()?.sign(&deed(&self.world, &(self.guests.host)()?)))
    }

    fn knows(&self, key: &Watchword, said: &[u8]) -> bool {
        (self.guests.host)().is_some_and(|host| key.is(&watchword(&self.world, &self.nonce, &host), said))
    }

    /// The seats of guests belong to keys. A key is no secret, so its seat must never open to somebody who sends it as a token
    /// through the ordinary door: hence the extra words in the hash.
    fn solved(&self, hello: &Hello) -> Result<TokenHash, String> {
        let signature = hello.signature.as_deref().unwrap_or_default();
        // Our own key, never one that the guest names. A wrong answer is the end and not a new seat: somebody in between would
        // be glad of one.
        let fits = |host| has_signed(&hello.token, &oath(&self.world, &self.nonce, &host), signature);
        if !(self.guests.host)().is_some_and(fits) {
            return Err(say!(
                "This world could not make sure who you are. Check the code, and join again."
            ));
        }
        let mut hash = Sha256::new_with_prefix(b"hearthmoor guest key\0");
        hash.update(hello.token);
        Ok(hash.finalize().into())
    }
}

/// Rejects orders no honest client sends; otherwise returns the length of any list in it.
fn vet(cmd: &Command) -> Option<usize> {
    let finite = |p: &Pos| p.x.is_finite() && p.y.is_finite();
    let len = match cmd {
        Command::BuildRoad { tiles } | Command::RemoveRoad { tiles } | Command::BuildWall { tiles } => tiles.len(),
        Command::Move { units, to, .. } if finite(to) => units.len(),
        Command::Move { .. } => return None,
        Command::Disembark { ships, at, .. } if finite(at) => ships.len(),
        Command::Disembark { .. } => return None,
        Command::SetRally { at: Some(p), .. } if !finite(p) => return None,
        Command::AttackUnit { units, .. }
        | Command::AttackBuilding { units, .. }
        | Command::Stop { units }
        | Command::SetStance { units, .. }
        | Command::AutoExplore { units, .. }
        | Command::Embark { units, .. }
        | Command::Disband { units } => units.len(),
        Command::QueueResearch { techs } => techs.len(),
        Command::Propose {
            deal: Deal::Exchange { give, take },
            ..
        } => give.len() + take.len(),
        _ => 0,
    };
    (len <= MAX_LIST).then_some(len)
}

async fn read_head(stream: &mut TcpStream) -> anyhow::Result<Vec<u8>> {
    let mut head = Vec::with_capacity(1024);
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        anyhow::ensure!(head.len() < MAX_HEAD, "request too long");
        anyhow::ensure!(stream.read_buf(&mut head).await? > 0, "closed before a request");
        // Mostly TLS, from someone who typed wss://. Hanging up at once spares them the wait.
        anyhow::ensure!(head[0].is_ascii_alphabetic(), "not HTTP");
    }
    Ok(head)
}

/// The little we need to know about an HTTP request; tungstenite validates real handshakes itself.
#[derive(Default)]
struct Request<'a> {
    path: &'a str,
    head_only: bool,
    upgrade: bool,
    has_origin: bool,
    /// Came through a reverse proxy.
    forwarded: bool,
    /// Address the nearest proxy saw.
    forwarded_for: Option<IpAddr>,
}

impl<'a> Request<'a> {
    fn parse(head: &'a [u8]) -> Self {
        let mut r = Self::default();
        let head = head
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map_or(head, |end| &head[..end]);
        let mut lines = std::str::from_utf8(head).unwrap_or_default().split("\r\n");
        let mut first = lines.next().unwrap_or_default().split(' ');
        r.head_only = first.next() == Some("HEAD");
        r.path = first.next().unwrap_or_default();
        for (name, value) in lines.filter_map(|l| l.split_once(':')) {
            let value = value.trim();
            match name.to_ascii_lowercase().as_str() {
                "upgrade" => r.upgrade |= value.eq_ignore_ascii_case("websocket"),
                "origin" => r.has_origin = true,
                "forwarded" | "x-real-ip" | "via" => r.forwarded = true,
                "x-forwarded-for" => {
                    r.forwarded = true;
                    r.forwarded_for = value.rsplit(',').next().and_then(|ip| ip.trim().parse().ok());
                }
                _ => {}
            }
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests() {
        let r =
            Request::parse(b"GET / HTTP/1.1\r\nUPGRADE: WebSocket\r\nX-Forwarded-For: 1.1.1.1, 2.2.2.2\r\n\r\njunk");
        assert!(r.upgrade && r.forwarded && !r.has_origin);
        assert_eq!(r.forwarded_for, Some([2, 2, 2, 2].into()));
        assert_eq!(Request::parse(b"HEAD /healthz HTTP/1.1\r\n\r\n").path, "/healthz");
        Request::parse(b"\xff\xfe\r\n\r\n");
    }

    #[test]
    fn hostile_orders() {
        let at = Pos::new(f32::NAN, 0.0);
        assert_eq!(
            vet(&Command::Move {
                units: vec![],
                to: at,
                attack: false
            }),
            None
        );
        assert_eq!(
            vet(&Command::BuildRoad {
                tiles: vec![TilePos::default(); MAX_LIST + 1]
            }),
            None
        );
        assert_eq!(
            vet(&Command::BuildRoad {
                tiles: vec![TilePos::default(); 9]
            }),
            Some(9)
        );
    }

    #[test]
    fn overflowing_clients_are_cut_off() {
        let (out, _queue) = Outbox::new();
        out.send_bytes(vec![0; out.room() - 1].into());
        assert!(!out.congested());
        out.send_bytes(vec![0; 1].into());
        assert!(out.congested() && !out.kill.is_cancelled());
        for _ in 0..QUEUE_MESSAGES {
            out.send_bytes(Bytes::new());
        }
        assert!(out.kill.is_cancelled());

        let (out, _queue) = Outbox::new();
        out.send_bytes(vec![0; QUEUE_BYTES as usize + 1].into());
        assert!(out.kill.is_cancelled());
    }

    #[test]
    fn addresses() {
        let counts = IpCounts::default();
        let a: IpAddr = "2001:db8::1".parse().unwrap();
        let b: IpAddr = "2001:db8::2".parse().unwrap();
        let guard = counts.enter(a, 1).unwrap();
        assert!(counts.enter(b, 1).is_none(), "same /64");
        drop(guard);
        assert!(counts.enter(b, 1).is_some());
        assert_eq!(subnet("::ffff:1.2.3.4".parse().unwrap()), IpAddr::from([1, 2, 3, 4]));
    }
}
