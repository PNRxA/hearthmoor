//! Drives a real server over real sockets.

mod common;

use common::*;
use futures_util::SinkExt;
use hm_content::*;
use hm_protocol::*;
use hm_server::*;
use std::{
    fs,
    path::Path,
    sync::atomic::Ordering::Relaxed,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::sleep,
};
use tokio_tungstenite::tungstenite::Message;

fn server() -> ServerHandle {
    spawn_with(config(), quick()).unwrap()
}

/// Tries spots around the capital until a farm goes up.
async fn build_something(c: &mut Client) -> BuildingId {
    let before: Vec<_> = c.buildings.keys().copied().collect();
    let start = c.start;
    for r in 2..12i32 {
        for (dx, dy) in [(r, 0), (0, r), (-r, 0), (0, -r), (r, r), (-r, -r), (r, -r), (-r, r)] {
            let at = TilePos::new((start.x as i32 + dx) as u16, (start.y as i32 + dy) as u16);
            if c.order(Command::Build {
                kind: BuildingKind::House,
                at,
            })
            .await
            .is_ok()
            {
                c.until(|c, _| c.buildings.len() > before.len()).await;
                return *c.buildings.keys().find(|id| !before.contains(id)).unwrap();
            }
        }
    }
    panic!("nowhere to build");
}

#[tokio::test]
async fn first_player_founds_a_realm_quickly() {
    let s = server();
    let mut c = Client::lobby(s.addr, hello(1, " Ana\u{202e} ")).await;
    let lobby = c.lobby.clone().unwrap();
    assert_eq!(
        (lobby.server_name.as_str(), lobby.players, lobby.yours),
        ("Test", 0, None)
    );
    assert_eq!(lobby.civs.len(), 2);

    let start = Instant::now();
    c.join(JoinMode::Auto).await;
    assert!(start.elapsed() < Duration::from_secs(1), "took {:?}", start.elapsed());
    assert!(
        !c.host && !c.resumed,
        "nobody runs a dedicated server from inside the game"
    );
    c.until(|c, _| c.notices.iter().any(|n| n.starts_with("Welcome to ")))
        .await;
    let civ = c.civ;
    c.until(|c, _| c.ruler_of(civ).is_some_and(|r| r == (Ruler::Human, vec!["Ana".into()])))
        .await;
    c.until(|c, _| c.players.len() == 1).await;
    assert_eq!(c.sight.len(), 192 * 192);
    let home = c.start.y as u32 * 192 + c.start.x as u32;
    assert!(c.tiles.contains_key(&home));
    assert!(c.tiles.len() < 192 * 192 / 2, "must not be told about unexplored land");
    assert!(c.buildings.values().all(|b| b.owner == civ && b.detail.is_some()));

    build_something(&mut c).await;
    c.until(|c, m| matches!(m, ServerMsg::World(_)) && c.world.tick > 5)
        .await;
}

#[tokio::test]
async fn second_player_drops_in_and_both_know() {
    let s = spawn_with(ServerConfig { solo: true, ..config() }, quick()).unwrap();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    ana.send(ClientMsg::SetSpeed(3)).await;
    ana.until(|c, _| c.world.speed == 3).await;

    let mut bob = Client::play(s.addr, 2, "ana", JoinMode::Auto).await;
    assert_ne!(ana.civ, bob.civ);
    assert!(!bob.host);
    bob.until(|c, _| c.players.len() == 2).await;
    let mut names: Vec<_> = bob.players.iter().map(|p| p.name.clone()).collect();
    names.sort();
    assert_eq!(names, ["Ana", "ana 2"], "names are unique");
    ana.until(|c, _| c.notices.iter().any(|n| n.starts_with("ana 2 has founded ")))
        .await;
    ana.until(|c, _| c.world.speed == 1).await;
    ana.send(ClientMsg::SetSpeed(0)).await;

    ana.send(ClientMsg::Chat {
        channel: ChatChannel::World,
        text: "hello\u{7} there".into(),
    })
    .await;
    let ServerMsg::Chat { from, text, .. } = bob.until(|_, m| matches!(m, ServerMsg::Chat { .. })).await else {
        unreachable!()
    };
    assert_eq!((from.as_str(), text.as_str()), ("Ana", "hello there"));
    ana.send(ClientMsg::Chat {
        channel: ChatChannel::Civ,
        text: "secret".into(),
    })
    .await;
    ana.until(|_, m| matches!(m, ServerMsg::Chat { text, .. } if text == "secret"))
        .await;
    for _ in 0..10 {
        ana.send(ClientMsg::Chat {
            channel: ChatChannel::World,
            text: "spam".into(),
        })
        .await;
    }
    ana.until(|c, _| c.notices.iter().any(|n| n.contains("too fast"))).await;
    let mut spam = 0;
    let end = Instant::now() + Duration::from_secs(1);
    while Instant::now() < end {
        match bob.recv().await {
            ServerMsg::Chat { text, .. } if text == "spam" => spam += 1,
            ServerMsg::Chat { text, .. } => assert_ne!(text, "secret"),
            _ => {}
        }
    }
    assert!((1..6).contains(&spam), "{spam}");
    assert_eq!(bob.world.speed, 1, "shared worlds never pause");
}

#[tokio::test]
async fn token_resumes_and_replaces_a_stale_connection() {
    let s = server();
    let mut old = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let mut bob = Client::play(s.addr, 2, "Bob", JoinMode::Auto).await;
    let house = build_something(&mut old).await;

    let mut new = Client::lobby(s.addr, hello(1, "Ana")).await;
    assert_eq!(new.lobby.as_ref().unwrap().yours, Some(old.civ));
    new.join(JoinMode::Auto).await;
    assert_eq!((new.civ, new.me, new.resumed), (old.civ, old.me, true));
    assert!(new.buildings.contains_key(&house));
    old.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(old.next().await.is_none());

    // Vanish without a word and come back within the grace period.
    drop(new);
    sleep(Duration::from_millis(200)).await;
    let new = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    assert_eq!(new.civ, old.civ);
    bob.watch(Duration::from_millis(900)).await;
    assert!(
        !bob.notices.iter().any(|n| n.contains("Ana has")),
        "seamless: {:?}",
        bob.notices
    );
    assert_eq!(bob.players.len(), 2);
}

