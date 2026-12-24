//! Authoritative Hearthmoor server: one shared world, players dropping in and out.
//!
//! One loop owns the simulation, sessions and replication ([`game`]); sockets live in their own tasks
//! ([`net`]) and talk to it through bounded queues. The game client embeds this crate for solo play.

mod away;
pub mod control;
mod flow;
mod game;
mod kept;
mod net;
pub mod online;
pub mod patient;
pub mod proof;
mod save;
pub mod sigpipe;
mod text;
mod view;

pub use hm_mods::{Library, Loadout};
pub use hm_sim::{Rules, SimConfig};
pub use text::in_english;

use anyhow::{Context, Result};
use hm_words::say;
use save::TokenHash;
use std::{
    collections::HashSet,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicU32, AtomicU64, Ordering::Relaxed},
        mpsc as std_mpsc,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

#[derive(Clone)]
pub struct ServerConfig {
    /// Port 0 picks a free one; see [`ServerHandle::addr`].
    pub bind: SocketAddr,
    pub name: String,
    pub password: Option<String>,
    pub max_players: u32,
    /// `None` keeps the world in memory only.
    pub save_path: Option<PathBuf>,
    pub autosave_secs: u32,
    /// Belongs to one player: they may pause and change speed while alone, and it stands still while nobody is
    /// connected. Friends may still join if `max_players` allows it.
    pub solo: bool,
    /// A realm that no human has ruled for this long becomes an AI realm that others may take over. Zero means
    /// never. Solo games ignore it.
    pub abandon_after: Duration,
    /// Used only when there is no save to continue. A scenario in `loadout` brings settings of its own.
    pub sim: SimConfig,
    /// Mods, and perhaps a scenario or a map that somebody made. Used only when there is no save to continue.
    pub loadout: Arc<Loadout>,
    /// Why what was asked for from the library cannot be used. A world that has been saved does not need it and goes on all the same.
    pub trouble: Option<String>,
    /// Where the mods of a save are looked for.
    pub library: PathBuf,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind: SocketAddr::new(Ipv4Addr::LOCALHOST.into(), hm_protocol::DEFAULT_PORT),
            name: "Hearthmoor".into(),
            password: None,
            max_players: 32,
            save_path: None,
            autosave_secs: 120,
            solo: false,
            abandon_after: Duration::from_secs(7 * 24 * 3600),
            sim: SimConfig::default(),
            loadout: Arc::default(),
            trouble: None,
            library: PathBuf::new(),
        }
    }
}

/// Knobs that rarely need turning.
#[derive(Clone, Debug)]
pub struct Tuning {
    /// How long a ruler who lost their connection keeps the throne before a steward steps in.
    pub grace: Duration,
    /// Connections that stay silent this long are dropped. Healthy ones answer pings.
    pub idle_timeout: Duration,
    pub ping_interval: Duration,
    /// Time to get from TCP connect to `Hello`.
    pub handshake_timeout: Duration,
    /// Wait before refusing a `Hello`, against password guessing.
    pub refusal_delay: Duration,
    /// How long a request to co-rule stays open.
    pub co_rule_timeout: Duration,
    /// How often one address may ask the rulers of the same realm. Does not apply to the machine that runs a solo game.
    pub co_rule_cooldown: Duration,
    /// Does not apply to the machine that runs a solo game.
    pub connections_per_ip: u32,
    /// Realms one address may found or take over per ten minutes. Does not apply to the machine that runs a solo game.
    pub claims_per_ip: usize,
    /// How long somebody may hold a place among those who came with a code without coming on to the game. Much less when it is
    /// crowded, see [`online`].
    pub guest_patience: Duration,
    /// Believe `X-Forwarded-For`. Only for servers reachable solely through a reverse proxy.
    pub trust_proxy: bool,
    /// Runs the world this many times faster. For ageing worlds and soak tests.
    pub time_lapse: u32,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            grace: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(30),
            ping_interval: Duration::from_secs(5),
            handshake_timeout: Duration::from_secs(10),
            refusal_delay: Duration::from_millis(750),
            co_rule_timeout: Duration::from_secs(60),
            co_rule_cooldown: Duration::from_secs(20),
            connections_per_ip: 8,
            claims_per_ip: 5,
            guest_patience: Duration::from_secs(30),
            trust_proxy: false,
            time_lapse: 1,
        }
    }
}

