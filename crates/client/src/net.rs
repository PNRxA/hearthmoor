//! The connection, on its own thread. Dials (after starting the server itself for solo games), says hello, passes
//! messages both ways and, once we are playing, comes back by itself after a drop.

use crate::{
    address::Address,
    online::{Doubt, Invitation, OPEN_GAME_PLAYERS, said, said_when_missed},
    packs::{Cargo, Luggage, Next, Progress},
};
use futures_util::{SinkExt, StreamExt};
use hm_protocol::*;
use hm_server::{Door, ServerConfig, ServerHandle, Tuning, online::Error, patient::Patient, sigpipe};
use hm_words::{known, mark, say};
use lilypad::JoinStatus;
use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
        mpsc,
    },
    thread::JoinHandle,
    time::Duration,
};
use tokio::{
    net::TcpStream,
    sync::{
        Notify,
        mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    },
    time::{Instant, sleep, timeout},
};
use tokio_tungstenite::{
    Connector, MaybeTlsStream, WebSocketStream, client_async_tls_with_config,
    tungstenite::{self, Message, protocol::WebSocketConfig},
};

const DIAL_TIMEOUT: Duration = Duration::from_secs(10);
/// How often we make sure the other side is still there, and how long it may stay silent.
const HEARTBEAT: Duration = Duration::from_secs(2);
/// A new connection is much quicker than an old one waiting for its lost packets, and nobody notices the difference.
const SILENCE: Duration = Duration::from_secs(8);
/// As many heartbeats without an answer mean that even the server in our own game is gone.
const SILENT_BEATS: u32 = 4;
const FIRST_RETRY: Duration = Duration::from_millis(250);
const MAX_RETRY: Duration = Duration::from_secs(5);
/// Long enough for a server to be updated.
const GIVE_UP: Duration = Duration::from_secs(600);
/// A server may briefly refuse us while it still holds our dead connection.
const MAX_REFUSALS: u32 = 4;
/// How long to wait for the reason, when a world that we joined with a code is suddenly gone.
const REASON_TIME: Duration = Duration::from_millis(1500);
/// Between two attempts to find such a world again. The Lilypad server counts them.
const REJOIN: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });
/// How long to look for a friend who is gone without a goodbye. Their code dies with their game, so if it is not a line that was down
/// for a moment, nobody will ever come back under it.
const FRIEND_GIVE_UP: Duration = Duration::from_secs(if cfg!(test) { 20 } else { 120 });
/// By then even a friend whose router has started again has told the Lilypad server that they are there. If it does not know their
/// code, it never will.
const FRIEND_MISSED: Duration = Duration::from_secs(if cfg!(test) { 4 } else { 60 });
const GONE: &str = mark!("The connection was lost");
const PART_TIMEOUT: Duration = Duration::from_millis(500);
/// What may wait for the main thread, in bytes. From there on we stop listening until half of it is dealt with, and a server that never
/// stops talking is stuck. Ours gives up on a player with 4 MB under way.
const BACKLOG: usize = if cfg!(test) { 64 * 1024 } else { 32 * 1024 * 1024 };
/// What a message takes up beyond its bytes on the line, at least. Millions of them may say next to nothing.
const OVERHEAD: usize = 1024;

pub enum Target {
    Remote(Address),
    /// Somebody else's world, found with a code. The way to it leads through this computer, which means nothing: it is as remote as
    /// any other.
    Code(Arc<Invitation>),
    /// Run the server ourselves, and join it without stopping at the lobby.
    Solo {
        config: Box<ServerConfig>,
        open: bool,
        /// How many times faster than usual the world runs. For tests.
        lapse: u32,
    },
}

pub struct Session {
    pub target: Target,
    /// For [`Target::Code`] without a token, which depends on what the server has to say first.
    pub hello: Hello,
    /// Where mods from other servers are kept.
    pub shelf: Option<PathBuf>,
}

#[derive(Debug)]
pub enum Event {
    /// Our own server is up, and friends can reach it at this address.
    Hosting(Door, Option<SocketAddr>),
    /// Mods are on their way. The lobby follows once they are here.
    Fetching(Progress),
    /// The book to open before anything else is read. Always comes before the first lobby.
    Cargo(Box<Cargo>),
    Msg(ServerMsg),
    /// Dropped while playing, for this reason; trying to get back in.
    Reconnecting(String),
    /// It is over, for this reason.
    Ended(String),
}

/// What the main thread has not looked at yet.
#[derive(Default)]
struct Backlog {
    bytes: AtomicUsize,
    /// Half of it is empty again.
    room: Notify,
}

impl Backlog {
    fn is_full(&self) -> bool {
        self.bytes.load(SeqCst) >= BACKLOG
    }
    fn is_long(&self) -> bool {
        self.bytes.load(SeqCst) >= BACKLOG / 2
    }
    fn done(&self, bytes: usize) {
        let before = self.bytes.fetch_sub(bytes, SeqCst);
        if before >= BACKLOG / 2 && before - bytes < BACKLOG / 2 {
            self.room.notify_one();
        }
    }
}

/// Main-thread end of the connection. Dropping it leaves politely; for solo games that waits for the world to be saved.
pub struct Link {
    to_server: Option<UnboundedSender<ClientMsg>>,
    events: mpsc::Receiver<(Event, usize)>,
    backlog: Arc<Backlog>,
    thread: Option<JoinHandle<()>>,
    /// Dropping waits for the thread to finish.
    wait: bool,
}