#[tokio::test]
async fn stewards_take_over() {
    let s = server();
    let ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let mut bob = Client::play(s.addr, 2, "Bob", JoinMode::Auto).await;
    let mut eve = Client::lobby(s.addr, hello(3, "Eve")).await;
    let civ = ana.civ;
    let ruler = move |c: &Client| c.ruler_of(civ).map(|r| r.0);

    let gone = Instant::now();
    drop(ana);
    bob.until(|c, _| c.players.len() == 1).await;
    assert_eq!(ruler(&bob), Some(Ruler::Human), "grace period");
    bob.until(|c, _| ruler(c) == Some(Ruler::Steward)).await;
    assert!(gone.elapsed() >= Duration::from_millis(600));
    bob.until(|c, _| c.notices.iter().any(|n| n.contains("hands of a steward")))
        .await;

    eve.send(ClientMsg::Join(JoinMode::TakeOver(civ))).await;
    assert!(eve.refused().await.contains("waiting for its ruler"));

    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    assert_eq!((ana.civ, ana.resumed), (civ, true));
    bob.until(|c, _| ruler(c) == Some(Ruler::Human)).await;
    bob.until(|c, _| c.notices.iter().any(|n| n.starts_with("Ana has returned to ")))
        .await;

    // A polite goodbye skips the grace period.
    ana.send(ClientMsg::Leave).await;
    let left = Instant::now();
    bob.until(|c, _| ruler(c) == Some(Ruler::Steward)).await;
    assert!(left.elapsed() < Duration::from_millis(550), "{:?}", left.elapsed());
}

#[tokio::test]
async fn taking_over_and_sharing_a_realm() {
    let s = server();
    let mut ana = Client::lobby(s.addr, hello(1, "Ana")).await;
    let ai = ana.lobby.as_ref().unwrap().civs[0].id;
    let mut bob = Client::lobby(s.addr, hello(2, "Bob")).await;
    bob.send(ClientMsg::Join(JoinMode::CoRule(ai))).await;
    bob.refused().await;
    ana.join(JoinMode::TakeOver(ai)).await;
    assert_eq!(ana.civ, ai);
    bob.send(ClientMsg::Join(JoinMode::TakeOver(ai))).await;
    assert!(bob.refused().await.contains("has a ruler"));

    let ask = async |bob: &mut Client, ana: &mut Client| {
        bob.send(ClientMsg::Join(JoinMode::CoRule(ai))).await;
        bob.until(|_, m| *m == ServerMsg::CoRulePending { civ: ai }).await;
        match ana.until(|_, m| matches!(m, ServerMsg::CoRuleRequest { .. })).await {
            ServerMsg::CoRuleRequest { player, name } if name == "Bob" => player,
            m => panic!("{m:?}"),
        }
    };
    let player = ask(&mut bob, &mut ana).await;
    ana.send(ClientMsg::AnswerCoRule { player, accept: false }).await;
    assert!(bob.refused().await.contains("declined"));
    let player = ask(&mut bob, &mut ana).await;
    ana.send(ClientMsg::AnswerCoRule { player, accept: true }).await;
    bob.until(|c, _| c.own.is_some()).await;
    assert_eq!(bob.civ, ai);
    ana.until(|c, _| c.ruler_of(ai).is_some_and(|r| r.1.len() == 2)).await;

    let house = build_something(&mut bob).await;
    ana.until(|c, _| c.buildings.contains_key(&house)).await;
    bob.send(ClientMsg::Cursor { at: Pos::new(3.0, 4.0) }).await;
    let ServerMsg::Cursors(cursors) = ana.until(|_, m| matches!(m, ServerMsg::Cursors(_))).await else {
        unreachable!()
    };
    assert_eq!(cursors, [(bob.me, "Bob".into(), Pos::new(3.0, 4.0))]);
    bob.send(ClientMsg::PingMap { at: Pos::new(5.0, 5.0) }).await;
    ana.until(|_, m| matches!(m, ServerMsg::MapPing { from, .. } if from == "Bob"))
        .await;

    // One of two rulers leaving changes nothing for the realm, and Bob may return although it is empty.
    ana.send(ClientMsg::Leave).await;
    bob.until(|c, _| c.players.len() == 1).await;
    bob.watch(Duration::from_millis(500)).await;
    assert_eq!(bob.ruler_of(ai).unwrap(), (Ruler::Human, vec!["Bob".into()]));
    bob.send(ClientMsg::Leave).await;
    let bob = Client::play(s.addr, 2, "Bob", JoinMode::CoRule(ai)).await;
    assert!(bob.resumed);
}

#[tokio::test]
async fn bad_versions_and_passwords_are_refused() {
    let cfg = ServerConfig {
        password: Some("hunter2".into()),
        ..config()
    };
    let s = spawn_with(cfg, quick()).unwrap();
    let of_version = |version| Hello {
        version,
        ..hello(1, "Ana")
    };
    let wrong = Hello {
        password: Some("hunter3".into()),
        ..hello(1, "Ana")
    };
    for (hello, expect) in [
        // Whoever has to update is told so. The first release had 9.
        (
            of_version(PROTOCOL_VERSION + 1),
            "This server is older than your game. Its owner has to update it.",
        ),
        (
            of_version(9),
            "Your game is older than this server. Please update your game.",
        ),
        (hello(1, "Ana"), "needs a password"),
        (wrong, "Wrong password"),
    ] {
        let mut c = Client::connect(s.addr).await;
        c.send(ClientMsg::Hello(hello)).await;
        let reason = c.refused().await;
        assert!(reason.contains(expect), "{reason}");
        assert!(c.next().await.is_none(), "closed after refusal");
    }
    // A future version whose message we cannot even decode.
    let mut c = Client::connect(s.addr).await;
    c.ws.send(Message::Binary(vec![0, 99, 1, 2, 3].into())).await.unwrap();
    assert!(c.refused().await.contains("older"));

    Client::lobby(
        s.addr,
        Hello {
            password: Some("hunter2".into()),
            ..hello(1, "Ana")
        },
    )
    .await;
}

