//! Load test: simulated players that join, build, march about and leave at random.
//!
//! `cargo run --release -p hm-server --example bots -- --bots 16 --secs 60`
//! starts a server of its own; add `--connect host:port` to load another one instead.
//! `--time-lapse 8` runs the world eight times faster, so that 15 minutes show what two hours do to it.
//! `--bots 0 --warmup-ticks 36000 --time-lapse 50 --save old.hearth` ages a world by an hour to look at later.

#[path = "../tests/common/mod.rs"]
mod common;

use clap::Parser;
use common::Client;
use hm_content::*;
use hm_protocol::*;
use hm_server::*;
use rand::{RngExt, SeedableRng, rngs::StdRng};
use std::{
    collections::BTreeMap,
    net::SocketAddr,
    sync::atomic::Ordering::Relaxed,
    time::{Duration, Instant},
};
use tokio::time::{sleep, timeout};

#[derive(Parser)]
struct Args {
    #[arg(long, default_value_t = 16)]
    bots: u8,
    #[arg(long, default_value_t = 60)]
    secs: u64,
    #[arg(long, default_value_t = 256)]
    size: u16,
    #[arg(long, default_value_t = 5)]
    ai_civs: u16,
    /// Game speed for the first seconds, to give the realms something to show
    #[arg(long, default_value_t = 0)]
    warmup_ticks: u64,
    /// Run the world this many times faster
    #[arg(long, default_value_t = 1)]
    time_lapse: u32,
    /// Keep the world in this file
    #[arg(long)]
    save: Option<std::path::PathBuf>,
    #[arg(long)]
    seed: Option<u64>,
    #[arg(long)]
    connect: Option<SocketAddr>,
}

/// Memory in use by this process, bots and server together.
fn resident_mb() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = status.lines().find(|l| l.starts_with("VmRSS"));
    line.and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
        .unwrap_or(0)
        / 1024
}

async fn watch_health(stats: std::sync::Arc<Stats>) {
    let start = Instant::now();
    loop {
        sleep(Duration::from_secs(30)).await;
        println!(
            "{:4} s: tick {}, {} online, {} MB, worst step {:.1} ms, {} skipped",
            start.elapsed().as_secs(),
            stats.ticks.load(Relaxed),
            stats.players.load(Relaxed),
            resident_mb(),
            stats.step_max_us.load(Relaxed) as f64 / 1000.0,
            stats.skipped_ticks.load(Relaxed)
        );
    }
}

#[derive(Default)]
struct Report {
    online: Duration,
    joins: Vec<Duration>,
    received: BTreeMap<&'static str, u64>,
    first_second: Vec<u64>,
    accepted: u32,
    refused: u32,
}

async fn act(c: &mut Client, rng: &mut StdRng, r: &mut Report) {
    let near = |rng: &mut StdRng, at: TilePos, range: i32| {
        let d = |rng: &mut StdRng, v: u16| (i32::from(v) + rng.random_range(-range..=range)).max(0) as u16;
        TilePos::new(d(rng, at.x), d(rng, at.y))
    };
    let order = match rng.random_range(0..10) {
        0..6 => {
            use BuildingKind::*;
            let kind = [House, House, Farm, LumberCamp, Storehouse, Well, Forager][rng.random_range(0..7)];
            Command::Build {
                kind,
                at: near(rng, c.start, 12),
            }
        }
        6 => {
            let (from, len) = (near(rng, c.start, 8), rng.random_range(2..12));
            Command::BuildRoad {
                tiles: (0..len).map(|i| TilePos::new(from.x + i, from.y)).collect(),
            }
        }
        _ => {
            let mine = c.units.values().filter(|u| u.owner == Some(c.civ));
            let units = mine.map(|u| u.id).filter(|_| rng.random_bool(0.5)).collect();
            let to = near(rng, c.start, 40).center();
            Command::Move {
                units,
                to,
                attack: false,
            }
        }
    };
    match c.order(order).await {
        Ok(()) => r.accepted += 1,
        Err(_) => r.refused += 1,
    }
}

