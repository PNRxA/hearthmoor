//! A server that wants to freeze its guests or fill their memory. It passes on a real world until the guest asks for a flood, by
//! the name that they say in the chat: `Notices small`, say. Those who are called `@Lobby small` never get further than the lobby.
//! Runs until its input ends. See scripts/flood.sh.
//!
//! `cargo run --release -p hm-server --example hostile -- --list` prints all floods.

#[path = "../../protocol/tests/flood/mod.rs"]
mod flood;

use anyhow::Result;
use flood::{SHAPES, flood_from, kinds};
use futures_util::{SinkExt, StreamExt};
use hm_content::*;
use hm_protocol::*;
use hm_server::{ServerConfig, spawn};
use rand::{RngExt, SeedableRng, rngs::StdRng};
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};
use tokio::{
    io::AsyncReadExt,
    net::{TcpListener, TcpStream},
};
use tokio_tungstenite::{accept_async, connect_async, tungstenite::Message};

/// Bytes per second, as over a line with 100 Mbit/s.
const PACE: f64 = 12e6;
/// After these the game hangs up, and rightly so.
const ENDS: [&str; 2] = ["Goodbye", "PackPart"];
/// Made for one weak spot each.
const PLANS: [&str; 13] = [
    "all",
    "news",
    "worlds",
    "new units",
    "new buildings",
    "new places",
    "crowd",
    "cut",
    "@all",
    "@Lobby small",
    "@Lobby big",
    "@Refused small",
    "@CoRulePending small",
];

#[tokio::main]
async fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--list") {
        for kind in kinds() {
            println!("{kind} small\n{kind} big");
        }
        println!("{}", PLANS.join("\n"));
        return Ok(());
    }
    let world = spawn(ServerConfig {
        bind: ([127, 0, 0, 1], 0).into(),
        name: "Hostile".into(),
        ..ServerConfig::default()
    })?;
    let door = TcpListener::bind("127.0.0.1:0").await?;
    println!("{}", door.local_addr()?);
    let at = world.addr;
    tokio::spawn(async move {
        while let Ok((guest, _)) = door.accept().await {
            tokio::spawn(async move {
                if let Err(e) = serve(guest, at).await {
                    eprintln!("hostile: {e:#}");
                }
            });
        }
    });
    tokio::io::stdin().read_to_end(&mut Vec::new()).await?;
    world.stop();
    Ok(())
}

async fn serve(guest: TcpStream, world: SocketAddr) -> Result<()> {
    guest.set_nodelay(true)?;
    let (mut to_guest, mut from_guest) = accept_async(guest).await?.split();
    let (mut to_world, mut from_world) = connect_async(format!("ws://{world}/")).await?.0.split();
    let mut stage = Stage::default();
    let mut early = None;
    let plan = loop {
        tokio::select! {
            m = from_world.next() => {
                let Some(m) = m.transpose()? else { return Ok(()) };
                if let Message::Binary(b) = &m
                    && let Ok(ServerMsg::Welcome { civ, start, .. }) = decode(b)
                {
                    stage = Stage { civ, start };
                }
                let lobby = matches!(&m, Message::Binary(b) if matches!(decode(b), Ok(ServerMsg::Lobby(_))));
                to_guest.send(m).await?;
                if lobby && let Some(plan) = early.take() {
                    break plan;
                }
            }
            m = from_guest.next() => {
                let Some(m) = m.transpose()? else { return Ok(()) };
                if let Message::Binary(b) = &m {
                    match decode(b) {
                        Ok(ClientMsg::Chat { text, .. }) => break text,
                        Ok(ClientMsg::Hello(h)) => early = h.name.strip_prefix('@').map(str::to_owned),
                        _ => {}
                    }
                }
                to_world.send(m).await?;
            }
        }
    };
    // Nobody reads what the guest says from now on, except that they are gone.
    let gone = tokio::spawn(async move { while let Some(Ok(_)) = from_guest.next().await {} });
    let start = Instant::now();
    let (mut n, mut bytes) = (0, 0);
    let mut why = "the guest has left".to_owned();
    while !gone.is_finished() {
        for msg in stage.next(&plan, n) {
            let m = encode(&msg);
            bytes += m.len();
            if let Err(e) = to_guest.feed(Message::binary(m)).await {
                why = e.to_string();
                gone.abort();
                break;
            }
        }
        n += 1;
        let ahead = bytes as f64 / PACE - start.elapsed().as_secs_f64();
        if ahead > 0.005 {
            let _ = to_guest.flush().await;
            tokio::time::sleep(Duration::from_secs_f64(ahead)).await;
        }
    }
    let secs = start.elapsed().as_secs_f64();
    eprintln!(
        "hostile: {plan}: {:.1} MB in {n} parts over {secs:.0} s, then {why}",
        bytes as f64 / 1e6
    );
    Ok(())
}