#[tokio::test]
async fn hostile_input_only_hurts_the_sender() {
    let s = server();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;

    let mut seed = 1u32;
    let mut noise = |n: usize| -> Vec<u8> {
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        };
        (0..n).map(|_| next()).collect()
    };
    for i in 0..40 {
        let mut c = Client::connect(s.addr).await;
        if i % 2 == 0 {
            c.send(ClientMsg::Hello(hello(50, "Mallory"))).await;
        }
        let _ = c.ws.send(Message::Binary(noise(1 + i * 3).into())).await;
        while c.next().await.is_some() {}
    }
    // Too big, wrong type, nonsense order of messages.
    let mut c = Client::lobby(s.addr, hello(51, "Mallory")).await;
    let _ = c.ws.send(Message::Binary(vec![0; MAX_CLIENT_FRAME + 1].into())).await;
    while c.next().await.is_some() {}
    let mut c = Client::lobby(s.addr, hello(52, "Mallory")).await;
    let _ = c.ws.send(Message::Text("hi".into())).await;
    c.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    let mut c = Client::lobby(s.addr, hello(53, "Mallory")).await;
    c.send(ClientMsg::Command {
        seq: 1,
        command: Command::HoldFestival,
    })
    .await;
    c.send(ClientMsg::AnswerCoRule {
        player: PlayerId(1),
        accept: true,
    })
    .await;
    c.send(ClientMsg::Hello(hello(1, "Ana"))).await;
    c.send(ClientMsg::Join(JoinMode::TakeOver(CivId(999)))).await;
    c.refused().await;
    // Not a WebSocket at all.
    let mut raw = TcpStream::connect(s.addr).await.unwrap();
    raw.write_all(&noise(9000)).await.unwrap();
    let _ = raw.read_to_end(&mut Vec::new()).await;
    // A web page trying its luck.
    let mut raw = TcpStream::connect(s.addr).await.unwrap();
    raw.write_all(b"GET / HTTP/1.1\r\nOrigin: http://evil\r\nUpgrade: websocket\r\n\r\n")
        .await
        .unwrap();
    let mut answer = String::new();
    raw.read_to_string(&mut answer).await.unwrap();
    assert!(answer.contains("403"));

    let far = TilePos::new(u16::MAX, u16::MAX);
    let pos = Pos::new(f32::MAX, -f32::MAX);
    let ids: Vec<_> = ana.units.keys().copied().collect();
    let nobody = CivId(u16::MAX);
    let b = BuildingId(u32::MAX);
    let mine = *ana.buildings.keys().next().unwrap();
    for cmd in [
        Command::Build {
            kind: BuildingKind::GrandCathedral,
            at: far,
        },
        Command::BuildRoad { tiles: vec![far; 1000] },
        Command::BuildWall { tiles: vec![far; 1000] },
        Command::RemoveRoad { tiles: vec![far; 5000] },
        Command::Demolish { building: b },
        Command::SetWorkers {
            building: mine,
            workers: Some(255),
        },
        Command::SetPriority {
            building: mine,
            priority: 255,
        },
        Command::CancelTrain {
            building: mine,
            index: 255,
        },
        Command::Train {
            building: mine,
            unit: UnitKind::Warlord,
        },
        Command::SetRally {
            building: mine,
            at: Some(pos),
        },
        Command::Move {
            units: ids.clone(),
            to: pos,
            attack: true,
        },
        Command::Move {
            units: ids.clone(),
            to: Pos::new(f32::NAN, 1.0),
            attack: true,
        },
        Command::AttackUnit {
            units: ids.clone(),
            target: ids.first().copied().unwrap_or_default(),
        },
        Command::AttackBuilding {
            units: ids,
            target: mine,
        },
        Command::QueueResearch {
            techs: vec![Tech::ALL[0]; 1000],
        },
        Command::SetPolicy {
            slot: 255,
            policy: None,
        },
        Command::AnswerDilemma {
            dilemma: Dilemma::ALL[0],
            option: 255,
        },
        Command::MarketTrade {
            resource: Resource::Gold,
            amount: i32::MIN,
        },
        Command::MarketTrade {
            resource: Resource::Food,
            amount: i32::MIN,
        },
        Command::MarketTrade {
            resource: Resource::Food,
            amount: i32::MAX,
        },
        Command::CreateRoute {
            caravan: UnitId(u32::MAX),
            from: b,
            to: mine,
        },
        Command::Propose {
            to: nobody,
            deal: Deal::Alliance,
        },
        Command::Propose {
            to: ana.civ,
            deal: Deal::Exchange {
                give: vec![(Resource::Food, u32::MAX); 9],
                take: vec![],
            },
        },
        Command::Respond {
            offer: OfferId(u32::MAX),
            accept: true,
        },
        Command::DeclareWar { on: nobody },
        Command::DeclareWar { on: ana.civ },
        Command::BreakPact { with: nobody },
        Command::SendGift {
            to: nobody,
            resource: Resource::Gold,
            amount: u32::MAX,
        },
        Command::SendGift {
            to: ana.civ,
            resource: Resource::Gold,
            amount: u32::MAX,
        },
    ] {
        let _ = ana.order(cmd).await;
    }
    ana.send(ClientMsg::Cursor {
        at: Pos::new(f32::NAN, f32::INFINITY),
    })
    .await;
    ana.send(ClientMsg::PingMap { at: pos }).await;

    // Far more orders than anyone needs: refused, not queued.
    for seq in 0..900 {
        ana.send(ClientMsg::Command {
            seq: 10_000 + seq,
            command: Command::Demolish { building: b },
        })
        .await;
    }
    ana.until(|_, m| {
        matches!(
            m,
            ServerMsg::CommandResult {
                seq: 10_899,
                result: Err(CommandError::NotNow)
            }
        )
    })
    .await;
    ana.send(ClientMsg::Ping { nonce: 5 }).await;
    ana.until(|_, m| *m == ServerMsg::Pong { nonce: 5 }).await;
    assert!(s.is_running());
}

#[tokio::test]
async fn slow_clients_do_not_stall_others() {
    let tuning = Tuning {
        idle_timeout: Duration::from_secs(3),
        grace: Duration::from_secs(60),
        ..quick()
    };
    let s = spawn_with(config(), tuning).unwrap();
    let mut fast = Client::play(s.addr, 1, "Fast", JoinMode::Auto).await;
    let mut slow = Client::play(s.addr, 2, "Slow", JoinMode::Auto).await;
    fast.until(|c, _| c.players.len() == 2).await;

    // `slow` stops reading. Its queue may fill up, but `fast` must keep getting updates on time.
    let (mut last, mut worst) = (Instant::now(), Duration::ZERO);
    let end = last + Duration::from_secs(8);
    while Instant::now() < end {
        fast.send(ClientMsg::Ping { nonce: 1 }).await;
        fast.until(|_, m| matches!(m, ServerMsg::World(_))).await;
        worst = worst.max(last.elapsed());
        last = Instant::now();
    }
    assert!(worst < Duration::from_millis(2000), "gap of {worst:?}");
    // It answered no pings either, so by now it has been let go, with its seat kept.
    fast.until(|c, _| c.players.len() == 1).await;
    slow.watch(Duration::from_millis(500)).await;
    let back = Client::play(s.addr, 2, "Slow", JoinMode::Auto).await;
    assert_eq!(back.civ, slow.civ);
}

