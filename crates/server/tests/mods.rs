//! Worlds with maps, scenarios and mods from players: what joining clients are given, and what a save remembers.

mod common;

use common::*;
use hm_mods::{Hash, Kind, MapFile, Mod, samples};
use hm_protocol::*;
use hm_server::*;
use std::{path::Path, sync::Arc, time::Duration};

fn library() -> Library {
    Library::new("/nowhere/at/all")
}

fn with(l: Loadout) -> ServerConfig {
    ServerConfig {
        loadout: Arc::new(l),
        ..config()
    }
}

/// Fetches everything as the game does.
async fn fetch(c: &mut Client, lobby: &Lobby) -> Vec<Vec<u8>> {
    assert!(acceptable(&lobby.packs));
    let mut all = Vec::new();
    for (n, p) in lobby.packs.iter().enumerate() {
        let mut got = Vec::new();
        for part in 0..p.parts() {
            c.send(ClientMsg::WantPack { pack: n as u8, part }).await;
            loop {
                if let ServerMsg::PackPart { pack, part: q, bytes } = c.recv().await {
                    assert_eq!((usize::from(pack), q), (n, part));
                    got.extend(bytes);
                    break;
                }
            }
        }
        assert_eq!((got.len(), Hash::of(&got).0), (p.size as usize, p.hash));
        all.push(got);
    }
    all
}

#[tokio::test]
async fn whoever_joins_is_given_what_they_need() {
    let l = library()
        .loadout(&["ferry_tales".into()], Some("lamplighters"), None)
        .unwrap();
    let names = (l.mods()[0].info.name.clone(), l.fingerprint());
    let s = spawn_with(with(l), quick()).unwrap();
    let mut c = Client::lobby(s.addr, hello(1, "Ann")).await;
    let lobby = c.lobby.clone().unwrap();
    assert_eq!(lobby.map.as_deref(), Some("Lantern Isles"));
    assert_eq!(lobby.packs.len(), 2);
    assert_eq!((&lobby.packs[0].name, lobby.packs[1].scenario), (&names.0, true));
    let packs = fetch(&mut c, &lobby).await;
    // The client gets by without knowing what is going to happen.
    let theirs = Loadout::from_packs(&packs).unwrap();
    assert!(!String::from_utf8_lossy(&packs[1]).contains("nobody is singing"));
    assert_ne!(theirs.fingerprint(), names.1);
    assert_eq!(theirs.scenario().unwrap().card().unwrap().name, "The Lamplighters");
    // Questions that make no sense are not answered, and do no harm.
    for (pack, part) in [(9, 0), (0, u16::MAX), (255, 65535)] {
        c.send(ClientMsg::WantPack { pack, part }).await;
    }
    c.join(JoinMode::Auto).await;
    assert_eq!(c.size, (192, 144));
    c.watch(Duration::from_millis(600)).await;
    assert!(c.own.is_some());
}

#[tokio::test]
async fn nobody_can_have_the_packs_sent_for_ever() {
    let l = library().loadout(&["ferry_tales".into()], None, None).unwrap();
    let s = spawn_with(with(l), quick()).unwrap();
    // Asks and never reads. The server drops them rather than keep it all.
    let mut c = Client::lobby(s.addr, hello(1, "Greedy")).await;
    for _ in 0..900 {
        c.send(ClientMsg::WantPack { pack: 0, part: 0 }).await;
    }
    let mut d = Client::lobby(s.addr, hello(2, "Bob")).await;
    d.join(JoinMode::Auto).await;
    assert!(s.is_running());
}

fn write(root: &Path, m: &Mod) {
    Library::new(root).save_mod(m).unwrap();
}

#[tokio::test]
async fn saves_remember_their_mods() {
    let dir = tempfile::tempdir().unwrap();
    let mut files = samples::files("ferry_tales").unwrap();
    let toml = String::from_utf8(files["mod.toml"].clone()).unwrap();
    files.insert(
        "mod.toml".into(),
        toml.replace("\"ferry_tales\"", "\"my_tales\"").into_bytes(),
    );
    let mine = Mod::from_files(files.clone()).unwrap();
    write(dir.path(), &mine);
    let library = Library::new(dir.path());
    let cfg = |l: Loadout| ServerConfig {
        save_path: Some(dir.path().join("world.hearth")),
        library: dir.path().into(),
        ..with(l)
    };
    let l = library
        .loadout(&["my_tales".into()], Some("lamplighters"), None)
        .unwrap();
    drop(spawn_with(cfg(l), quick()).unwrap());
    // Everything comes back without being asked for.
    {
        let s = spawn_with(cfg(Loadout::default()), quick()).unwrap();
        let c = Client::lobby(s.addr, hello(1, "Ann")).await;
        let lobby = c.lobby.clone().unwrap();
        assert_eq!((lobby.packs.len(), lobby.map.as_deref()), (2, Some("Lantern Isles")));
    }
    let before = std::fs::read(dir.path().join("world.hearth")).unwrap();
    let why = || match spawn_with(cfg(Loadout::default()), quick()) {
        Ok(_) => panic!("it started"),
        Err(e) => hm_words::english(&format!("{e:#}")),
    };
    // Changed.
    files.insert(
        "names.toml".into(),
        b"[culture.rivermark]\ntowns = [\"Elsewhere\"]\n".to_vec(),
    );
    write(dir.path(), &Mod::from_files(files).unwrap());
    let text = why();
    assert!(
        text.contains("yours has been changed since") && text.contains("untouched"),
        "{text}"
    );
    // Gone.
    library.delete(Kind::Mod, "my_tales").unwrap();
    let text = why();
    assert!(text.contains("which is not here"), "{text}");
    assert!(
        std::fs::read(dir.path().join("world.hearth")).unwrap() == before,
        "the save was touched"
    );
    // Back again.
    write(dir.path(), &mine);
    spawn_with(cfg(Loadout::default()), quick()).unwrap();
}