/// As many as one address has connections by default. With the wait before a refusal that makes about ten guesses a second.
const GUESSES: usize = 8;

/// How long somebody who is not welcome is remembered if nobody asks. They may have gone by themselves.
const UNWELCOME: Duration = Duration::from_secs(60);

/// Live numbers, also served at `/healthz`.
#[derive(Default)]
pub struct Stats {
    pub players: AtomicU32,
    pub max_players: AtomicU32,
    pub year: AtomicU32,
    pub ticks: AtomicU64,
    /// Total and worst time spent in simulation steps, in microseconds.
    pub step_us: AtomicU64,
    pub step_max_us: AtomicU64,
    /// Total and worst time spent working out and queueing updates, and how many there were.
    pub update_us: AtomicU64,
    pub update_max_us: AtomicU64,
    pub updates: AtomicU64,
    /// Ticks given up because the machine could not keep pace.
    pub skipped_ticks: AtomicU64,
}

impl Stats {
    fn json(&self) -> String {
        let ticks = self.ticks.load(Relaxed);
        format!(
            r#"{{"status":"ok","players":{},"max_players":{},"year":{},"version":"{}","protocol":{},"ticks":{ticks},"tick_avg_ms":{:.3}}}"#,
            self.players.load(Relaxed),
            self.max_players.load(Relaxed),
            self.year.load(Relaxed),
            env!("CARGO_PKG_VERSION"),
            hm_protocol::PROTOCOL_VERSION,
            self.step_us.load(Relaxed) as f64 / ticks.max(1) as f64 / 1000.0,
        )
    }
}

/// What the connection tasks need to know.
struct Shared {
    password: Option<proof::Password>,
    /// How many guests may be told at the same time that their password is wrong.
    guesses: tokio::sync::Semaphore,
    solo: bool,
    /// Can grow while the server runs, see [`Door`].
    max_players: AtomicU32,
    tuning: Tuning,
    ips: net::IpCounts,
    /// The number of the last connection. One count for every door, or the first guest of an opened solo game would get the
    /// host's number, and all the orders the host gives.
    last_conn: AtomicU64,
    stats: Arc<Stats>,
    /// See [`hm_protocol::ServerMsg::Challenge`]. Known once the world is.
    world: OnceLock<proof::WorldKey>,
    /// Players who may be in the game at the same time having come with a code. The other seats are kept for everybody else.
    guest_seats: AtomicU32,
    /// Those who came in with a code and are here now.
    guests: Mutex<Vec<Visitor>>,
    /// Stand-in addresses of guests who are to be shown out by whoever let them in.
    unwelcome: Mutex<Vec<(IpAddr, Instant)>>,
    /// Keys of guests whom the host has removed.
    banished: Mutex<HashSet<TokenHash>>,
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Somebody who came through [`Door::open_for`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Visitor {
    /// What `who` made of their address.
    pub ip: IpAddr,
    /// Nobody else in the game or at the door has the same.
    pub name: String,
    /// Their key, which is the same wherever they come from. Not for showing. A [`hm_protocol::PlayerId`] would not do: those who have
    /// never ruled get another one each time.
    pub who: TokenHash,
    /// The realm they rule. `None` while they are only at the door.
    pub realm: Option<String>,
    /// They have lost their connection to the game, and their seat waits for them.
    pub away: bool,
    /// They wait for the rulers of a realm to let them in.
    pub asking: bool,
}

/// Turns the address that a connection seems to come from into the one for limits and trust.
pub type Who = Arc<dyn Fn(SocketAddr) -> IpAddr + Send + Sync>;

/// What a door for guests has to know about them, see [`online`].
#[derive(Clone)]
pub struct Guests {
    pub who: Who,
    /// Our public key as guests see it at the moment, see [`hm_protocol::oath`]. Nobody is let in without one.
    pub host: Arc<dyn Fn() -> Option<[u8; 32]> + Send + Sync>,
    /// The code stays the same for ever.
    pub lasting: bool,
    /// So many of them may play at the same time.
    pub seats: u32,
}

/// Lets more people into a server that is already running. Harmless once the server is gone.
#[derive(Clone)]
pub struct Door {
    runtime: tokio::runtime::Handle,
    shared: Arc<Shared>,
    game: tokio::sync::mpsc::Sender<net::ToGame>,
}

impl std::fmt::Debug for Door {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Door")
    }
}

impl Door {
    /// Listens on one more address and seats up to `max_players`. Whoever is playing notices nothing.
    /// Port 0 picks a free one. Returns the address actually bound.
    pub fn open(&self, bind: SocketAddr, max_players: u32) -> Result<SocketAddr> {
        self.listen(bind, max_players, net::Entrance::Ordinary)
    }

