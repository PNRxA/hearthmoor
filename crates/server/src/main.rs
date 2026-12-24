use anyhow::{Context, Result};
use clap::Parser;
use hm_content::{Age, MapKind, Pace, RaiderMight, Scenario, TICKS_PER_SECOND, Temperament, Wildness};
use hm_server::{
    Library, Loadout, Rules, ServerConfig, SimConfig, Tuning, check_health,
    control::{self, Control, Question},
    in_english,
    online::{self, Dedicated},
    spawn_with,
};
use std::{ffi::OsString, net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};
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
    #[arg(long, env = "HEARTHMOOR_MAX_PLAYERS", default_value_t = 32, value_parser = clap::value_parser!(u32).range(1..=hm_protocol::MAX_PLAYERS as i64))]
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
    #[arg(long, env = "HEARTHMOOR_TRUST_PROXY", value_parser = yes_or_no)]
    trust_proxy: bool,
    /// Let friends join with a code, so that no port has to be forwarded. The code appears in the log. Uses the Lilypad server that
    /// this program was built with, unless --lilypad-server names another
    #[arg(long, env = "HEARTHMOOR_JOIN_CODE", value_parser = yes_or_no)]
    join_code: bool,
    /// Hide the IP addresses of this server and of everybody who joins with the code from each other. Everything goes through the
    /// Lilypad server then, which is slower. Players who join by address are not affected
    #[arg(long, env = "HEARTHMOOR_HIDE_ADDRESSES", value_parser = yes_or_no)]
    hide_addresses: bool,
    /// Address of a Lilypad server of your own, of the form host:port/key. Friends can then join with a code through it. "off" means no
    /// code, also with --join-code
    #[arg(long, env = "LILYPAD_SERVER")]
    lilypad_server: Option<String>,
    /// File with the key behind that code, created if missing [default: the name of the save
    /// with .lilypad.key after it]
    // Not a path, which could not be empty as it is in a compose file.
    #[arg(long, env = "LILYPAD_IDENTITY")]
    lilypad_identity: Option<OsString>,
    /// Players with the code who may be in the game at once. The other seats stay free for those who join by address [default:
    /// three quarters of the seats]
    #[arg(long, env = "LILYPAD_SEATS")]
    lilypad_seats: Option<String>,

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
    #[arg(long, env = "HEARTHMOOR_NO_RAIDERS", value_parser = yes_or_no)]
    no_raiders: bool,
    /// Lie of the land, for new worlds: continent, islands, two_lands or highlands
    #[arg(long, env = "HEARTHMOOR_MAP", default_value = "continent", value_parser = one_of(MapKind::from_id, MapKind::ALL, MapKind::id))]
    map: MapKind,
    /// Age in which everybody starts, for new worlds: hearth, bronze, iron, crown or reason
    #[arg(long, env = "HEARTHMOOR_START_AGE", default_value = "hearth", value_parser = one_of(Age::from_id, Age::ALL, Age::id))]
    start_age: Age,
    /// Mood of the computer's realms, for new worlds: gentle, mixed or fierce
    #[arg(long, env = "HEARTHMOOR_TEMPERAMENT", default_value = "mixed", value_parser = one_of(Temperament::from_id, Temperament::ALL, Temperament::id))]
    temperament: Temperament,
    /// Strength of raiders, for new worlds: timid, usual or bold
    #[arg(long, env = "HEARTHMOOR_RAIDER_MIGHT", default_value = "usual", value_parser = one_of(RaiderMight::from_id, RaiderMight::ALL, RaiderMight::id))]
    raider_might: RaiderMight,
    /// How fast realms work and grow, for new worlds: relaxed, normal or brisk
    #[arg(long, env = "HEARTHMOOR_PACE", default_value = "normal", value_parser = one_of(Pace::from_id, Pace::ALL, Pace::id))]
    pace: Pace,
    /// Floods, fires, beasts and the like, for new worlds: gentle, normal, harsh or off
    #[arg(long, env = "HEARTHMOOR_WILDNESS", default_value = "normal", value_parser = ["gentle", "normal", "harsh", "off"])]
    wildness: String,
    /// Minutes in which nobody may attack a newcomer, for new worlds
    #[arg(long, env = "HEARTHMOOR_PROTECTION", default_value_t = 15, value_parser = clap::value_parser!(u32).range(0..=240))]
    protection: u32,
    /// Plays a scenario, which brings a world of its own, for new worlds: long_winter, golden_isles, high_walls, ploughless, two_hearths or last_ember
    #[arg(long, env = "HEARTHMOOR_SCENARIO", value_parser = scenario)]
    scenario: Option<Scenario>,
    /// Folder with maps, scenarios and mods made by players. The examples that come with the game need none
    #[arg(long, env = "HEARTHMOOR_LIBRARY", default_value = "library")]
    library: PathBuf,
    /// Mods to play with, for new worlds: their ids with commas between them
    #[arg(long, env = "HEARTHMOOR_MODS", value_delimiter = ',')]
    mods: Vec<String>,
    /// Plays on a map from the library, for new worlds: its id, or mod/map for a map that came with a mod
    #[arg(long, env = "HEARTHMOOR_CUSTOM_MAP")]
    custom_map: Option<String>,
    /// Plays a scenario from the library, for new worlds: its id, or mod/scenario for one that came with a mod
    #[arg(long, env = "HEARTHMOOR_CUSTOM_SCENARIO")]
    custom_scenario: Option<String>,

    /// Ask the server running on this machine for its status, then exit
    #[arg(long)]
    healthcheck: bool,
    /// Ask the server running with the same save for its code and who has joined with it, then exit
    #[arg(long)]
    guests: bool,
    /// Have that server remove somebody who joined with the code, by name or by the number that --guests shows, then exit
    #[arg(long, value_name = "NAME")]
    remove_guest: Option<String>,
    /// Give that server another code, then exit. The old one leads nowhere from then on
    #[arg(long)]
    new_code: bool,
}