impl Link {
    pub fn open(session: Session) -> Self {
        let solo = matches!(session.target, Target::Solo { .. });
        let (to_server, outgoing) = unbounded_channel();
        let (events_in, events) = mpsc::channel();
        let backlog = Arc::<Backlog>::default();
        let events_in = Events {
            to_main: events_in,
            backlog: backlog.clone(),
        };
        let thread = std::thread::Builder::new()
            .name("hearthmoor-net".into())
            .spawn(move || run(session, outgoing, events_in))
            .expect("the system can start a thread");
        Self {
            to_server: Some(to_server),
            events,
            backlog,
            thread: Some(thread),
            wait: solo,
        }
    }

    pub fn send(&self, msg: ClientMsg) {
        if let Some(tx) = &self.to_server {
            // Fails only once the thread is done, which `poll` reports.
            let _ = tx.send(msg);
        }
    }

    pub fn poll(&self) -> Option<Event> {
        match self.events.try_recv() {
            Ok((e, bytes)) => {
                self.backlog.done(bytes);
                Some(e)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Event::Ended(say!("The connection stopped unexpectedly"))),
        }
    }

    /// Leaves, and waits until the goodbye is out and the world saved.
    pub fn close(mut self) {
        self.wait = true;
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.to_server = None;
        if let Some(thread) = self.thread.take().filter(|_| self.wait) {
            let _ = thread.join();
        }
    }
}

/// Where the network thread puts what it hears.
struct Events {
    to_main: mpsc::Sender<(Event, usize)>,
    backlog: Arc<Backlog>,
}

impl Events {
    fn emit(&self, event: Event) {
        self.emit_big(event, 0);
    }
    /// For what was this long on the line.
    fn emit_big(&self, event: Event, bytes: usize) {
        let bytes = bytes + OVERHEAD;
        self.backlog.bytes.fetch_add(bytes, SeqCst);
        // Nobody listening means we are about to be told to stop.
        let _ = self.to_main.send((event, bytes));
    }
}

fn run(session: Session, outgoing: UnboundedReceiver<ClientMsg>, events: Events) {
    // Everything on this connection happens in this thread and those that it starts.
    sigpipe::block();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
    let runtime = match runtime {
        Ok(rt) => rt,
        Err(e) => {
            events.emit(Event::Ended(say!(
                "Could not start networking: {why}",
                why = e.to_string()
            )));
            return;
        }
    };
    let (way, server) = match session.target {
        Target::Remote(address) => (Way::Address(address), None),
        Target::Code(invitation) => (Way::Code(invitation), None),
        Target::Solo { config, open, lapse } => match host(*config, open, lapse) {
            Ok((server, open_at)) => {
                events.emit(Event::Hosting(server.door(), open_at));
                (Way::Address(loopback(server.addr)), Some(server))
            }
            Err(reason) => {
                events.emit(Event::Ended(reason));
                return;
            }
        },
    };
    let mut connection = Connection {
        ours: server.is_some(),
        auto_join: server.is_some(),
        way,
        expected: false,
        hello: session.hello,
        outgoing,
        events,
        playing: false,
        luggage: Luggage::new(session.shelf.filter(|_| server.is_none())),
        lobby: None,
    };
    let ended = runtime.block_on(connection.run());
    // Do not wait for a name lookup that is still going.
    runtime.shutdown_background();
    if let Some(server) = server {
        server.stop();
    }
    if let Some(reason) = ended {
        connection.events.emit(Event::Ended(reason));
    }
}

fn host(config: ServerConfig, open: bool, time_lapse: u32) -> Result<(ServerHandle, Option<SocketAddr>), String> {
    let tuning = Tuning {
        time_lapse,
        ..Tuning::default()
    };
    let server = hm_server::spawn_with(config, tuning)
        .map_err(|e| say!("Could not start the world: {why}", why = format!("{e:#}")))?;
    let open_at = open.then(|| open_to_friends(&server.door())).transpose()?;
    Ok((server, open_at))
}

/// Lets others on the network join our world. Prefers the usual port, which friends may leave out.
pub fn open_to_friends(door: &Door) -> Result<SocketAddr, String> {
    let open = |port| door.open((Ipv4Addr::UNSPECIFIED, port).into(), OPEN_GAME_PLAYERS);
    open(DEFAULT_PORT)
        .or_else(|_| open(0))
        .map_err(|e| say!("Could not open your world: {why}", why = format!("{e:#}")))
}

fn loopback(bound: SocketAddr) -> Address {
    Address {
        secure: false,
        host: if bound.is_ipv6() { "::1" } else { "127.0.0.1" }.into(),
        port: bound.port(),
        path: "/".into(),
    }
}

/// How we get to the server.
#[derive(Clone)]
enum Way {
    Address(Address),
    Code(Arc<Invitation>),
}

type Socket = WebSocketStream<MaybeTlsStream<Patient<TcpStream>>>;

enum End {
    /// We hung up.
    Left,
    /// No point in trying again.
    Final(String),
    /// The server went away for a moment.
    Closed(String),
    /// The server has said goodbye for good.
    Dismissed(String),
    /// Nobody is online with the code.
    Missing(String),
    Refused(String),
    Lost(String),
}