#[tokio::test]
async fn worlds_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.hearth");
    let cfg = ServerConfig {
        save_path: Some(path.clone()),
        ..config()
    };

    let s = spawn_with(cfg.clone(), quick()).unwrap();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let house = build_something(&mut ana).await;
    ana.until(|c, m| matches!(m, ServerMsg::World(_)) && c.world.tick > 20)
        .await;
    assert!(spawn_with(cfg.clone(), quick()).is_err(), "one server per save");
    s.stop();
    ana.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;

    let bytes = fs::read(&path).unwrap();
    assert!(!bytes.windows(32).any(|w| w == token(1)), "tokens are never stored");

    let s = spawn_with(cfg.clone(), quick()).unwrap();
    let mut bob = Client::play(s.addr, 2, "Bob", JoinMode::Auto).await;
    let civ = ana.civ;
    bob.until(|c, _| c.ruler_of(civ).is_some_and(|r| r.0 == Ruler::Steward))
        .await;
    let back = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    assert_eq!((back.civ, back.resumed), (civ, true));
    assert!(back.buildings.contains_key(&house));
    assert!(back.world.tick > 20);
    assert!(back.tiles.len() >= ana.tiles.len());
    drop(s);

    // A damaged save stops the server from starting and stays as it is.
    let mut bytes = fs::read(&path).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 0xff;
    fs::write(&path, &bytes).unwrap();
    let error = format!("{:#}", spawn_with(cfg, quick()).err().unwrap());
    assert!(error.contains("left untouched"), "{error}");
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

/// `tests/v0.1.0` was made by that release: a world with a mod and two rulers on a server with a password, and the same mod as its
/// library keeps it. Nobody may lose their world to an update.
#[tokio::test]
async fn worlds_from_the_first_release_live_on() {
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/v0.1.0");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.hearth");
    fs::copy(old.join("world.hearth"), &path).unwrap();
    let cfg = ServerConfig {
        save_path: Some(path),
        password: Some("moss".into()),
        ..config()
    };
    // Twice, because the second time it is a save of our own.
    for _ in 0..2 {
        let s = spawn_with(cfg.clone(), quick()).unwrap();
        for (n, name, realm) in [(1, "Ann", "Oakhearth"), (2, "Bob", "Thornwick")] {
            let hello = Hello {
                password: Some("moss".into()),
                ..hello(n, name)
            };
            let mut c = Client::lobby(s.addr, hello).await;
            assert_eq!(c.lobby.as_ref().unwrap().packs[0].name, "Ferry Tales");
            c.join(JoinMode::Auto).await;
            c.until(|c, _| !c.civs.is_empty()).await;
            assert!(c.resumed && c.size == (128, 128), "{name} has kept their seat");
            assert_eq!(c.civs.iter().find(|v| v.id == c.civ).unwrap().name, realm);
            assert!(!c.buildings.is_empty() && c.world.tick > 20);
        }
        s.stop();
    }
    let m = Library::new(old.join("library")).a_mod("ferry_tales").unwrap();
    assert_eq!(m.info.name, "Ferry Tales");
}

#[tokio::test]
async fn solo_worlds_wait_for_their_player() {
    let s = spawn_with(ServerConfig { solo: true, ..config() }, quick()).unwrap();
    let ticks = || s.stats().ticks.load(Relaxed);
    sleep(Duration::from_millis(400)).await;
    assert_eq!(ticks(), 0);
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    ana.send(ClientMsg::SetSpeed(3)).await;
    ana.until(|c, _| c.world.speed == 3).await;
    let before = ticks();
    ana.watch(Duration::from_secs(1)).await;
    assert!((20..=36).contains(&(ticks() - before)), "{}", ticks() - before);
    ana.send(ClientMsg::SetSpeed(0)).await;
    ana.until(|c, _| c.world.speed == 0).await;
    let paused = ticks();
    build_something(&mut ana).await;
    assert_eq!(ticks(), paused, "building works while paused");
    ana.send(ClientMsg::SetSpeed(2)).await;
    ana.until(|c, _| c.world.speed == 2).await;
    drop(ana);
    sleep(Duration::from_millis(300)).await;
    let gone = ticks();
    sleep(Duration::from_millis(400)).await;
    assert_eq!(ticks(), gone);
    let ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    assert_eq!(ana.world.speed, 2, "carries on as before");
}

#[tokio::test]
async fn full_servers_keep_seats_for_returning_rulers() {
    let s = spawn_with(
        ServerConfig {
            max_players: 1,
            ..config()
        },
        quick(),
    )
    .unwrap();
    let ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let mut bob = Client::lobby(s.addr, hello(2, "Bob")).await;
    drop(ana);
    bob.send(ClientMsg::Join(JoinMode::Auto)).await;
    assert!(bob.refused().await.contains("full"));
    bob.until(|_, m| matches!(m, ServerMsg::Lobby(_))).await;
    sleep(Duration::from_millis(900)).await;
    bob.join(JoinMode::Auto).await;
}