async fn bot(addr: SocketAddr, n: u8, end: Instant) -> Report {
    let mut rng = StdRng::seed_from_u64(n.into());
    let mut r = Report::default();
    while Instant::now() < end {
        let start = Instant::now();
        let mut c = Client::lobby(addr, common::hello(n + 1, &format!("Bot {n}"))).await;
        c.agreeable = true;
        c.join_anywhere().await;
        r.joins.push(start.elapsed());
        c.watch(Duration::from_secs(1).saturating_sub(start.elapsed())).await;
        r.first_second.push(c.received.values().sum());
        let stay = Duration::from_secs(rng.random_range(15..60));
        while start.elapsed() < stay && Instant::now() < end {
            if timeout(Duration::from_secs(20), act(&mut c, &mut rng, &mut r))
                .await
                .is_err()
            {
                break;
            }
            c.watch(Duration::from_millis(rng.random_range(100..1500))).await;
        }
        r.online += start.elapsed();
        for (kind, bytes) in &c.received {
            *r.received.entry(kind).or_default() += bytes;
        }
        if rng.random_bool(0.5) {
            c.send(ClientMsg::Leave).await;
        }
        drop(c);
        sleep(Duration::from_millis(rng.random_range(100..3000))).await;
    }
    r
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let server = match args.connect {
        Some(_) => None,
        None => {
            let mut cfg = common::config();
            (cfg.sim.width, cfg.sim.height, cfg.sim.ai_civs) = (args.size, args.size, args.ai_civs);
            let start = Instant::now();
            cfg.sim.seed = args.seed.unwrap_or(cfg.sim.seed);
            cfg.save_path = args.save;
            let tuning = Tuning {
                time_lapse: args.time_lapse,
                // All bots come from this machine.
                connections_per_ip: u32::MAX,
                claims_per_ip: usize::MAX,
                co_rule_cooldown: Duration::ZERO,
                ..Tuning::default()
            };
            let s = spawn_with(cfg, tuning)?;
            println!("world ready in {:?}", start.elapsed());
            Some(s)
        }
    };
    let addr = args.connect.or(server.as_ref().map(|s| s.addr)).expect("some server");
    if args.warmup_ticks > 0
        && let Some(s) = &server
    {
        let mut c = Client::play(addr, 200, "Warmup", JoinMode::Auto).await;
        c.send(ClientMsg::SetSpeed(3)).await;
        while s.stats().ticks.load(Relaxed) < args.warmup_ticks {
            c.watch(Duration::from_secs(1)).await;
        }
        c.send(ClientMsg::Leave).await;
    }

    if args.bots == 0 {
        return Ok(());
    }
    if let Some(s) = &server {
        tokio::spawn(watch_health(s.stats_shared()));
    }
    let end = Instant::now() + Duration::from_secs(args.secs);
    let bots: Vec<_> = (0..args.bots).map(|n| tokio::spawn(bot(addr, n, end))).collect();
    let mut total = Report::default();
    for b in bots {
        let r = b.await?;
        total.online += r.online;
        total.joins.extend(r.joins);
        total.first_second.extend(r.first_second);
        total.accepted += r.accepted;
        total.refused += r.refused;
        for (kind, bytes) in r.received {
            *total.received.entry(kind).or_default() += bytes;
        }
    }

    total.joins.sort();
    let kb = |bytes: u64| bytes as f64 / 1000.0;
    let bytes: u64 = total.received.values().sum();
    println!(
        "{} bots, {} joins, {} orders ({} refused)",
        args.bots,
        total.joins.len(),
        total.accepted + total.refused,
        total.refused
    );
    println!(
        "join to playing: median {:?}, worst {:?}",
        total.joins[total.joins.len() / 2],
        total.joins[total.joins.len() - 1]
    );
    println!(
        "first second: {:.0} kB on average",
        kb(total.first_second.iter().sum()) / total.first_second.len() as f64
    );
    println!("per client: {:.1} kB/s", kb(bytes) / total.online.as_secs_f64());
    for (kind, bytes) in &total.received {
        println!("  {kind:9} {:6.2} kB/s", kb(*bytes) / total.online.as_secs_f64());
    }
    if let Some(s) = &server {
        let s = s.stats();
        let ms = |us: u64, n: u64| us as f64 / n.max(1) as f64 / 1000.0;
        let (ticks, updates) = (s.ticks.load(Relaxed), s.updates.load(Relaxed));
        println!(
            "step:   avg {:.3} ms, worst {:.1} ms",
            ms(s.step_us.load(Relaxed), ticks),
            ms(s.step_max_us.load(Relaxed), 1)
        );
        println!(
            "update: avg {:.3} ms, worst {:.1} ms",
            ms(s.update_us.load(Relaxed), updates),
            ms(s.update_max_us.load(Relaxed), 1)
        );
        println!("skipped ticks: {} of {ticks}", s.skipped_ticks.load(Relaxed));
    }
    Ok(())
}