struct Connection {
    /// The server runs in our own game. When the computer sleeps, so does it.
    ours: bool,
    way: Way,
    /// The way to the host has ended, but they may be back, so it is worth looking for them again. Only with a code: an address stays
    /// where it is.
    expected: bool,
    hello: Hello,
    outgoing: UnboundedReceiver<ClientMsg>,
    events: Events,
    /// Enter with `JoinMode::Auto` instead of showing the lobby. True for solo games and when coming back.
    auto_join: bool,
    playing: bool,
    luggage: Luggage,
    /// The last one, while its packs are being fetched.
    lobby: Option<ServerMsg>,
}

impl Connection {
    /// Returns why it ended, or `None` if we left.
    async fn run(&mut self) -> Option<String> {
        let (mut dropped, mut retry, mut refusals) = (Instant::now(), FIRST_RETRY, 0);
        loop {
            let was_playing = std::mem::take(&mut self.playing);
            let end = self.attempt().await;
            let end = self.explained(end).await;
            let passing = matches!(&self.way, Way::Code(i) if !i.is_lasting());
            let patience = if passing { FRIEND_GIVE_UP } else { GIVE_UP };
            let (reason, refused) = match end {
                End::Missing(_) if was_playing && passing && dropped.elapsed() > FRIEND_MISSED => {
                    return Some(said_when_missed());
                }
                End::Left => return None,
                End::Final(reason) => return Some(reason),
                End::Refused(reason) => (reason, true),
                End::Dismissed(reason) => return Some(reason),
                End::Closed(reason) | End::Lost(reason) | End::Missing(reason) => (reason, false),
            };
            if self.playing {
                self.auto_join = true;
                (dropped, retry, refusals) = (Instant::now(), FIRST_RETRY, 0);
                self.events.emit(Event::Reconnecting(reason));
            } else if was_playing {
                refusals += refused as u32;
                retry = if self.expected {
                    REJOIN
                } else {
                    (retry * 2).min(MAX_RETRY)
                };
                if refusals >= MAX_REFUSALS || dropped.elapsed() > patience {
                    return Some(reason);
                }
                self.playing = true;
            } else {
                return Some(reason);
            }
            tokio::select! {
                _ = sleep(retry) => {}
                _ = hung_up(&mut self.outgoing) => return None,
            }
        }
    }

    /// With a code the way to the host can end, and then dialling again is pointless. Lilypad knows why, usually a moment later.
    async fn explained(&mut self, end: End) -> End {
        let Way::Code(invitation) = &self.way else { return end };
        if self.playing {
            // We were back in, so whatever was announced before is over.
            self.expected = false;
        }
        let ask = match &end {
            End::Closed(_) => {
                self.expected = true;
                false
            }
            End::Lost(_) => !self.expected,
            // Whoever is dismissed has heard why.
            _ => false,
        };
        if !ask {
            return end;
        }
        let over = tokio::select! {
            r = timeout(REASON_TIME, invitation.ended()) => r,
            _ = hung_up(&mut self.outgoing) => return End::Left,
        };
        match over {
            Err(_) => end,
            // A line that was down for longer than Lilypad waits, or a server that was killed.
            Ok(why) if self.auto_join || self.playing => {
                if is_final(&why) {
                    return End::Final(said(&why));
                }
                self.expected = true;
                End::Lost(said(&why))
            }
            Ok(why) => End::Final(said(&why)),
        }
    }

    /// One connection from dialling to its end. Sets `playing` once we are in.
    async fn attempt(&mut self) -> End {
        let way = self.way.clone();
        let reached = tokio::select! {
            r = reach(&way, self.expected, &self.hello) => r,
            _ = hung_up(&mut self.outgoing) => return End::Left,
        };
        let (mut socket, hello) = match reached {
            Ok(x) => x,
            Err(end) => return end,
        };
        let hello = encode(&ClientMsg::Hello(hello));
        if socket.send(Message::binary(hello)).await.is_err() {
            return End::Lost(known(GONE, &[]));
        }
        self.talk(&mut socket).await
    }