#[tokio::test]
async fn full_worlds_offer_an_existing_realm() {
    let s = server();
    let mut players = Vec::new();
    let is_told = |c: &Client| {
        c.notices
            .iter()
            .any(|n| n.starts_with("The world is full, so you now rule "))
    };
    let refusal = loop {
        let n = players.len() as u8 + 1;
        assert!(n < 30, "the world never fills up");
        let mut c = Client::lobby(s.addr, hello(n, &format!("P{n}"))).await;
        let vacant: Vec<_> = c
            .lobby
            .as_ref()
            .unwrap()
            .civs
            .iter()
            .filter(|c| c.ruler == Ruler::Ai)
            .map(|c| c.id)
            .collect();
        c.send(ClientMsg::Join(JoinMode::Auto)).await;
        let mut refused = None;
        c.until(|c, m| {
            if let ServerMsg::Refused { reason } = m {
                refused = Some(reason.clone());
            }
            refused.is_some() || c.own.is_some()
        })
        .await;
        if let Some(reason) = refused {
            assert!(vacant.is_empty());
            break reason;
        }
        if vacant.contains(&c.civ) {
            c.until(|c, _| is_told(c)).await;
            assert!(!c.resumed);
            // Being strict about new realms.
            let mut picky = Client::lobby(s.addr, hello(100, "Picky")).await;
            picky.send(ClientMsg::Join(JoinMode::NewCiv)).await;
            assert!(picky.refused().await.contains("no room"));
        }
        players.push(c);
    };
    assert!(refusal.contains("alongside"), "{refusal}");
    assert_eq!(
        players.iter().filter(|c| is_told(c)).count(),
        2,
        "both AI realms were handed out"
    );
}

#[tokio::test]
async fn abandoned_realms_can_be_taken_over() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = ServerConfig {
        save_path: Some(dir.path().join("world.hearth")),
        abandon_after: Duration::from_secs(3),
        ..config()
    };
    let s = spawn_with(cfg.clone(), quick()).unwrap();
    let mut bob = Client::play(s.addr, 2, "Bob", JoinMode::Auto).await;
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let civ = ana.civ;
    let ruler = move |c: &Client| c.ruler_of(civ).map(|r| r.0);
    ana.send(ClientMsg::Leave).await;
    bob.until(|c, _| ruler(c) == Some(Ruler::Steward)).await;
    let left = Instant::now();
    bob.until(|c, _| ruler(c) == Some(Ruler::Ai)).await;
    assert!(left.elapsed() > Duration::from_millis(2500), "{:?}", left.elapsed());
    bob.until(|c, _| c.notices.iter().any(|n| n.contains("has been abandoned")))
        .await;

    // Back before anyone else took it. Bob has been here all along and keeps his.
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    assert_eq!((ana.civ, ana.resumed), (civ, true));
    bob.until(|c, _| ruler(c) == Some(Ruler::Human)).await;
    assert_eq!(bob.ruler_of(bob.civ).unwrap().0, Ruler::Human);

    // Time spent switched off counts.
    ana.send(ClientMsg::Leave).await;
    bob.until(|c, _| ruler(c) == Some(Ruler::Steward)).await;
    s.stop();
    sleep(Duration::from_secs(3)).await;
    let s = spawn_with(cfg, quick()).unwrap();
    let mut eve = Client::lobby(s.addr, hello(3, "Eve")).await;
    let led_by_ai = |l: &Lobby| l.civs.iter().any(|c| c.id == civ && c.ruler == Ruler::Ai);
    eve.until(|c, _| c.lobby.as_ref().is_some_and(led_by_ai)).await;
    eve.join(JoinMode::TakeOver(civ)).await;
    assert_eq!((eve.civ, eve.resumed), (civ, false));

    let mut ana = Client::lobby(s.addr, hello(1, "Ana")).await;
    assert_eq!(ana.lobby.as_ref().unwrap().yours, None);
    ana.join(JoinMode::Auto).await;
    assert_ne!(ana.civ, civ);
    assert!(!ana.resumed);
    ana.until(|c, _| c.notices.iter().any(|n| n.contains("while you were away")))
        .await;
    drop(ana);
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    assert!(ana.resumed);
    ana.watch(Duration::from_millis(500)).await;
    assert!(
        !ana.notices.iter().any(|n| n.contains("while you were away")),
        "told only once"
    );
}

#[tokio::test]
async fn realms_are_never_abandoned_in_solo_games_or_when_turned_off() {
    let solo = ServerConfig {
        solo: true,
        max_players: 2,
        abandon_after: Duration::from_millis(1),
        ..config()
    };
    let never = ServerConfig {
        abandon_after: Duration::ZERO,
        ..config()
    };
    for cfg in [solo, never] {
        let s = spawn_with(cfg, quick()).unwrap();
        let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
        let mut bob = Client::play(s.addr, 2, "Bob", JoinMode::Auto).await;
        let civ = ana.civ;
        ana.send(ClientMsg::Leave).await;
        bob.until(|c, _| c.ruler_of(civ).is_some_and(|r| r.0 == Ruler::Steward))
            .await;
        bob.watch(Duration::from_millis(2500)).await;
        assert_eq!(bob.ruler_of(civ).unwrap().0, Ruler::Steward);
    }
}

#[tokio::test]
async fn a_proxy_that_hides_addresses_makes_nobody_local() {
    let solo = ServerConfig {
        solo: true,
        max_players: 9,
        ..config()
    };
    let behind_proxy = Tuning {
        trust_proxy: true,
        claims_per_ip: 1,
        connections_per_ip: 2,
        ..quick()
    };
    let tunnelled = Tuning {
        trust_proxy: false,
        ..behind_proxy.clone()
    };
    for (cfg, tuning) in [(solo, behind_proxy), (config(), tunnelled)] {
        let s = spawn_with(cfg, tuning).unwrap();
        let ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
        assert!(!ana.host);
        let mut bob = Client::lobby(s.addr, hello(2, "Bob")).await;
        bob.send(ClientMsg::Join(JoinMode::Auto)).await;
        assert!(bob.refused().await.contains("claimed several"));
        let mut third = TcpStream::connect(s.addr).await.unwrap();
        third
            .write_all(b"GET / HTTP/1.1\r\nUpgrade: websocket\r\n\r\n")
            .await
            .unwrap();
        assert!(
            !matches!(third.read(&mut [0; 9]).await, Ok(1..)),
            "one connection too many"
        );
    }
}