type Parsed<T> = std::result::Result<T, String>;

/// Reads an id from one of the tables in `hm-content`.
fn one_of<T: Copy + Send + Sync + 'static>(
    from_id: fn(&str) -> Option<T>,
    all: &'static [T],
    id: fn(T) -> &'static str,
) -> impl Fn(&str) -> Parsed<T> + Clone + Send + Sync + 'static {
    move |s| {
        from_id(s).ok_or_else(|| {
            format!(
                "choose one of {}",
                all.iter().map(|k| id(*k)).collect::<Vec<_>>().join(", ")
            )
        })
    }
}

fn scenario(s: &str) -> Parsed<Scenario> {
    // The guided first game needs somebody at the screen to guide.
    let hosted = |s: &str| Scenario::from_id(s).filter(|s| !s.is_lesson());
    one_of(hosted, &Scenario::ALL[..Scenario::ALL.len() - 1], Scenario::id)(s)
}

/// For a switch. A compose file may set its variable to nothing, which means no.
fn yes_or_no(s: &str) -> Result<bool, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => Ok(true),
        "" | "false" | "no" | "off" | "0" => Ok(false),
        _ => Err("this has to be true or false".into()),
    }
}

/// What the settings ask for from the library.
fn made_by_players(args: &Args) -> Result<(Loadout, Option<String>)> {
    // An empty variable in a compose file means that there is none.
    let named = |s: &Option<String>| s.as_deref().map(str::trim).filter(|s| !s.is_empty()).map(String::from);
    let (scenario, map) = (named(&args.custom_scenario), named(&args.custom_map));
    anyhow::ensure!(
        args.scenario.is_none() || scenario.is_none() && map.is_none(),
        "HEARTHMOOR_SCENARIO brings a world of its own. Leave out HEARTHMOOR_CUSTOM_SCENARIO and HEARTHMOOR_CUSTOM_MAP, or leave out HEARTHMOOR_SCENARIO."
    );
    let mods = args.mods.iter().map(|m| m.trim()).filter(|m| !m.is_empty());
    let mods: Vec<String> = mods.map(String::from).collect();
    let found = Library::new(&args.library).loadout(&mods, scenario.as_deref(), map.as_deref());
    // Whether that matters depends on whether there is a world already.
    Ok(match found {
        Ok(l) => (l, None),
        Err(problems) => {
            let all: Vec<String> = problems.iter().map(ToString::to_string).collect();
            (Loadout::default(), Some(all.join("\n")))
        }
    })
}