    /// The same for strangers whom something on this computer passes on. None of them counts as the player at this computer,
    /// limits hold for each of them apart, and what they say about their address is not believed. Never pass guests on to a
    /// door from [`Door::open`] or to [`ServerHandle::addr`]: there everybody from this computer is trusted.
    pub fn open_for(&self, bind: SocketAddr, max_players: u32, guests: Guests) -> Result<SocketAddr> {
        self.shared.guest_seats.store(guests.seats, Relaxed);
        self.listen(bind, max_players, net::Entrance::Guests(guests))
    }

    /// Who is here through [`Door::open_for`].
    pub fn guests(&self) -> Vec<Visitor> {
        locked(&self.shared.guests).clone()
    }

    /// The keys of everybody who has been removed, see [`Door::banish`].
    fn banished(&self) -> HashSet<TokenHash> {
        locked(&self.shared.banished).clone()
    }

    /// Ends the game of everybody who came from this stand-in address, takes back what others have shared with them, and lets none
    /// of them in again for as long as this server runs, wherever they come from. See [`Door::unwelcome`].
    pub fn banish(&self, ip: IpAddr) {
        let (game, msg) = (self.game.clone(), net::ToGame::Banish(ip));
        self.runtime.spawn(async move { game.send(msg).await });
    }

    /// Tells whoever came from this stand-in address and does not play that their place is needed.
    pub fn show_out(&self, ip: IpAddr) {
        let (game, msg) = (self.game.clone(), net::ToGame::ShowOut(ip));
        self.runtime.spawn(async move { game.send(msg).await });
    }

    /// Says goodbye to everybody who came through [`Door::open_for`].
    pub fn dismiss_guests(&self, reason: &str) {
        let (game, msg) = (self.game.clone(), net::ToGame::Dismiss(reason.into()));
        self.runtime.spawn(async move { game.send(msg).await });
    }

    /// Those of these stand-in addresses where somebody has shown up who is banished. Each is told once, and only to whoever knows it:
    /// for a moment there may be two who let guests in.
    pub fn unwelcome(&self, of: &[IpAddr]) -> Vec<IpAddr> {
        let mut all = locked(&self.shared.unwelcome);
        all.retain(|(_, at)| at.elapsed() < UNWELCOME);
        let (told, kept) = all.drain(..).partition(|(ip, _)| of.contains(ip));
        *all = kept;
        let told: Vec<_> = told;
        told.into_iter().map(|(ip, _)| ip).collect()
    }

    /// Whether anybody from this address has a connection to the game, even if they have not said hello yet.
    pub fn is_connected(&self, ip: IpAddr) -> bool {
        self.shared.ips.has(ip)
    }

