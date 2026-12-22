use anyhow::Result;
use clap::Parser;
use hm_server::{ServerConfig, SimConfig, Tuning, check_health, spawn_with};
use std::{net::SocketAddr, path::PathBuf, time::Duration};
use tracing_subscriber::EnvFilter;

/// Dedicated server for Hearthmoor, a shared world of small realms.
///
/// Every option can also be set through the environment. Log detail is set with RUST_LOG.
#[derive(Parser)]
#[command(name = "hearthmoor-server", version)]
struct Args {
    /// Address and port to listen on
    #[arg(long, env = "HEARTHMOOR_BIND", default_value = "0.0.0.0:7777")]
    bind: SocketAddr,
    /// Name shown to players in the lobby
    #[arg(long, env = "HEARTHMOOR_NAME", default_value = "Hearthmoor")]
    name: String,
    /// Password needed to join
    #[arg(long, env = "HEARTHMOOR_PASSWORD", hide_env_values = true)]
    password: Option<String>,
    #[arg(long, env = "HEARTHMOOR_MAX_PLAYERS", default_value_t = 32, value_parser = clap::value_parser!(u32).range(1..=1000))]
    max_players: u32,
    /// World save file; created if missing
    #[arg(long, env = "HEARTHMOOR_SAVE", default_value = "saves/world.hearth")]
    save: PathBuf,
    /// Seconds between autosaves
    #[arg(long, env = "HEARTHMOOR_AUTOSAVE", default_value_t = 120, value_parser = clap::value_parser!(u32).range(10..))]
    autosave: u32,
    /// Seconds a disconnected ruler keeps control before a steward takes over
    #[arg(long, env = "HEARTHMOOR_GRACE", default_value_t = 30)]
    grace: u64,
    /// Days without a visit after which a realm is given to the computer, and may be taken over. 0 means never
    #[arg(long, env = "HEARTHMOOR_ABANDON_AFTER", default_value_t = 7, value_parser = clap::value_parser!(u32).range(0..=36500))]
    abandon_after: u32,
    /// Connections allowed from one address
    #[arg(long, env = "HEARTHMOOR_CONNECTIONS_PER_IP", default_value_t = 8)]
    connections_per_ip: u32,
    /// Take player addresses from X-Forwarded-For. Only enable behind a reverse proxy
    #[arg(long, env = "HEARTHMOOR_TRUST_PROXY")]
    trust_proxy: bool,

    /// World seed, for new worlds [default: random]
    #[arg(long, env = "HEARTHMOOR_SEED")]
    seed: Option<u64>,
    /// Side of the map in tiles, for new worlds
    #[arg(long, env = "HEARTHMOOR_SIZE", default_value_t = 256, value_parser = clap::value_parser!(u16).range(128..=512))]
    size: u16,
    /// Realms led by the computer, for new worlds
    #[arg(long, env = "HEARTHMOOR_AI_CIVS", default_value_t = 5, value_parser = clap::value_parser!(u16).range(0..=15))]
    ai_civs: u16,
    /// Turn off raiders, for new worlds
    #[arg(long, env = "HEARTHMOOR_NO_RAIDERS")]
    no_raiders: bool,

    /// Ask the server running on this machine for its status, then exit
    #[arg(long)]
    healthcheck: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if args.healthcheck {
        println!("{}", check_health(args.bind)?);
        return Ok(());
    }
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let seed = args.seed.unwrap_or_else(|| {
        // Seeded by the operating system.
        use std::hash::{BuildHasher, RandomState};
        RandomState::new().hash_one("world")
    });
    let cfg = ServerConfig {
        bind: args.bind,
        name: args.name,
        // An empty variable in a compose file means "no password".
        password: args.password.filter(|p| !p.is_empty()),
        max_players: args.max_players,
        save_path: Some(args.save),
        autosave_secs: args.autosave,
        solo: false,
        abandon_after: Duration::from_secs(u64::from(args.abandon_after) * 24 * 3600),
        sim: SimConfig {
            seed,
            width: args.size,
            height: args.size,
            ai_civs: args.ai_civs,
            raiders: !args.no_raiders,
            ..SimConfig::default()
        },
    };
    let tuning = Tuning {
        grace: Duration::from_secs(args.grace),
        connections_per_ip: args.connections_per_ip,
        trust_proxy: args.trust_proxy,
        ..Tuning::default()
    };

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?;
    // Listen for signals before the world is generated, so that an early one is not lost.
    let signal = rt.spawn(shutdown_signal());
    let server = spawn_with(cfg, tuning)?;
    rt.block_on(async {
        let mut watch = tokio::time::interval(Duration::from_secs(1));
        tokio::pin!(signal);
        loop {
            tokio::select! {
                _ = &mut signal => return,
                _ = watch.tick() => if !server.is_running() { return },
            }
        }
    });
    anyhow::ensure!(server.is_running(), "the server stopped unexpectedly");
    tracing::info!("shutting down");
    server.stop();
    Ok(())
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let (Ok(mut int), Ok(mut term)) = (signal(SignalKind::interrupt()), signal(SignalKind::terminate())) else {
            return std::future::pending().await;
        };
        tokio::select! {
            _ = int.recv() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(windows)]
    {
        use tokio::signal::windows::{ctrl_break, ctrl_c, ctrl_close, ctrl_logoff, ctrl_shutdown};
        // Closing the console window and shutting down count too. Windows then waits a few seconds for us to save.
        let (Ok(mut c), Ok(mut brk), Ok(mut close), Ok(mut logoff), Ok(mut shutdown)) =
            (ctrl_c(), ctrl_break(), ctrl_close(), ctrl_logoff(), ctrl_shutdown())
        else {
            return std::future::pending().await;
        };
        tokio::select! {
            _ = c.recv() => {}
            _ = brk.recv() => {}
            _ = close.recv() => {}
            _ = logoff.recv() => {}
            _ = shutdown.recv() => {}
        }
    }
    #[cfg(not(any(unix, windows)))]
    if tokio::signal::ctrl_c().await.is_err() {
        std::future::pending::<()>().await;
    }
}