    async fn talk(&mut self, socket: &mut Socket) -> End {
        let mut heard = Instant::now();
        let (mut in_lobby, mut asked) = (false, false);
        self.luggage.start_over();
        let mut heartbeat = tokio::time::interval(HEARTBEAT);
        // After a sleep there is one beat, not all those that were slept through.
        heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut beats = 0;
        let lost = || End::Lost(known(GONE, &[]));
        // While the main thread is behind, nothing is read, so silence says nothing about the other side.
        let mut full = false;
        loop {
            full |= self.events.backlog.is_full();
            tokio::select! {
                _ = self.events.backlog.room.notified(), if full => {
                    full = self.events.backlog.is_long();
                    heard = Instant::now();
                    beats = 0;
                }
                frame = socket.next(), if !full => {
                    heard = Instant::now();
                    beats = 0;
                    let bytes = match frame {
                        Some(Ok(Message::Binary(bytes))) => bytes,
                        Some(Ok(Message::Close(_))) | None | Some(Err(_)) => return lost(),
                        Some(Ok(_)) => continue,
                    };
                    let size = bytes.len();
                    let Ok(mut msg) = decode::<ServerMsg>(&bytes) else {
                        return End::Final(say!("This server speaks a different version of Hearthmoor"));
                    };
                    bound(&mut msg);
                    let next = match &msg {
                        ServerMsg::Lobby(lobby) => self.luggage.lobby(&lobby.packs),
                        ServerMsg::PackPart { pack, part, bytes } => self.luggage.part(*pack, *part, bytes),
                        _ => Ok(Next::Ready(None)),
                    };
                    // The lobby waits until everything in it can be read.
                    if let ServerMsg::Lobby(_) = msg {
                        self.lobby = Some(msg.clone());
                    }
                    match next {
                        Err(reason) => return End::Final(reason),
                        Ok(Next::Ask(parts)) => {
                            self.events.emit(Event::Fetching(self.luggage.progress()));
                            for p in parts {
                                if !say(socket, &p).await {
                                    return lost();
                                }
                            }
                            continue;
                        }
                        Ok(Next::Ready(Some(cargo))) => {
                            self.events.emit(Event::Cargo(cargo));
                            let Some(lobby) = self.lobby.take() else { continue };
                            msg = lobby;
                        }
                        Ok(Next::Ready(None)) => {}
                    }
                    match msg {
                        // We make room for the whole map at once, so do not take a stranger's word for its size.
                        ServerMsg::Welcome { map_w, map_h, start, .. } if !is_map(map_w, map_h, start) => {
                            return End::Final(say!("The server sent something this game does not understand"));
                        }
                        // Later refusals leave us in the lobby to choose something else.
                        ServerMsg::Refused { reason } if self.auto_join || !in_lobby => {
                            return End::Refused(about_versions(&reason).unwrap_or(reason));
                        }
                        ServerMsg::Goodbye { reason, back_soon: true } => return End::Closed(reason),
                        ServerMsg::Goodbye { reason, .. } => return End::Dismissed(reason),
                        // The server repeats the lobby until we are in. Asking again would have us enter twice.
                        ServerMsg::Lobby(_) if self.auto_join && asked => {}
                        ServerMsg::Lobby(_) if self.auto_join => {
                            asked = true;
                            if !say(socket, &ClientMsg::Join(JoinMode::Auto)).await {
                                return lost();
                            }
                        }
                        msg => {
                            in_lobby |= matches!(msg, ServerMsg::Lobby(_));
                            self.playing |= matches!(msg, ServerMsg::Welcome { .. });
                            self.events.emit_big(Event::Msg(msg), size);
                        }
                    }
                }
                msg = self.outgoing.recv() => match msg {
                    // Orders given before a drop mean nothing to the new connection until we are back in.
                    Some(_) if self.auto_join && !self.playing => {}
                    Some(msg) => {
                        if !say(socket, &msg).await {
                            return lost();
                        }
                    }
                    None => {
                        let _ = timeout(PART_TIMEOUT, async {
                            socket.send(Message::binary(encode(&ClientMsg::Leave))).await?;
                            socket.close(None).await
                        }).await;
                        return End::Left;
                    }
                },
                _ = heartbeat.tick() => {
                    beats += 1;
                    if self.luggage.is_stuck() {
                        return End::Final(say!("The server did not send the mods that its world needs"));
                    }
                    let silent = if self.ours { beats > SILENT_BEATS } else { heard.elapsed() > SILENCE };
                    if silent && !full || !send(socket, Message::Ping(Default::default())).await {
                        return lost();
                    }
                }
            }
        }
    }
}

async fn say(socket: &mut Socket, msg: &ClientMsg) -> bool {
    send(socket, Message::binary(encode(msg))).await
}

/// Whether it is on its way. Somebody who takes nothing any more must not keep us from leaving.
async fn send(socket: &mut Socket, msg: Message) -> bool {
    matches!(timeout(SILENCE, socket.send(msg)).await, Ok(Ok(())))
}

fn is_map(w: u16, h: u16, start: TilePos) -> bool {
    let side = 1..=MAX_MAP_SIDE;
    side.contains(&w) && side.contains(&h) && start.x < w && start.y < h
}

/// Resolves when the main thread lets go. Drops messages meant for a connection that is not there.
async fn hung_up(outgoing: &mut UnboundedReceiver<ClientMsg>) {
    while outgoing.recv().await.is_some() {}
}

/// Nothing that waiting would change.
fn is_final(why: &Error) -> bool {
    matches!(
        why,
        Error::Kicked
            | Error::BadCode
            | Error::WrongGame
            | Error::VersionMismatch { .. }
            | Error::ServerNotTrusted
            | Error::BadServerAddress
    )
}

/// Who has to update, if that is why a server refuses us. Every version so far ends its own words with the two numbers.
fn about_versions(reason: &str) -> Option<String> {
    let (_, numbers) = reason.split_once("(Game protocol ")?;
    let (game, server) = numbers.trim_end_matches(')').split_once(", server ")?;
    let (game, server) = (game.parse::<u32>().ok()?, server.parse::<u32>().ok()?);
    match server.cmp(&game) {
        std::cmp::Ordering::Less => Some(say!(
            "This server is older than your game. Its owner has to update it before you can join."
        )),
        std::cmp::Ordering::Greater => Some(say!(
            "Your game is older than this server. Update your game, then you can join."
        )),
        std::cmp::Ordering::Equal => None,
    }
}