/// What makes something believable: the realm of the guest, and where they are looking.
#[derive(Default)]
struct Stage {
    civ: CivId,
    start: TilePos,
}

impl Stage {
    /// Part `n` of this flood.
    fn next(&self, plan: &str, n: usize) -> Vec<ServerMsg> {
        let own = || made_up("Own", 300, 0, n * 997);
        let ids = (n * 256) as u32..(n * 256 + 256) as u32;
        match plan {
            "all" => {
                let mut rng = StdRng::seed_from_u64(n as u64);
                let all = kinds().iter().filter(|k| !ENDS.contains(k) && **k != "Welcome");
                let all: Vec<_> = all.collect();
                let bytes = if rng.random_bool(0.03) { 400_000 } else { 400 };
                let shape = rng.random_range(0..SHAPES.len());
                let kind = all[rng.random_range(0..all.len())];
                // Always new ones would soon be too many.
                let start = if ["Entities", "Places"].contains(kind) {
                    n % 40
                } else {
                    n
                };
                vec![made_up(kind, bytes, shape, start * 997)]
            }
            // A window for each, if the game let itself be talked into it.
            "news" => {
                let refused = ServerMsg::Refused {
                    reason: "No. ".repeat(2000),
                };
                let mut all = vec![refused; 240];
                all.push(own());
                all.push(made_up("Chronicle", 300, 1, n * 997));
                all
            }
            // Another one each time, and there is always something to show.
            "worlds" => vec![made_up("Welcome", 0, 0, n * 997), made_up("Tiles", 4000, 0, 0), own()],
            "new units" => vec![self.entities(ids, 0..0)],
            "new buildings" => vec![self.entities(0..0, ids)],
            "new places" => vec![made_up("Places", 4000, 1, n * 997)],
            // As much as a game believes, all of it in one place, and never at rest.
            "crowd" => {
                let few = |most: u32| (n as u32 * 256) % most..(n as u32 * 256) % most + 256;
                vec![self.entities(few(15_872), few(31_744))]
            }
            // As little as possible for a message.
            "cut" => vec![ServerMsg::Notices(vec![]), ServerMsg::Pong { nonce: 0 }],
            _ => {
                let (kind, size) = plan.rsplit_once(' ').unwrap_or((plan, "small"));
                let shape = n % SHAPES.len();
                vec![made_up(
                    kind,
                    if size == "big" { 3_700_000 } else { 400 },
                    shape,
                    n * 997,
                )]
            }
        }
    }

    fn entities(&self, units: std::ops::Range<u32>, buildings: std::ops::Range<u32>) -> ServerMsg {
        let near = |id: u32| {
            let side = |c: u16, by: u32| (u32::from(c) + by).saturating_sub(90).min(254) as u16;
            TilePos::new(side(self.start.x, id % 180), side(self.start.y, id / 180 % 180))
        };
        let unit = |id: u32| UnitView {
            id: UnitId(1_000_000 + id),
            kind: UnitKind::ALL[id as usize % UnitKind::ALL.len()],
            owner: Some(self.civ),
            pos: Pos::new(f32::from(self.start.x), f32::from(self.start.y)),
            hp: 5.0,
            max_hp: 9.0,
            activity: UnitActivity::Moving,
            target: Some(Pos::new(1.0, 1.0)),
            stance: Stance::Defensive,
            rank: 1,
            cargo: vec![],
        };
        let building = |id: u32| BuildingView {
            id: BuildingId(1_000_000 + id),
            kind: BuildingKind::ALL[id as usize % BuildingKind::ALL.len()],
            owner: self.civ,
            at: near(id),
            // Something that shows every time.
            tier: rand::random_range(1..4),
            hp: 5.0,
            max_hp: 9.0,
            state: BuildingState::Passive,
            name: None,
            focus: None,
            faith: None,
            detail: None,
        };
        ServerMsg::Entities {
            tick: 0,
            buildings: buildings.map(building).collect(),
            buildings_gone: vec![],
            units: units.map(unit).collect(),
            units_gone: vec![],
            pois: vec![],
            pois_gone: vec![],
        }
    }
}

fn made_up(kind: &str, bytes: usize, shape: usize, start: usize) -> ServerMsg {
    let i = kinds().iter().position(|k| *k == kind).expect("a kind of message");
    let mut msg = flood_from(i, SHAPES[shape], bytes, start);
    match &mut msg {
        // Otherwise the game would hang up at once.
        ServerMsg::Welcome {
            map_w,
            map_h,
            start: at,
            ..
        } => {
            (*map_w, *map_h, *at) = (MAX_MAP_SIDE - (start % 7) as u16, MAX_MAP_SIDE, TilePos::new(9, 9));
        }
        ServerMsg::Lobby(lobby) => lobby.packs.clear(),
        _ => {}
    }
    msg
}