/// Two servers with different mods in one process, as when somebody opens a game while another is still being saved.
#[tokio::test]
async fn two_servers_with_different_mods() {
    let l = library()
        .loadout(&["ferry_tales".into()], None, Some("four_rivers"))
        .unwrap();
    let a = spawn_with(with(l), quick()).unwrap();
    let b = spawn_with(config(), quick()).unwrap();
    let mut on_a = Client::lobby(a.addr, hello(1, "Ann")).await;
    let mut on_b = Client::lobby(b.addr, hello(2, "Bob")).await;
    for c in [&mut on_a, &mut on_b] {
        c.join(JoinMode::Auto).await;
        c.watch(Duration::from_millis(600)).await;
        let at = c.start;
        // The bakery is there in one world only.
        let kind = hm_content::BuildingKind::Added1;
        c.order(Command::Build { kind, at }).await.unwrap_err();
    }
    assert_eq!((on_a.size, on_b.size), ((160, 160), (192, 192)));
    assert!(on_b.lobby.unwrap().packs.is_empty());
    assert!(a.is_running() && b.is_running());
}

#[tokio::test]
async fn more_players_than_starting_places() {
    let mut m = MapFile::read("m", samples::text(Kind::Map, "four_rivers").unwrap()).unwrap();
    m.starts.truncate(1);
    let l = Loadout::new(Vec::new(), None, Some(m)).unwrap();
    let mut cfg = with(l);
    cfg.sim.ai_civs = 3;
    let s = spawn_with(cfg, quick()).unwrap();
    for n in 1..=3 {
        let mut c = Client::lobby(s.addr, hello(n, "Guest")).await;
        c.join(JoinMode::NewCiv).await;
        c.watch(Duration::from_millis(300)).await;
        assert!(c.own.is_some());
    }
}

/// What the settings ask for only matters to a world that is still to be made.
#[tokio::test]
async fn a_saved_world_needs_neither_its_map_nor_its_scenario() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::new(dir.path());
    let map = library.map("four_rivers").unwrap();
    library.save_map("home", &map).unwrap();
    // As the server does it at its start.
    let cfg = || {
        let (loadout, trouble) = match library.loadout(&[], None, Some("home")) {
            Ok(l) => (l, None),
            Err(p) => (Loadout::default(), Some(p[0].to_string())),
        };
        ServerConfig {
            save_path: Some(dir.path().join("world.hearth")),
            library: dir.path().into(),
            trouble,
            ..with(loadout)
        }
    };
    drop(spawn_with(cfg(), quick()).unwrap());
    library.delete(Kind::Map, "home").unwrap();
    {
        let s = spawn_with(cfg(), quick()).unwrap();
        let c = Client::lobby(s.addr, hello(1, "Ann")).await;
        assert_eq!(c.lobby.clone().unwrap().map, Some(map.name));
    }
    // Without a save it does matter, and it says what is missing.
    std::fs::rename(dir.path().join("world.hearth"), dir.path().join("kept.hearth")).unwrap();
    for n in 1..=3 {
        let _ = std::fs::remove_file(dir.path().join(format!("world.hearth.bak{n}")));
    }
    let why = match spawn_with(cfg(), quick()) {
        Ok(_) => panic!("it started"),
        Err(e) => hm_words::english(&format!("{e:#}")),
    };
    assert!(why.contains("There is no map \"home\" here."), "{why}");
}

/// The first who joins founds a realm of their own, however many rivals the scenario asks for.
#[tokio::test]
async fn a_crowded_scenario_begins_all_the_same() {
    let text = b"format = 1\nname = \"Crowd\"\n[world]\nsize = 128\nseed = 100\nrivals = 15\n";
    let s = hm_mods::scenario::Source::read("s", text).unwrap();
    let s = spawn_with(with(Loadout::new(Vec::new(), Some(s), None).unwrap()), quick()).unwrap();
    let mut c = Client::lobby(s.addr, hello(1, "Ann")).await;
    c.join(JoinMode::Auto).await;
    c.watch(Duration::from_millis(600)).await;
    assert!(c.own.as_ref().unwrap().trial.is_some());
}