#[tokio::test]
async fn health_check() {
    let s = server();
    let addr = s.addr;
    let _ana = Client::play(addr, 1, "Ana", JoinMode::Auto).await;
    sleep(Duration::from_millis(300)).await;
    let body = tokio::task::spawn_blocking(move || check_health(addr))
        .await
        .unwrap()
        .unwrap();
    assert!(
        body.contains(r#""players":1"#) && body.contains(r#""year":1"#) && body.contains("version"),
        "{body}"
    );
}

#[tokio::test]
async fn solo_games_can_be_opened_while_playing() {
    let solo = ServerConfig {
        solo: true,
        max_players: 1,
        ..config()
    };
    let s = spawn_with(solo, quick()).unwrap();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    // Opened from the pause menu, so the world stands still.
    ana.send(ClientMsg::SetSpeed(0)).await;
    ana.until(|c, _| c.world.speed == 0).await;
    let at = s.door().open(([127, 0, 0, 1], 0).into(), 4).unwrap();
    assert_ne!(at.port(), s.addr.port());

    let bob = Client::play(at, 2, "Bob", JoinMode::Auto).await;
    assert_eq!(bob.lobby.as_ref().unwrap().max_players, 4);
    assert_ne!(bob.civ, ana.civ);
    // Ana never lost her connection, and shared worlds do not wait for one ruler.
    ana.until(|c, _| c.players.len() == 2 && c.world.speed == 1).await;
    ana.send(ClientMsg::SetSpeed(0)).await;
    ana.watch(Duration::from_millis(500)).await;
    assert_eq!(ana.world.speed, 1);
    // What the host orders is still done in her own realm, not in that of the guest who came through the new door.
    let mut bob = bob;
    ana.order(Command::Research {
        tech: Tech::Agriculture,
    })
    .await
    .unwrap();
    ana.until(|c, _| c.own.as_ref().is_some_and(|o| o.researching == Some(Tech::Agriculture)))
        .await;
    bob.watch(Duration::from_millis(500)).await;
    assert_eq!(bob.own.as_ref().and_then(|o| o.researching), None);

    // The host quits: her guests are told so, and not to wait for her.
    let door = s.door();
    let stopping = tokio::task::spawn_blocking(move || s.stop());
    let bye = bob.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(
        matches!(bye, ServerMsg::Goodbye { reason, back_soon: false } if hm_words::english(&reason).contains("host has closed"))
    );
    stopping.await.unwrap();
    // A door to a server that is gone leads nowhere, quietly.
    let _ = door.open(([127, 0, 0, 1], 0).into(), 4);
}

#[tokio::test]
async fn shared_servers_ask_everyone_to_come_back() {
    let s = server();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    s.stop();
    let bye = ana.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(matches!(bye, ServerMsg::Goodbye { back_soon: true, .. }));
}

/// Says a few things to a server that has hung up long ago, as somebody whose game was stuck for a moment.
async fn chatter(c: &mut Client) {
    for n in 0..3 {
        c.send(ClientMsg::Ping { nonce: n }).await;
        sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_was_not_listening_hears_that_the_server_stops() {
    let s = server();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    sleep(Duration::from_millis(500)).await;
    tokio::task::spawn_blocking(move || s.stop()).await.unwrap();
    chatter(&mut ana).await;
    let bye = ana.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(matches!(bye, ServerMsg::Goodbye { back_soon: true, .. }));
}

/// The server goes on without them, and their line has not delivered everything yet.
#[tokio::test(flavor = "multi_thread")]
async fn whoever_is_behind_hears_the_goodbye() {
    let s = server();
    let socket = tokio::net::TcpSocket::new_v4().unwrap();
    socket.set_recv_buffer_size(4096).unwrap();
    let slow = socket.connect(s.addr).await.unwrap();
    let mut old = Client::over(slow, s.addr, None).await.unwrap();
    old.send(ClientMsg::Hello(hello(1, "Ana"))).await;
    old.until(|c, _| c.lobby.is_some()).await;
    old.send(ClientMsg::Join(JoinMode::Auto)).await;
    sleep(Duration::from_millis(500)).await;
    let _new = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    sleep(Duration::from_millis(1500)).await;
    chatter(&mut old).await;
    let bye = old.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
    assert!(matches!(bye, ServerMsg::Goodbye { back_soon: false, reason } if reason.contains("somewhere else")));
}

/// They went on talking, and the server did not listen any more.
#[tokio::test(flavor = "multi_thread")]
async fn whoever_is_refused_hears_why() {
    let s = server();
    let mut bob = Client::connect(s.addr).await;
    let old_version = Hello {
        version: 1,
        ..hello(2, "Bob")
    };
    bob.send(ClientMsg::Hello(old_version)).await;
    chatter(&mut bob).await;
    sleep(Duration::from_millis(500)).await;
    chatter(&mut bob).await;
    bob.refused().await;
}

/// Nobody who quits their own game wants to wait.
#[tokio::test(flavor = "multi_thread")]
async fn stopping_is_quick() {
    let s = server();
    let mut all = vec![
        Client::play(s.addr, 1, "Ana", JoinMode::Auto).await,
        Client::play(s.addr, 2, "Bob", JoinMode::Auto).await,
    ];
    let listening = all.drain(..).map(|mut c| {
        tokio::spawn(async move {
            c.until(|_, m| matches!(m, ServerMsg::Goodbye { .. })).await;
        })
    });
    let listening: Vec<_> = listening.collect();
    sleep(Duration::from_millis(300)).await;
    let start = Instant::now();
    tokio::task::spawn_blocking(move || s.stop()).await.unwrap();
    assert!(start.elapsed() < Duration::from_millis(1000), "{:?}", start.elapsed());
    for l in listening {
        l.await.unwrap();
    }
    // Even if somebody has gone to sleep.
    let s = server();
    let _stuck = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let start = Instant::now();
    tokio::task::spawn_blocking(move || s.stop()).await.unwrap();
    assert!(start.elapsed() < Duration::from_millis(3000), "{:?}", start.elapsed());
}

type Delay = fn(Duration) -> Duration;

/// Passes everything on, but only after a while that `delay` gives, from the time since the beginning.
async fn detour(to: std::net::SocketAddr, delay: Delay) -> std::net::SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let start = Instant::now();
    tokio::spawn(async move {
        let (near, _) = listener.accept().await.unwrap();
        let far = TcpStream::connect(to).await.unwrap();
        let ((near_in, near_out), (far_in, far_out)) = (near.into_split(), far.into_split());
        for (mut from, mut to) in [(near_in, far_out), (far_in, near_out)] {
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<(Instant, Vec<u8>)>();
            tokio::spawn(async move {
                loop {
                    let mut part = vec![0; 16 * 1024];
                    let Ok(n @ 1..) = from.read(&mut part).await else {
                        return;
                    };
                    part.truncate(n);
                    let now = Instant::now();
                    let _ = tx.send((now + delay(now - start), part));
                }
            });
            tokio::spawn(async move {
                while let Some((at, part)) = rx.recv().await {
                    tokio::time::sleep_until(at.into()).await;
                    if to.write_all(&part).await.is_err() {
                        return;
                    }
                }
            });
        }
    });
    addr
}

/// Somebody plays over a line that gets longer or stumbles, and gives orders all the time. Their world must not stand still.
/// Takes a minute, because the server does not doubt a line earlier. The unit tests of `flow` play the same in no time.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "takes a minute"]
async fn the_world_goes_on_over_long_lines() {
    let ms = Duration::from_millis;
    let lines: [(&str, Delay); 3] = [
        ("stumbles", |t| {
            Duration::from_millis(if t.as_secs() == 35 { 750 } else { 150 })
        }),
        ("longer", |t| {
            Duration::from_millis(if t.as_secs() < 35 { 5 } else { 200 })
        }),
        ("much longer", |t| {
            Duration::from_millis(if t.as_secs() < 35 { 5 } else { 500 })
        }),
    ];
    let mut all = Vec::new();
    for (name, delay) in lines {
        all.push(tokio::spawn(async move {
            let s = server();
            let addr = detour(s.addr, delay).await;
            let mut ana = Client::play(addr, 1, "Ana", JoinMode::Auto).await;
            let (start, mut news, mut pause, mut count, mut seq) = (Instant::now(), Instant::now(), ms(0), 0, 0);
            let mut orders = tokio::time::interval(ms(300));
            while start.elapsed() < Duration::from_secs(65) {
                tokio::select! {
                    _ = orders.tick() => {
                        seq += 1;
                        ana.send(ClientMsg::Command { seq, command: Command::Follow { person: PersonId(9_999_999), on: true } }).await;
                    }
                    m = ana.recv() => if matches!(m, ServerMsg::World(_)) {
                        pause = pause.max(news.elapsed());
                        news = Instant::now();
                        count += (start.elapsed() > Duration::from_secs(40)) as u32;
                    }
                }
            }
            println!("{name}: {count} updates in the last 25 seconds, longest pause {pause:?}");
            (name, count, pause.max(news.elapsed()))
        }));
    }
    for one in all {
        let (name, count, pause) = one.await.unwrap();
        assert!(pause < Duration::from_secs(5), "{name}: {pause:?}");
        // One each second, if nothing is left out.
        assert!(count > 20, "{name}: {count}");
    }
}

/// Questions of somebody who is behind wait for them to catch up.
#[tokio::test(flavor = "multi_thread")]
async fn no_question_is_forgotten() {
    let s = server();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let hall = ana.buildings.values().find(|b| b.kind == BuildingKind::TownCenter);
    let hall = hall.expect("everybody starts with one").id;
    let who = ana.who_is_at(hall).await[0].id;
    sleep(Duration::from_millis(1500)).await;
    ana.send(ClientMsg::Folk(FolkQuery::Places(vec![hall]))).await;
    ana.send(ClientMsg::Folk(FolkQuery::Person(who))).await;
    sleep(Duration::from_millis(200)).await;
    let (mut places, mut person) = (false, false);
    ana.until(|_, m| {
        places |= matches!(m, ServerMsg::Places(_));
        person |= matches!(m, ServerMsg::Person { .. });
        places && person
    })
    .await;
}

#[tokio::test]
async fn joining_twice_enters_once() {
    let s = server();
    let mut ana = Client::lobby(s.addr, hello(1, "Ana")).await;
    for _ in 0..8 {
        ana.send(ClientMsg::Join(JoinMode::Auto)).await;
    }
    let mut welcomes = 0;
    ana.until(|_, m| {
        assert!(
            !matches!(m, ServerMsg::Refused { .. }),
            "not a word about joining too often"
        );
        welcomes += matches!(m, ServerMsg::Welcome { .. }) as u32;
        matches!(m, ServerMsg::World(w) if w.tick > 10)
    })
    .await;
    assert_eq!(welcomes, 1);
}

#[tokio::test]
async fn returning_rulers_hear_what_happened() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = ServerConfig {
        save_path: Some(dir.path().join("world.hearth")),
        ..config()
    };
    let fast = Tuning {
        time_lapse: 40,
        grace: Duration::from_secs(300),
        ..quick()
    };
    let s = spawn_with(cfg.clone(), fast.clone()).unwrap();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let left_at = ana.world.tick;
    ana.send(ClientMsg::Leave).await;
    let ticks = |s: &ServerHandle| s.stats().ticks.load(Relaxed);
    while ticks(&s) < 200 {
        sleep(Duration::from_millis(20)).await;
    }
    s.stop();

    // The report spans restarts.
    let s = spawn_with(cfg, fast).unwrap();
    while ticks(&s) < 2 * TICKS_PER_DAY {
        sleep(Duration::from_millis(20)).await;
    }
    let told = |c: &Client| c.notices.iter().filter(|n| n.contains("While you were away")).count();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    ana.until(|c, _| told(c) == 1).await;
    let text = ana
        .notices
        .iter()
        .find(|n| n.starts_with("While you were away, "))
        .unwrap();
    assert!(
        text.contains("day") && text.contains("Citizens") && text.contains("Buildings"),
        "{text}"
    );
    assert!(ana.world.tick > left_at + TICKS_PER_DAY);

    // News is kept from the moment the connection drops, not only once a steward steps in.
    drop(ana);
    sleep(Duration::from_millis(200)).await;
    let back_at = ticks(&s) + 800;
    while ticks(&s) < back_at {
        sleep(Duration::from_millis(20)).await;
    }
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    ana.until(|c, _| told(c) == 1).await;

    // Neither a blip nor a stranger's first visit is worth a report.
    drop(ana);
    sleep(Duration::from_millis(100)).await;
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    let mut bob = Client::play(s.addr, 2, "Bob", JoinMode::Auto).await;
    ana.watch(Duration::from_millis(400)).await;
    bob.watch(Duration::from_millis(400)).await;
    assert_eq!((told(&ana), told(&bob)), (0, 0));
}

#[tokio::test(flavor = "multi_thread")]
async fn co_rulers_run_the_same_towns_and_read_the_same_book() {
    let s = server();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    ana.agreeable = true;
    ana.until(|c, _| c.chronicle.is_some()).await;
    let founded = |c: &Client| {
        let told = c.chronicle.as_ref().unwrap();
        told.events
            .iter()
            .any(|e| e.civ == Some(c.civ) && e.kind == ChronicleKind::Founded)
    };
    assert!(founded(&ana));

    let realm = ana.civ;
    let (_, mut bob) = tokio::join!(
        ana.watch(Duration::from_secs(2)),
        Client::play(s.addr, 2, "Bob", JoinMode::CoRule(realm))
    );
    assert_eq!(bob.civ, ana.civ);
    // Towns get their page with the first second of the world.
    let settled = |c: &Client| c.own.as_ref().is_some_and(|o| !o.life.towns.is_empty());
    ana.until(|c, _| settled(c)).await;
    bob.until(|c, _| settled(c)).await;
    let town = bob.own.as_ref().unwrap().life.towns[0].town;
    let focus = Focus::Arts;
    bob.order(Command::SetFocus { town, focus }).await.unwrap();
    let known = |c: &Client| c.own.as_ref().unwrap().life.towns[0].focus == Some(focus);
    ana.until(|c, _| known(c)).await;
    ana.until(|c, _| c.buildings[&town].focus == Some((focus, 0))).await;
    bob.until(|c, _| known(c) && c.chronicle.is_some()).await;
    assert!(founded(&bob));
}

#[tokio::test(flavor = "multi_thread")]
async fn co_rulers_know_the_same_people_and_strangers_do_not() {
    let s = server();
    let mut ana = Client::play(s.addr, 1, "Ana", JoinMode::Auto).await;
    ana.agreeable = true;
    let realm = ana.civ;
    let hall = |c: &Client| {
        let mut all = c.buildings.values();
        all.find(|b| b.owner == realm && b.kind == BuildingKind::TownCenter)
            .map(|b| b.id)
    };
    ana.until(|c, _| hall(c).is_some()).await;
    let hall = hall(&ana).unwrap();
    let there = ana.who_is_at(hall).await;
    assert!(there.iter().all(|p| p.home == Some(hall)));
    let who = there.iter().find(|p| u32::from(p.age) > GROWN_UP).unwrap().id;
    let known = ana.ask_about(who).await.unwrap();
    assert!(known.detail.as_ref().is_some_and(|d| !d.tale.is_empty()));

    let (_, mut bob) = tokio::join!(
        ana.watch(Duration::from_secs(2)),
        Client::play(s.addr, 2, "Bob", JoinMode::CoRule(realm))
    );
    let same = bob.ask_about(who).await.unwrap();
    assert_eq!((same.name, same.age), (known.name.clone(), known.age));
    // One of them follows somebody, and both hear about it.
    bob.order(Command::Follow { person: who, on: true }).await.unwrap();
    let follows = |c: &Client| c.folk.as_ref().is_some_and(|f| f.pins.iter().any(|p| p.id == who));
    ana.until(|c, _| follows(c)).await;
    bob.until(|c, _| follows(c)).await;

    // On the other side of the map nobody has ever heard of them.
    let mut eve = Client::play(s.addr, 3, "Eve", JoinMode::NewCiv).await;
    assert_ne!(eve.civ, realm);
    assert_eq!(eve.ask_about(who).await, None);
    assert_eq!(
        eve.order(Command::Follow { person: who, on: true }).await,
        Err(CommandError::Gone)
    );
    // Asking too often is not answered, and does no harm.
    for _ in 0..200 {
        eve.send(ClientMsg::Folk(FolkQuery::Places(vec![hall; MAX_PLACES * 4])))
            .await;
    }
    eve.watch(Duration::from_millis(300)).await;
    ana.watch(Duration::from_millis(300)).await;
    assert!(ana.ask_about(who).await.is_some());
}

#[tokio::test]
async fn a_scenario_waits_for_its_players_and_keeps_a_seat_for_a_friend() {
    let s = spawn_with(
        ServerConfig {
            sim: SimConfig::scenario(Scenario::TwoHearths),
            ..config()
        },
        quick(),
    )
    .unwrap();
    sleep(Duration::from_millis(500)).await;
    let mut a = Client::lobby(s.addr, hello(1, "Ana")).await;
    assert_eq!(
        a.lobby.as_ref().unwrap().scenario,
        Some((Scenario::TwoHearths, Stage::Waiting))
    );
    assert_eq!(
        s.stats().ticks.load(Relaxed),
        0,
        "the clock starts with the first founder"
    );
    // Nobody can start it from the throne of a rival, where the clock would never begin to run.
    let mut z = Client::lobby(s.addr, hello(9, "Zed")).await;
    let town = z.lobby.as_ref().unwrap().civs[0].id;
    z.send(ClientMsg::Join(JoinMode::TakeOver(town))).await;
    z.until(|_, m| matches!(m, ServerMsg::Refused { reason } if hm_words::english(reason).contains("has not begun")))
        .await;
    drop(z);
    a.join(JoinMode::Auto).await;
    a.until(|c, _| {
        c.own
            .as_ref()
            .is_some_and(|o| o.trial.as_ref().is_some_and(|t| t.elapsed > 0))
    })
    .await;
    assert_eq!(a.world.speed, 1);

    // Whoever comes next is given the other town, whichever way they ask.
    let mut b = Client::play(s.addr, 2, "Bo", JoinMode::NewCiv).await;
    assert_ne!(a.civ, b.civ);
    assert!(
        b.lobby.as_ref().unwrap().civs.iter().any(|c| c.id == b.civ),
        "it was there before"
    );
    b.until(|c, _| c.own.as_ref().is_some_and(|o| o.trial.is_some())).await;
    let trial = b.own.as_ref().unwrap().trial.clone().unwrap();
    assert_eq!(trial.scenario, Scenario::TwoHearths);
    b.until(|c, _| c.civs.iter().any(|x| x.id != c.civ && x.relation == Relation::Allied))
        .await;
    // The third founds a realm, and is told at the door that it is not part of this.
    let mut c = Client::play(s.addr, 3, "Cy", JoinMode::Auto).await;
    assert!(c.civ != a.civ && c.civ != b.civ);
    let stage = c.lobby.as_ref().unwrap().scenario.map(|s| s.1);
    assert_eq!(stage, Some(Stage::Running));
    c.until(|c, _| c.own.is_some()).await;
    assert!(c.own.as_ref().unwrap().trial.is_none());
    assert_ne!(trial.world, 0, "every world has a number of its own");
}