/// Gets us to the server, and says what to greet it with.
async fn reach(way: &Way, expected: bool, hello: &Hello) -> Result<(Socket, Hello), End> {
    let invitation = match way {
        Way::Address(address) => {
            return match timeout(DIAL_TIMEOUT, dial(address)).await {
                Ok(Ok(socket)) => Ok((socket, hello.clone())),
                Ok(Err(reason)) => Err(End::Lost(reason)),
                Err(_) => Err(End::Lost(say!(
                    "{address} did not answer in time",
                    address = address.to_string()
                ))),
            };
        }
        Way::Code(invitation) => invitation,
    };
    if expected && matches!(invitation.status(), JoinStatus::Ended(_)) {
        invitation.again().map_err(|e| End::Final(said(&e)))?;
    }
    let address = invitation.address().await.map_err(|e| match e {
        _ if is_final(&e) || !expected => End::Final(said(&e)),
        Error::CodeNotFound => End::Missing(said(&e)),
        _ => End::Lost(said(&e)),
    })?;
    // Whatever goes wrong now happens at an address that means nothing to anybody, so it is not mentioned.
    let lost = || End::Lost(known(GONE, &[]));
    let mut socket = timeout(DIAL_TIMEOUT, dial(&address))
        .await
        .map_err(|_| lost())?
        .map_err(|_| lost())?;
    let first = timeout(DIAL_TIMEOUT, socket.next()).await.map_err(|_| lost())?;
    let Some(Ok(Message::Binary(first))) = first else {
        return Err(lost());
    };
    let mut first = decode(&first);
    first.iter_mut().for_each(bound);
    let Ok(ServerMsg::Challenge {
        world,
        nonce,
        deed,
        lasting,
    }) = first
    else {
        return Err(End::Final(say!(
            "The server sent something this game does not understand"
        )));
    };
    let answer = invitation.answer(&world, &nonce, &deed, hello.password.as_deref(), lasting);
    let answer = answer.map_err(|e| match e {
        Doubt::NoHost => lost(),
        Doubt::Impostor => End::Final(
            say!("The world behind this code could not show which one it is, so your game told it nothing about you. Ask your friend for the code again."),
        ),
    })?;
    let hello = Hello {
        token: answer.key,
        signature: Some(answer.signature),
        // They may be somebody who only wants to hear it.
        password: None,
        watchword: answer.watchword,
        ..hello.clone()
    };
    Ok((socket, hello))
}

async fn dial(address: &Address) -> Result<Socket, String> {
    // A step of its own, because every system reports an unknown name in its own way, some with a code and some without.
    let found = tokio::net::lookup_host((address.host.as_str(), address.port)).await;
    let found: Vec<_> = found.map(Iterator::collect).unwrap_or_default();
    if found.is_empty() {
        return Err(say!(
            "There is no server called \"{name}\". Check the address, and that you are online.",
            name = address.host
        ));
    }
    let tcp = TcpStream::connect(&found[..]).await.map_err(|e| match e.kind() {
        io::ErrorKind::ConnectionRefused => {
            say!(
                "Nothing is running at {address}. Check the address, and that the game is open.",
                address = address.to_string()
            )
        }
        io::ErrorKind::TimedOut => say!("{address} did not answer in time", address = address.to_string()),
        io::ErrorKind::HostUnreachable | io::ErrorKind::NetworkUnreachable => {
            say!(
                "{address} cannot be reached from here. Are you online?",
                address = address.to_string()
            )
        }
        _ => say!(
            "Could not connect to {address}: {why}",
            address = address.to_string(),
            why = e.to_string()
        ),
    })?;
    let _ = tcp.set_nodelay(true);
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_SERVER_FRAME))
        .max_frame_size(Some(MAX_SERVER_FRAME));
    let connector = if address.secure { tls()? } else { Connector::Plain };
    let ws = client_async_tls_with_config(address.url(), Patient::new(tcp), Some(config), Some(connector)).await;
    ws.map(|(socket, _)| socket).map_err(|e| match e {
        tungstenite::Error::Url(_) | tungstenite::Error::HttpFormat(_) => {
            say!("{address} is not a server address", address = address.to_string())
        }
        tungstenite::Error::Io(_) | tungstenite::Error::Tls(_) if address.secure => {
            say!(
                "Could not make a secure connection to {address}",
                address = address.to_string()
            )
        }
        _ => say!(
            "Something answered at {address}, but it is not a Hearthmoor server",
            address = address.to_string()
        ),
    })
}