    fn listen(&self, bind: SocketAddr, max_players: u32, entrance: net::Entrance) -> Result<SocketAddr> {
        let listener = listen(bind)?;
        let addr = listener.local_addr()?;
        let listener = {
            let _in_rt = self.runtime.enter();
            tokio::net::TcpListener::from_std(listener)?
        };
        self.shared.max_players.fetch_max(max_players, Relaxed);
        self.shared.stats.max_players.fetch_max(max_players, Relaxed);
        self.runtime.spawn(net::accept_loop(
            listener,
            entrance,
            self.shared.clone(),
            self.game.clone(),
        ));
        tracing::info!("also listening on {addr}");
        Ok(addr)
    }
}

fn listen(bind: SocketAddr) -> Result<std::net::TcpListener> {
    let listener = std::net::TcpListener::bind(bind)
        .with_context(|| say!("cannot listen on {address}", address = bind.to_string()))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

/// A running server. Dropping it says goodbye to everyone, saves and waits for that to finish.
pub struct ServerHandle {
    /// The address actually bound.
    pub addr: SocketAddr,
    door: Door,
    stats: Arc<Stats>,
    stop: CancellationToken,
    thread: Option<JoinHandle<()>>,
}

impl ServerHandle {
    pub fn stop(self) {}

    pub fn door(&self) -> Door {
        self.door.clone()
    }

    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    /// The same numbers for a thread of their own.
    pub fn stats_shared(&self) -> Arc<Stats> {
        self.stats.clone()
    }

    /// False once the server has died on its own, which it only does if the simulation is beyond repair.
    pub fn is_running(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.stop.cancel();
        if self.thread.take().is_some_and(|t| t.join().is_err()) {
            tracing::error!("the server thread crashed");
        }
    }
}

/// Runs on its own thread with its own tokio runtime. Returns once the world is loaded or generated and
/// players can connect, which can take a moment; call it off the UI thread.
pub fn spawn(cfg: ServerConfig) -> Result<ServerHandle> {
    spawn_with(cfg, Tuning::default())
}

pub fn spawn_with(cfg: ServerConfig, tuning: Tuning) -> Result<ServerHandle> {
    let listener = listen(cfg.bind)?;
    let addr = listener.local_addr()?;

    let stats = Arc::new(Stats::default());
    stats.max_players.store(cfg.max_players, Relaxed);
    let stop = CancellationToken::new();
    let shared = Arc::new(Shared {
        password: cfg.password.as_deref().map(proof::Password::new),
        guesses: tokio::sync::Semaphore::new(GUESSES),
        solo: cfg.solo,
        max_players: cfg.max_players.into(),
        tuning,
        ips: net::IpCounts::default(),
        last_conn: AtomicU64::new(0),
        stats: stats.clone(),
        world: OnceLock::new(),
        guest_seats: AtomicU32::new(0),
        guests: Mutex::default(),
        unwelcome: Mutex::default(),
        banished: Mutex::default(),
    });

    let (ready_tx, ready_rx) = std_mpsc::channel();
    let stopped = stop.clone();
    let thread = std::thread::Builder::new()
        .name("hearthmoor-server".into())
        .spawn(move || {
            sigpipe::block();
            let start = || -> Result<_> {
                let game = game::Game::new(&cfg, shared.clone())?;
                let rt = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .thread_name("hearthmoor-io")
                    // Others have a handle to this runtime as well.
                    .on_thread_start(sigpipe::block)
                    .enable_all()
                    .build()?;
                let listener = {
                    let _in_rt = rt.enter();
                    tokio::net::TcpListener::from_std(listener)?
                };
                Ok((game, rt, listener))
            };
            let (game, rt, listener) = match start() {
                Ok(x) => x,
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                    return;
                }
            };
            let (tx, rx) = tokio::sync::mpsc::channel(4096);
            let entrance = net::Entrance::Ordinary;
            rt.spawn(net::accept_loop(listener, entrance, shared.clone(), tx.clone()));
            let runtime = rt.handle().clone();
            let _ = ready_tx.send(Ok(Door {
                runtime,
                shared,
                game: tx,
            }));
            // The game loop runs right here, so a heavy tick never blocks the IO threads.
            rt.block_on(game.run(rx, stopped));
            rt.shutdown_timeout(Duration::from_millis(200));
        })?;
    let ready = ready_rx.recv().context("the server crashed while starting").flatten();
    let door = match ready {
        Ok(door) => door,
        Err(e) => {
            // Wait until it has let go of the save.
            let _ = thread.join();
            return Err(e);
        }
    };
    tracing::info!("listening on {addr}");
    Ok(ServerHandle {
        addr,
        door,
        stats,
        stop,
        thread: Some(thread),
    })
}

/// Asks a server on this machine for its status. Used by the container health check.
pub fn check_health(addr: SocketAddr) -> Result<String> {
    use std::io::{Read, Write};
    let ip = match addr.ip() {
        ip if !ip.is_unspecified() => ip,
        IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
        IpAddr::V6(_) => std::net::Ipv6Addr::LOCALHOST.into(),
    };
    let timeout = Duration::from_secs(3);
    let mut s = std::net::TcpStream::connect_timeout(&SocketAddr::new(ip, addr.port()), timeout)?;
    s.set_read_timeout(Some(timeout))?;
    s.write_all(b"GET /healthz HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
    let mut response = String::new();
    s.read_to_string(&mut response)?;
    let (head, body) = response.split_once("\r\n\r\n").context("malformed response")?;
    anyhow::ensure!(head.starts_with("HTTP/1.1 200"), "unhealthy: {head}");
    Ok(body.to_owned())
}