fn main() -> Result<()> {
    let args = Args::parse();
    if args.healthcheck {
        println!("{}", check_health(args.bind)?);
        return Ok(());
    }
    let question = match (args.guests, &args.remove_guest, args.new_code) {
        (true, ..) => Some(Question::Guests),
        (_, Some(who), _) => Some(Question::Remove(who.clone())),
        (.., true) => Some(Question::NewCode),
        _ => None,
    };
    if let Some(q) = question {
        println!("{}", control::ask(&args.save, &q)?);
        return Ok(());
    }
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let seed = args.seed.unwrap_or_else(|| {
        // Seeded by the operating system.
        use std::hash::{BuildHasher, RandomState};
        RandomState::new().hash_one("world")
    });
    let ordinary = SimConfig {
        seed,
        width: args.size,
        height: args.size,
        ai_civs: args.ai_civs,
        raiders: !args.no_raiders,
        protection_ticks: args.protection * 60 * TICKS_PER_SECOND,
        rules: Rules {
            map: args.map,
            age: args.start_age,
            temperament: args.temperament,
            might: args.raider_might,
            pace: args.pace,
            wildness: Wildness::from_id(&args.wildness),
            scenario: None,
        },
    };
    let (loadout, trouble) = made_by_players(&args)?;
    let identity = args.lilypad_identity.filter(|p| !p.is_empty()).map(PathBuf::from);
    let identity = identity.unwrap_or_else(|| online::key_file(&args.save));
    let lilypad =
        online::address(args.join_code, args.lilypad_server.as_deref(), online::built_in())?.map(String::from);
    let max_players = args.max_players;
    let guest_seats = match args.lilypad_seats.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(n) => n
            .parse()
            .ok()
            .filter(|n| (1..=max_players).contains(n))
            .with_context(|| format!("LILYPAD_SEATS has to be a number from 1 to {max_players}, not \"{n}\""))?,
        None => (max_players - max_players / 4).min(max_players - 1).max(1),
    };
    let save = args.save.clone();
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
        sim: args.scenario.map_or(ordinary, SimConfig::scenario),
        loadout: Arc::new(loadout),
        trouble,
        library: args.library,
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
    // The game shows these errors to players, so they are messages.
    let server = spawn_with(cfg, tuning).map_err(|e| anyhow::anyhow!(in_english(&e)))?;
    // Whatever becomes of this, the ordinary port is open.
    let dedicated = lilypad.as_deref().and_then(|address| {
        Dedicated::start(
            &server,
            address,
            identity,
            max_players,
            guest_seats,
            args.hide_addresses,
        )
        .inspect_err(
            |e| tracing::error!(target: "hm_server::online", "cannot offer a code to join with: {}", in_english(e)),
        )
        .ok()
    });
    if let Some(d) = dedicated.clone() {
        rt.spawn(d.clone().report());
        rt.spawn(async move {
            match Control::open(&save).await {
                Ok(control) => control.serve(d).await,
                Err(e) => tracing::warn!(target: "hm_server::online", "guests cannot be listed or removed: {}", in_english(&e)),
            }
        });
    }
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
    // In this order, so that the goodbye still reaches those who came with the code.
    server.stop();
    rt.shutdown_timeout(Duration::from_millis(200));
    if let Some(d) = dedicated {
        d.stop();
    }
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