fn tls() -> Result<Connector, String> {
    #[allow(unused_mut)]
    let mut roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    #[cfg(test)]
    roots.add_parsable_certificates(tests::TRUSTED.get().cloned());
    // The suggested replacement needs a C toolchain with CMake on every platform we build for.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| say!("Secure connections are not available: {why}", why = e.to_string()))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Connector::Rustls(Arc::new(config)))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use hm_content::*;
    use tokio::net::TcpListener;

    fn session(port: u16) -> Session {
        Session {
            target: Target::Remote(Address::parse(&format!("127.0.0.1:{port}")).unwrap()),
            hello: Hello {
                version: PROTOCOL_VERSION,
                token: [1; 32],
                name: "Test".into(),
                culture: Culture::Aldermoor,
                password: None,
                signature: None,
                watchword: None,
            },
            shelf: None,
        }
    }

    pub fn next(link: &Link) -> Event {
        for _ in 0..1000 {
            match link.poll() {
                // Every world comes with one, usually of nothing.
                None | Some(Event::Cargo(_)) => {}
                Some(e) => return e,
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("nothing happened");
    }

    #[test]
    fn refusals_say_who_has_to_update() {
        // What version 0.1.0 of the server says to us, which speaks protocol 9.
        let old = "Your server is older than the game. Please update it. (Game protocol 10, server 9)";
        assert!(about_versions(old).unwrap().contains("Its owner has to update it"));
        let new = "Something new. (Game protocol 10, server 11)";
        assert!(about_versions(new).unwrap().contains("Update your game"));
        assert_eq!(about_versions("Wrong password"), None);
        assert_eq!(about_versions("(Game protocol ten, server 11)"), None);
    }

    struct Peer(WebSocketStream<TcpStream>);

    impl Peer {
        async fn accept(listener: &TcpListener) -> Self {
            let (tcp, _) = listener.accept().await.unwrap();
            let mut peer = Peer(tokio_tungstenite::accept_async(tcp).await.unwrap());
            assert!(matches!(peer.recv().await, ClientMsg::Hello(h) if h.token == [1; 32]));
            peer.send(ServerMsg::Lobby(Lobby {
                server_name: "S".into(),
                players: 0,
                max_players: 1,
                year: 1,
                season: Season::Spring,
                civs: vec![],
                yours: None,
                scenario: None,
                map: None,
                packs: vec![],
            }))
            .await;
            peer
        }
        async fn recv(&mut self) -> ClientMsg {
            loop {
                if let Message::Binary(b) = self.0.next().await.unwrap().unwrap() {
                    return decode(&b).unwrap();
                }
            }
        }
        async fn send(&mut self, msg: ServerMsg) {
            self.0.send(Message::binary(encode(&msg))).await.unwrap();
        }
        async fn welcome(&mut self) {
            let (player, civ, start) = Default::default();
            let (map_w, map_h) = (1, 1);
            let (host, resumed) = (false, false);
            self.send(ServerMsg::Welcome {
                player,
                civ,
                map_w,
                map_h,
                start,
                host,
                resumed,
            })
            .await;
        }
    }

    #[test]
    fn comes_back_after_a_drop_and_leaves_politely() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let link = Link::open(session(listener.local_addr().unwrap().port()));
        let server = rt.spawn(async move {
            let mut peer = Peer::accept(&listener).await;
            assert_eq!(peer.recv().await, ClientMsg::Join(JoinMode::NewCiv));
            peer.welcome().await;
            drop(peer);
            // Refused once, as if our old connection still lingered.
            let mut peer = Peer::accept(&listener).await;
            peer.send(ServerMsg::Refused { reason: "full".into() }).await;
            let mut peer = Peer::accept(&listener).await;
            assert_eq!(peer.recv().await, ClientMsg::Join(JoinMode::Auto));
            peer.welcome().await;
            assert_eq!(peer.recv().await, ClientMsg::SetSpeed(2));
            assert_eq!(peer.recv().await, ClientMsg::Leave);
        });
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Lobby(_))));
        link.send(ClientMsg::Join(JoinMode::NewCiv));
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        assert!(matches!(next(&link), Event::Reconnecting(_)));
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        link.send(ClientMsg::SetSpeed(2));
        link.close();
        rt.block_on(server).unwrap();
    }

    #[test]
    fn says_why_it_failed() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let port = listener.local_addr().unwrap().port();
        let refuse = rt.spawn(async move {
            let mut peer = Peer::accept(&listener).await;
            // Being turned down in the lobby is not the end.
            peer.send(ServerMsg::Refused {
                reason: "Declined".into(),
            })
            .await;
            peer.send(ServerMsg::Goodbye {
                reason: "Closing".into(),
                back_soon: false,
            })
            .await;
            // Hanging up with a ping unread would reset the connection and lose the goodbye.
            while let Some(Ok(_)) = peer.0.next().await {}
        });
        let link = Link::open(session(port));
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Lobby(_))));
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Refused { .. })));
        assert!(matches!(next(&link), Event::Ended(r) if r == "Closing"));
        rt.block_on(refuse).unwrap();
        // The listener is gone now.
        let link = Link::open(session(port));
        assert!(matches!(next(&link), Event::Ended(r) if hm_words::english(&r).starts_with("Nothing is running")));
    }

    #[test]
    fn impossible_maps_end_the_connection() {
        let at = TilePos::new;
        assert!(is_map(MAX_MAP_SIDE, 1, at(MAX_MAP_SIDE - 1, 0)));
        assert!(!is_map(MAX_MAP_SIDE + 1, 1, at(0, 0)) && !is_map(1, 0, at(0, 0)) && !is_map(9, 9, at(0, 9)));

        let rt = tokio::runtime::Runtime::new().unwrap();
        let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let link = Link::open(session(listener.local_addr().unwrap().port()));
        rt.spawn(async move {
            let mut peer = Peer::accept(&listener).await;
            let (player, civ, start) = Default::default();
            peer.send(ServerMsg::Welcome {
                player,
                civ,
                map_w: u16::MAX,
                map_h: u16::MAX,
                start,
                host: false,
                resumed: false,
            })
            .await;
            while let Some(Ok(_)) = peer.0.next().await {}
        });
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Lobby(_))));
        assert!(matches!(next(&link), Event::Ended(r) if r.contains("does not understand")));
    }

    #[test]
    fn unknown_host() {
        let mut s = session(1);
        s.target = Target::Remote(Address::parse("no-such-host.invalid").unwrap());
        assert!(matches!(next(&Link::open(s)), Event::Ended(r) if r.contains("no server called")));
    }

    /// A certificate authority that exists only in this test run.
    pub static TRUSTED: std::sync::OnceLock<rustls::pki_types::CertificateDer<'static>> = std::sync::OnceLock::new();

    /// A reverse proxy with TLS in front of `backend`, like the one docs/HOSTING.md suggests. Returns its port and
    /// the authority behind its certificate.
    async fn tls_proxy(backend: SocketAddr) -> (u16, rustls::pki_types::CertificateDer<'static>) {
        use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};
        let ca_key = KeyPair::generate().unwrap();
        let mut ca = CertificateParams::new(vec![]).unwrap();
        ca.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let root = ca.self_signed(&ca_key).unwrap().der().clone();
        let key = KeyPair::generate().unwrap();
        let leaf = CertificateParams::new(vec!["localhost".into()]).unwrap();
        let leaf = leaf.signed_by(&key, &Issuer::new(ca, ca_key)).unwrap();
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![leaf.der().clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
            )
            .unwrap();
        let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                let acceptor = acceptor.clone();
                tokio::spawn(async move {
                    let Ok(mut outside) = acceptor.accept(tcp).await else {
                        return;
                    };
                    let mut inside = TcpStream::connect(backend).await.unwrap();
                    let _ = tokio::io::copy_bidirectional(&mut outside, &mut inside).await;
                });
            }
        });
        (port, root)
    }

    #[test]
    fn plays_through_a_tls_proxy_it_trusts() {
        let server = hm_server::spawn(ServerConfig {
            bind: (Ipv4Addr::LOCALHOST, 0).into(),
            sim: hm_server::SimConfig {
                width: 128,
                height: 128,
                ai_civs: 1,
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
        let rt = tokio::runtime::Runtime::new().unwrap();
        let (port, root) = rt.block_on(tls_proxy(server.addr));
        TRUSTED.set(root).unwrap();
        let (untrusted, _) = rt.block_on(tls_proxy(server.addr));
        let secure = |port| {
            let mut s = session(port);
            s.target = Target::Remote(Address::parse(&format!("wss://localhost:{port}")).unwrap());
            Link::open(s)
        };

        let link = secure(port);
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Lobby(_))));
        link.send(ClientMsg::Join(JoinMode::Auto));
        let mut seen = 0;
        while seen < 20 {
            match next(&link) {
                Event::Msg(_) => seen += 1,
                e => panic!("{e:?}"),
            }
        }
        link.close();

        // Somebody else's certificate, or none at all, ends the matter before we say who we are.
        for port in [untrusted, server.addr.port()] {
            let refused = next(&secure(port));
            assert!(
                matches!(&refused, Event::Ended(r) if r.contains("secure connection")),
                "{refused:?}"
            );
        }
    }

    /// Its messages wait where they are, instead of in our memory. None is lost, and we can still speak and leave.
    #[test]
    fn a_server_that_never_stops_talking_gets_stuck() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let link = Link::open(session(listener.local_addr().unwrap().port()));
        let chat = |n: usize| ServerMsg::MapPing {
            // Cut when it arrives. The sockets are full sooner that way.
            from: "x".repeat(4000),
            color: 0,
            at: Pos::new(n as f32, 0.0),
        };
        let talk = async move |peer: &mut Peer, mut n: usize| {
            while timeout(Duration::from_secs(1), peer.0.feed(Message::binary(encode(&chat(n)))))
                .await
                .is_ok()
            {
                n += 1;
                assert!(n < 10_000_000, "never stuck");
            }
            n
        };
        let (stuck, heard_it) = mpsc::channel();
        let (go_on, went_on) = tokio::sync::oneshot::channel();
        let server = rt.spawn(async move {
            let mut peer = Peer::accept(&listener).await;
            assert_eq!(peer.recv().await, ClientMsg::Join(JoinMode::Auto));
            peer.welcome().await;
            let n = talk(&mut peer, 0).await;
            stuck.send(n).unwrap();
            assert_eq!(peer.recv().await, ClientMsg::SetSpeed(1), "heard while nothing is read");
            went_on.await.unwrap();
            peer.0.flush().await.unwrap();
            peer.send(ServerMsg::Pong { nonce: 7 }).await;
            stuck.send(talk(&mut peer, n).await).unwrap();
            // The goodbye, unless the system throws it away: we hang up on a line that is full of what we have not read.
            while let Some(Ok(m)) = peer.0.next().await {
                if let Message::Binary(b) = m {
                    assert_eq!(decode::<ClientMsg>(&b).unwrap(), ClientMsg::Leave);
                }
            }
        });
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Lobby(_))));
        link.send(ClientMsg::Join(JoinMode::Auto));
        let most = heard_it.recv_timeout(Duration::from_secs(60)).unwrap();
        // In between there are the sockets of the system, which hold millions of bytes.
        let waiting = || link.backlog.bytes.load(SeqCst);
        assert!((BACKLOG..BACKLOG + 2 * OVERHEAD).contains(&waiting()), "{}", waiting());
        // Longer than a server may be silent.
        std::thread::sleep(SILENCE + 2 * HEARTBEAT);
        link.send(ClientMsg::SetSpeed(1));
        go_on.send(()).unwrap();
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        for i in 0..most {
            match next(&link) {
                Event::Msg(ServerMsg::MapPing { at, .. }) => assert_eq!(at.x, i as f32),
                e => panic!("{e:?} after {i} of {most}"),
            }
        }
        // The one that did not go out in time has gone out since, or not.
        while !matches!(next(&link), Event::Msg(ServerMsg::Pong { nonce: 7 })) {}

        heard_it.recv_timeout(Duration::from_secs(60)).unwrap();
        let start = Instant::now();
        link.close();
        assert!(start.elapsed() < Duration::from_secs(2), "{:?}", start.elapsed());
        rt.block_on(server).unwrap();
    }

    /// The server gives up on us at some point. We hear of it when we get there, and go back.
    #[test]
    fn comes_back_after_being_too_slow() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let link = Link::open(session(listener.local_addr().unwrap().port()));
        let (gone, is_gone) = mpsc::channel();
        let server = rt.spawn(async move {
            let mut peer = Peer::accept(&listener).await;
            peer.recv().await;
            peer.welcome().await;
            let no = || {
                Message::binary(encode(&ServerMsg::Refused {
                    reason: "No".repeat(2000),
                }))
            };
            while matches!(timeout(Duration::from_secs(1), peer.0.feed(no())).await, Ok(Ok(()))) {}
            drop(peer);
            gone.send(()).unwrap();
            let mut peer = Peer::accept(&listener).await;
            assert_eq!(peer.recv().await, ClientMsg::Join(JoinMode::Auto));
            peer.welcome().await;
        });
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Lobby(_))));
        link.send(ClientMsg::Join(JoinMode::NewCiv));
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        is_gone.recv_timeout(Duration::from_secs(60)).unwrap();
        loop {
            match next(&link) {
                Event::Msg(ServerMsg::Refused { .. }) => {}
                Event::Reconnecting(_) => break,
                e => panic!("{e:?}"),
            }
        }
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        rt.block_on(server).unwrap();
    }

    /// A computer that is busy for long is no reason to lose the world. What it has missed by then is not told one by one.
    #[test]
    fn an_honest_server_waits_for_a_slow_game() {
        let server = hm_server::spawn(ServerConfig {
            bind: (Ipv4Addr::LOCALHOST, 0).into(),
            ..Default::default()
        })
        .unwrap();
        let link = Link::open(session(server.addr.port()));
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Lobby(_))));
        link.send(ClientMsg::Join(JoinMode::Auto));
        let start = Instant::now();
        while !link.backlog.is_full() {
            assert!(start.elapsed() < Duration::from_secs(60), "not much to say");
            std::thread::sleep(Duration::from_millis(100));
        }
        std::thread::sleep(SILENCE + 3 * HEARTBEAT);
        assert!(link.backlog.bytes.load(SeqCst) < BACKLOG + MAX_SERVER_FRAME);
        // Everything is there, and then it goes on as if nothing had been.
        link.send(ClientMsg::Chat {
            channel: ChatChannel::World,
            text: "Back".into(),
        });
        let (mut welcome, mut n) = (0, 0);
        loop {
            match next(&link) {
                Event::Msg(ServerMsg::Welcome { .. }) => welcome += 1,
                Event::Msg(ServerMsg::Chat { text, .. }) if text == "Back" => break,
                Event::Msg(_) => n += 1,
                e => panic!("{e:?}"),
            }
        }
        assert_eq!(welcome, 1);
        assert!(n < 5_000, "{n} old messages");
    }

    #[test]
    fn asks_to_enter_once_however_often_the_lobby_comes() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let listener = rt.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
        let link = Link::open(session(listener.local_addr().unwrap().port()));
        let lobby = || {
            ServerMsg::Lobby(Lobby {
                server_name: "S".into(),
                players: 0,
                max_players: 1,
                year: 1,
                season: Season::Spring,
                civs: vec![],
                yours: None,
                scenario: None,
                map: None,
                packs: vec![],
            })
        };
        let server = rt.spawn(async move {
            let mut peer = Peer::accept(&listener).await;
            peer.recv().await;
            peer.welcome().await;
            // Restarting: worth waiting for.
            peer.send(ServerMsg::Goodbye {
                reason: "Back soon".into(),
                back_soon: true,
            })
            .await;
            let mut peer = Peer::accept(&listener).await;
            peer.send(lobby()).await;
            peer.send(lobby()).await;
            assert_eq!(peer.recv().await, ClientMsg::Join(JoinMode::Auto));
            peer.welcome().await;
            assert_eq!(peer.recv().await, ClientMsg::SetSpeed(1), "and not another join");
        });
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Lobby(_))));
        link.send(ClientMsg::Join(JoinMode::NewCiv));
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        assert!(matches!(next(&link), Event::Reconnecting(r) if r == "Back soon"));
        assert!(matches!(next(&link), Event::Msg(ServerMsg::Welcome { .. })));
        link.send(ClientMsg::SetSpeed(1));
        rt.block_on(server).unwrap();
    }
}
