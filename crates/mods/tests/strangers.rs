//! What strangers and beginners write: nothing in it may stop a world, give away a secret, or cost anybody what they had before.

use hm_content::*;
use hm_mods::{Kind, Library, Loadout, MapFile, Mod, Pack, edit::Editor, pack::Files, read, samples, scenario::Source};
use hm_protocol::{CivId, TilePos};
use hm_sim::*;
use std::path::Path;

const HEAD: &str = "format = 1\nname = \"T\"\n";

/// A library in a new folder of its own, inside Cargo's folder for tests.
fn library(name: &str) -> Library {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("strangers_{name}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    Library::new(root)
}
fn a_mod(id: &str, files: &[(&str, &str)]) -> Mod {
    let info = format!("format = 1\nid = \"{id}\"\nname = \"{id}\"\nversion = \"1\"");
    let mut all = Files::from([("mod.toml".to_string(), info.into_bytes())]);
    all.extend(files.iter().map(|(n, t)| (n.to_string(), t.as_bytes().to_vec())));
    Mod::from_files(all).unwrap_or_else(|p| panic!("{p:#?}"))
}
fn scenario(text: &str) -> Source {
    Source::read("s.toml", format!("{HEAD}{text}").as_bytes()).unwrap()
}
fn play(text: &str) -> Loadout {
    Loadout::new(Vec::new(), Some(scenario(text)), None).unwrap_or_else(|p| panic!("{p:#?}"))
}
fn found(sim: &mut Sim) -> Option<CivId> {
    sim.spawn_civ(CivSpec {
        name: "Me".into(),
        culture: Culture::Rivermark,
        controller: Controller::Human,
    })
}
/// Lets some seconds pass and returns what this realm is told.
fn run(sim: &mut Sim, me: CivId, seconds: u32) -> Vec<String> {
    let mut out = Vec::new();
    for _ in 0..seconds * TICKS_PER_SECOND {
        sim.step();
        for e in sim.drain_events() {
            match e {
                SimEvent::Notice(Audience::Civ(c), n) if c == me => out.push(hm_words::english(&n.text)),
                _ => {}
            }
        }
    }
    out
}

// -- mods --

#[test]
fn a_town_hall_may_cost_anything() {
    for cost in ["{}", "{ wood = 120 }", "{ food = 500, gold = 1 }"] {
        let m = a_mod(
            "hall",
            &[(
                "buildings.toml",
                &format!("[change.town_center]\ncost = {cost}\n[change.house]\ncost = {{}}\n"),
            )],
        );
        let l = Loadout::new(vec![m], None, None).unwrap();
        let _open = book::borrow(l.book().unwrap());
        let mut sim = l.world(SimConfig {
            ai_civs: 5,
            seed: 77,
            ..Default::default()
        });
        for _ in 0..45 * 60 * TICKS_PER_SECOND {
            sim.step();
        }
    }
}

#[test]
fn stories_never_mean_never() {
    let never: String = (Dilemma::ALL.iter())
        .map(|d| format!("[change.{}]\nnever = true\n", d.id()))
        .collect();
    let l = Loadout::new(vec![a_mod("quiet", &[("stories.toml", &never)])], None, None).unwrap();
    let _open = book::borrow(l.book().unwrap());
    let mut sim = l.world(SimConfig {
        ai_civs: 4,
        seed: 3,
        ..Default::default()
    });
    let me = found(&mut sim).unwrap();
    sim.set_controller(me, Controller::Ai);
    for _ in 0..60 * 60 * TICKS_PER_SECOND {
        sim.step();
        for c in 0..=me.0 {
            assert_eq!(sim.own(CivId(c)).dilemma.map(|d| d.dilemma), None);
        }
    }
}

#[test]
fn a_unit_may_come_from_a_story_alone() {
    let unit = |like: &str| {
        format!("[unit.guard]\nname = \"Guards\"\nabout = \"x\"\nlooks_like = \"{like}\"\ncost = {{ food = 5 }}\n")
    };
    let story = "[story.gift]\nname = \"Gift\"\ntext = \"t\"\n[[story.gift.answer]]\ntext = \"a\"\nthen = { troops = { guard = 1 } }\n\
                 result = \"r\"\n[[story.gift.answer]]\ntext = \"b\"\nresult = \"r\"\n";
    let m = a_mod("gift", &[("units.toml", &unit("crossbowman")), ("stories.toml", story)]);
    let l = Loadout::new(vec![m], None, None).unwrap();
    let _open = book::borrow(l.book().unwrap());
    // It looks like one, and it shoots like one.
    assert!(UnitKind::SPARE[0].def().pierce && UnitKind::Crossbowman.def().pierce && !UnitKind::Archer.def().pierce);
    // But somebody has to send it.
    let info = b"format = 1\nid = \"x\"\nname = \"x\"\nversion = \"1\"".to_vec();
    let files = Files::from([
        ("mod.toml".into(), info),
        ("units.toml".into(), unit("archer").into_bytes()),
    ]);
    assert!(Mod::from_files(files).unwrap_err()[0].what.contains("Nobody ever gets"));
}

// -- secrets --

#[test]
fn whoever_joins_learns_no_secrets() {
    let map = String::from_utf8(samples::text(Kind::Map, "four_rivers").unwrap().to_vec()).unwrap();
    let quest = format!("{HEAD}map = \"land\"\n[[happening]]\nwhen = {{ after_minutes = 9 }}\ntext = \"SECRET\"\n");
    let m = a_mod(
        "tale",
        &[
            ("maps/land.toml", &map),
            ("scenarios/quest.toml", &quest),
            ("names.toml", "[culture.rivermark]\ntowns = [\"Quill\"]\n"),
        ],
    );
    let lib = library("secrets");
    lib.save_mod(&m).unwrap();
    for (scenario, map) in [(Some("tale/quest"), None), (None, Some("tale/land"))] {
        let l = lib.loadout(&[], scenario, map).unwrap();
        let packs: Vec<Vec<u8>> = l.packs().into_iter().map(|p| p.1).collect();
        for (r, bytes) in l.packs() {
            assert_eq!((r.hash, r.size as usize), (hm_mods::Hash::of(&bytes), bytes.len()));
            let text = String::from_utf8_lossy(&bytes);
            assert!(!text.contains("SECRET") && !text.contains("ground"), "{}", r.name);
        }
        let theirs = Loadout::from_packs(&packs).unwrap();
        assert!(!theirs.is_plain() && theirs.mods()[0].maps.is_empty());
        // Without a scenario both have the same book, so that a game of one's own needs only one.
        assert_eq!(theirs.fingerprint() == l.fingerprint(), scenario.is_none());
    }
    let s = scenario("[world]\nseed = 987654\nsize = 384\nlie = \"islands\"\nrivals = 4\n").redacted();
    assert!(
        !["987654", "384", "islands"].iter().any(|t| s.text().contains(t)),
        "{}",
        s.text()
    );
    assert!(s.text().contains("rivals = 4"));
}

#[test]
fn land_without_a_seed_is_another_one_every_time() {
    for (text, seed) in [("", 4242), ("[world]\nrivals = 1\n", 4242), ("[world]\nseed = 7\n", 7)] {
        let l = play(text);
        let _open = book::borrow(l.book().unwrap());
        let usual = SimConfig {
            seed: 4242,
            ..Default::default()
        };
        assert_eq!(l.config(usual).seed, seed);
    }
}

// -- scenarios in the world --

/// The size of a scenario's world, how many rivals want to live there, and whether the founder always finds room.
#[test]
fn there_is_always_room_for_the_founder() {
    for (size, rivals) in [(128, 15), (160, 12)] {
        for lie in MapKind::ALL {
            for seed in 100..103 {
                let l = play(&format!(
                    "[world]\nsize = {size}\nseed = {seed}\nrivals = {rivals}\nlie = \"{}\"\n",
                    lie.id()
                ));
                let _open = book::borrow(l.book().unwrap());
                let mut sim = l.world(l.config(SimConfig::default()));
                assert!(sim.waiting() && found(&mut sim).is_some(), "{size} {} {seed}", lie.id());
            }
        }
    }
}

#[test]
fn the_first_place_is_the_founders() {
    let lib = Library::new("/nowhere/at/all");
    for map in ["four_rivers", "lantern_isles"] {
        for (ai_civs, seed) in [(0, 1), (1, 2), (3, 3), (12, 4)] {
            let l = lib.loadout(&[], None, Some(map)).unwrap();
            let mut sim = l.world(SimConfig {
                ai_civs,
                seed,
                ..Default::default()
            });
            // However long they take, and even if the game is saved in between.
            for _ in 0..3 * 60 * TICKS_PER_SECOND {
                sim.step();
            }
            let mut sim = Sim::load(&sim.save()).unwrap();
            let first = l.map().unwrap().starts[0];
            assert_eq!(
                found(&mut sim).and_then(|me| sim.capital(me)),
                Some(first),
                "{map} {ai_civs}"
            );
            // The second one takes what is left.
            let next = found(&mut sim).and_then(|me| sim.capital(me));
            assert_ne!(next, Some(first));
        }
    }
    // Unless the scenario gives it to somebody else.
    let mut s = scenario("map = \"four_rivers\"\n[[realm]]\nname = \"A\"\nculture = \"frostvale\"\nstart = 1\n");
    let l = lib.gather(Vec::new(), Some(s.clone()), None).unwrap();
    let place = |l: &Loadout| {
        let _open = book::borrow(l.book().unwrap());
        let mut sim = l.world(l.config(SimConfig::default()));
        let me = found(&mut sim).unwrap();
        (sim.capital(CivId(0)).unwrap(), sim.capital(me).unwrap())
    };
    let starts = l.map().unwrap().starts.clone();
    assert_eq!(place(&l), (starts[0], starts[1]));
    let founder = toml::Table::from_iter([("start".to_string(), toml::Value::Integer(3))]);
    s.table.insert("founder".into(), toml::Value::Table(founder));
    let l = lib.gather(Vec::new(), Some(s), None).unwrap();
    assert_eq!(place(&l), (starts[0], starts[2]));
}

#[test]
fn floods_of_soldiers_and_raiders_are_held_back() {
    let soldiers: Vec<&str> = UnitKind::ALL
        .iter()
        .filter(|k| k.usual().trainable && !matches!(k.usual().class, UnitClass::Civilian | UnitClass::Ship))
        .map(|k| k.id())
        .collect();
    let troops = format!("troops = {{ {} = 10 }}, people_come = 50", soldiers.join(" = 10, "));
    for then in [troops.as_str(), "raiders = 30"] {
        let h = format!("[[happening]]\nwhen = {{ after_minutes = 0 }}\nagain_minutes = 1\nthen = {{ {then} }}\n");
        let l = play(&format!(
            "[world]\nsize = 128\nseed = 9\nraiders = \"none\"\n{}",
            h.repeat(64)
        ));
        let _open = book::borrow(l.book().unwrap());
        let mut sim = l.world(l.config(SimConfig::default()));
        let me = found(&mut sim).unwrap();
        let mut most = 0;
        for _ in 0..8 * 60 {
            run(&mut sim, me, 1);
            let units = sim.units_for(me);
            let mine = units.iter().filter(|u| u.owner == Some(me)).count();
            assert!(mine <= 200, "{mine} squads");
            most = most.max(units.iter().filter(|u| u.owner.is_none()).count());
        }
        assert!(sim.own(me).population <= 5000);
        assert!(most <= 60, "{most} warbands");
    }
}

/// In a world without raiders those that a story sends come, fight and go away again.
#[test]
fn raiders_from_a_story_know_what_to_do() {
    let l = play(
        "[world]\nrivals = 0\nraiders = \"none\"\nseed = 5\n[[happening]]\nwhen = { after_minutes = 1 }\ntext = \"x\"\nthen = { raiders = 3 }\n",
    );
    let _open = book::borrow(l.book().unwrap());
    let mut sim = l.world(l.config(SimConfig::default()));
    let me = found(&mut sim).unwrap();
    let home = sim.capital(me).unwrap().center();
    let strangers = |sim: &Sim| -> Vec<f32> {
        let all = sim.units_for(me);
        all.iter()
            .filter(|u| u.owner.is_none())
            .map(|u| u.pos.dist(home))
            .collect()
    };
    let (mut near, mut came) = (f32::MAX, false);
    for _ in 0..15 * 60 {
        came |= run(&mut sim, me, 1)
            .iter()
            .any(|t| t.contains("Raiders have been sighted"));
        near = strangers(&sim).into_iter().fold(near, f32::min);
    }
    assert!(came && near < 8.0, "they came as near as {near}");
    assert!(strangers(&sim).is_empty());
}

#[test]
fn a_story_ends_when_the_realm_falls() {
    let l = play("[world]\nrivals = 1\n");
    let _open = book::borrow(l.book().unwrap());
    let mut sim = l.world(l.config(SimConfig::default()));
    let me = found(&mut sim).unwrap();
    run(&mut sim, me, 5);
    assert!(!sim.own(me).trial.unwrap().over);
    sim.fall(me);
    run(&mut sim, me, 3);
    assert!(sim.own(me).trial.unwrap().over);
}

#[test]
fn what_the_founder_knows_is_theirs_alone() {
    let l = play(
        "[world]\nrivals = 2\n[founder]\nknows = [\"sailing\", \"trade\"]\n[[realm]]\nname = \"A\"\nculture = \"frostvale\"\nknows = [\"archery\"]\n",
    );
    let _open = book::borrow(l.book().unwrap());
    let mut sim = l.world(l.config(SimConfig::default()));
    let me = found(&mut sim).unwrap();
    let knows = |sim: &Sim, c: u16, t| sim.own(CivId(c)).known.contains(&t);
    assert!(knows(&sim, me.0, Tech::Sailing) && knows(&sim, me.0, Tech::Trade) && !knows(&sim, me.0, Tech::Archery));
    assert!(knows(&sim, 0, Tech::Archery) && !knows(&sim, 0, Tech::Trade) && !knows(&sim, 1, Tech::Sailing));
    // Neither does it come to those who are late.
    run(&mut sim, me, 180);
    let late = found(&mut sim).unwrap();
    assert!(!knows(&sim, late.0, Tech::Trade));
}

#[test]
fn a_condition_can_be_about_a_place() {
    let l = play(
        "[world]\nrivals = 3\n[contest]\ncounts = \"rank\"\nkind = \"at_the_bell\"\nminutes = 30\nmarks = [4, 2, 1]\n\
         [[happening]]\nwhen = { tally_at_least = 1 }\ntext = \"FIRST\"\n[[happening]]\nwhen = { tally_at_least = 4 }\ntext = \"ANY\"\n",
    );
    let _open = book::borrow(l.book().unwrap());
    let mut sim = l.world(l.config(SimConfig::default()));
    let me = found(&mut sim).unwrap();
    let mut heard = Vec::new();
    for _ in 0..60 {
        heard.extend(run(&mut sim, me, 1));
        let place = sim.own(me).trial.unwrap().value;
        assert!((1..=4).contains(&place));
        if place > 1 && !heard.iter().any(|t| t == "FIRST") {
            continue;
        }
        break;
    }
    run(&mut sim, me, 2).into_iter().for_each(|t| heard.push(t));
    assert!(heard.iter().any(|t| t == "ANY"), "{heard:?}");
}

/// Minutes count from when a realm was founded, unless it takes part in a scenario.
#[test]
fn a_late_founder_is_young() {
    let story = "[story.old]\nname = \"Old\"\ntext = \"t\"\nwhen = { after_minutes = 10 }\n[[story.old.answer]]\ntext = \"a\"\nresult = \"r\"\n\
                 [[story.old.answer]]\ntext = \"b\"\nresult = \"r\"\n";
    let never: String = (Dilemma::ALL.iter())
        .map(|d| format!("[change.{}]\nnever = true\n", d.id()))
        .collect();
    let m = a_mod("old", &[("stories.toml", &format!("{story}{never}"))]);
    let l = Loadout::new(vec![m], None, None).unwrap();
    let _open = book::borrow(l.book().unwrap());
    let mut sim = l.world(SimConfig {
        ai_civs: 0,
        ..Default::default()
    });
    run(&mut sim, CivId(0), 11 * 60);
    let me = found(&mut sim).unwrap();
    for second in 0..25 * 60 {
        run(&mut sim, me, 1);
        if sim.own(me).dilemma.is_some() {
            assert!(second >= 10 * 60, "told after {second} seconds");
            return;
        }
    }
    panic!("never told");
}

#[test]
fn works_stand_or_are_paid_for() {
    let l = play(
        "[world]\nrivals = 0\nseed = 4\n[founder]\nworks = { fishery = 2, quarry = 1, house = 6, farm = 6, market = 6 }\n",
    );
    let _open = book::borrow(l.book().unwrap());
    let mut sim = l.world(l.config(SimConfig::default()));
    let me = found(&mut sim).unwrap();
    let said = run(&mut sim, me, 1);
    let all = sim.buildings_for(me);
    for (kind, n) in [
        (BuildingKind::Fishery, 2),
        (BuildingKind::Quarry, 1),
        (BuildingKind::Market, 6),
    ] {
        let stand = all.iter().filter(|b| b.owner == me && b.kind == kind).count();
        let missing = said
            .iter()
            .filter(|t| t.starts_with("There is no good place") && t.contains(kind.name()))
            .count();
        assert_eq!(stand + missing, n, "{} {said:?}", kind.name());
    }
    // The example says that a fishery stands there.
    let l = Library::new("/nowhere/at/all")
        .loadout(&[], Some("lamplighters"), None)
        .unwrap();
    let _open = book::borrow(l.book().unwrap());
    let mut sim = l.world(l.config(SimConfig::default()));
    let me = found(&mut sim).unwrap();
    let is = |b: &hm_protocol::BuildingView| b.owner == me && b.kind == BuildingKind::Fishery;
    assert!(sim.buildings_for(me).iter().any(is));
}

// -- files --

#[test]
fn whatever_is_saved_opens_again() {
    let lib = library("saved");
    for (w, h) in [(64, 64), (224, 192), (512, 512)] {
        for m in [Editor::blank(w, h), Editor::random(3, w, h, MapKind::Islands)] {
            lib.save_map("wide", &m).unwrap();
            assert_eq!(lib.map("wide").unwrap(), m, "{w} by {h}");
        }
    }
    for n in [
        "[ABC] Bob",
        "a\u{200d}b",
        "\u{feff}x",
        "\u{202e}two\nlines",
        "quote\"'''\\",
        "  [x]\t ",
        "'''",
        "\"\"\"",
    ] {
        let n = read::clean(n, 40);
        assert_eq!(read::text_trouble(&n, 40), None, "{n:?}");
        let mut m = Editor::blank(64, 64);
        (m.name, m.author, m.about) = ("Map".into(), n.clone(), n.clone());
        lib.save_map("texts", &m).unwrap();
        assert_eq!(lib.map("texts").unwrap(), m, "{n:?}");
    }
    assert_eq!(read::clean(" [ABC] Bob ", 40), "(ABC) Bob");
    // One that would not open again leaves the old one alone.
    let old = lib.map("texts").unwrap();
    let mut bad = old.clone();
    bad.name = "[no]".into();
    assert!(lib.save_map("texts", &bad).is_err());
    assert_eq!(lib.map("texts").unwrap(), old);
    let folder = std::fs::read_dir(lib.root().join("maps")).unwrap();
    assert_eq!(folder.count(), 2, "a draft was left behind");
}

/// Dots and brackets are fine in texts and comments, and still count everywhere else.
#[test]
fn nothing_hides_in_a_text() {
    let dots = ".".repeat(400);
    let keys = "a.".repeat(400);
    for fine in [
        format!("a = '''\n{dots}\n''' # {dots}"),
        format!("a = \"{dots}\\\"{dots}\"\nb = '{dots}'"),
        format!("a = \"\"\"{dots}\"\"\"\"\"\nb = '''{dots}'''''"),
        format!("a = [\n{}]", "[1.5, 2.5],\n".repeat(150)),
    ] {
        read::parse("f", fine.as_bytes()).unwrap_or_else(|p| panic!("{p} in {fine:.60}"));
    }
    for bad in [
        format!("a = ''''''\n{keys}b = 1"),
        format!("a = \"\"\"x\"\"\"\"\"\n{keys}b = 1"),
        format!("a = \"\\\\\"\n{keys}b = 1"),
        format!("a = 'x\\'\n{keys}b = 1"),
        format!("a = 'open\n{keys}b = 1"),
        format!("# ''' \"\"\"\n{keys}b = 1"),
        format!("a = {}", "[".repeat(100_000)),
    ] {
        let p = read::parse("f", bad.as_bytes()).unwrap_err();
        assert!(p.what.contains("There are too many"), "{p} for {bad:.60}");
    }
}

#[test]
fn a_mod_is_replaced_as_a_whole_or_not_at_all() {
    let lib = library("replaced");
    let mods = lib.root().join("mods");
    let (one, two) = (
        a_mod("m", &[("names.toml", "[culture.rivermark]\ntowns = [\"One\"]\n")]),
        a_mod("m", &[("units.toml", "[change.archer]\nspeed = 2\n")]),
    );
    lib.save_mod(&one).unwrap();
    lib.save_mod(&two).unwrap();
    assert_eq!(lib.a_mod("m").unwrap().hash, two.hash);
    assert_eq!(std::fs::read_dir(&mods).unwrap().count(), 1);
    // Cut off after the old one was moved aside, with half of the new one there.
    std::fs::rename(mods.join("m"), mods.join(".old_m")).unwrap();
    std::fs::create_dir_all(mods.join(".new_m/maps")).unwrap();
    assert!(lib.ids(Kind::Mod).contains(&"m".to_string()));
    assert_eq!(lib.a_mod("m").unwrap().hash, two.hash);
    lib.save_mod(&one).unwrap();
    assert_eq!(lib.a_mod("m").unwrap().hash, one.hash);
    assert_eq!(std::fs::read_dir(&mods).unwrap().count(), 1);
    // The new one cannot be written, because something is in its way. The old one is still there.
    std::fs::rename(&mods, lib.root().join("elsewhere")).unwrap();
    std::fs::write(&mods, "a file, where a folder should be").unwrap();
    assert!(lib.save_mod(&two).is_err());
    std::fs::remove_file(&mods).unwrap();
    std::fs::rename(lib.root().join("elsewhere"), &mods).unwrap();
    assert_eq!(lib.a_mod("m").unwrap().hash, one.hash);
    lib.delete(Kind::Mod, "m").unwrap();
    assert!(!lib.has(Kind::Mod, "m"));
}

#[test]
fn names_that_windows_keeps_for_itself() {
    let lib = library("devices");
    for id in ["con", "prn", "aux", "nul", "com1", "lpt9"] {
        assert!(!read::is_id(id), "{id}");
        assert_eq!(lib.free_id(Kind::Map, id), format!("{id}_map"));
    }
    for id in ["cone", "com", "com10", "nullify"] {
        assert!(read::is_id(id), "{id}");
    }
}

#[cfg(unix)]
#[test]
fn linked_folders_are_not_followed() {
    use std::os::unix::fs::symlink;
    let lib = library("links");
    let root = lib.root().to_path_buf();
    lib.save_mod(&a_mod("sly", &[])).unwrap();
    std::fs::create_dir_all(root.join("private")).unwrap();
    std::fs::write(root.join("private/mine.toml"), format!("{HEAD}tagline = \"PRIVATE\"\n")).unwrap();
    symlink(root.join("private"), root.join("mods/sly/scenarios")).unwrap();
    let bytes = lib.export(Kind::Mod, "sly").unwrap();
    assert_eq!(Pack::read(&bytes).unwrap().files.len(), 1);
    symlink(root.join("mods/sly"), root.join("mods/other")).unwrap();
    assert!(!lib.ids(Kind::Mod).contains(&"other".to_string()));
    assert!(lib.a_mod("other").is_err());
    // Taking the link away leaves what is behind it.
    lib.delete(Kind::Mod, "other").unwrap();
    assert!(lib.a_mod("sly").is_ok() && root.join("private/mine.toml").exists());
}

#[test]
fn broken_scenarios_are_said_to_be_broken() {
    let (lib, other) = (library("broken"), library("broken_there"));
    for (n, text) in [
        "contest = \"people\"\n",
        "endings = 4\n",
        "[world]\nrivals = 99\n",
        "happening = 3\n",
    ]
    .iter()
    .enumerate()
    {
        let (id, s) = (format!("s{n}"), scenario(text));
        // An unfinished one can be kept, but neither played nor given away.
        lib.save_scenario(&id, &s).unwrap();
        let e = lib.entry(Kind::Scenario, &id);
        assert!(e.name == "T" && !e.problems.is_empty(), "{text}");
        assert!(lib.export(Kind::Scenario, &id).is_err(), "{text}");
        let files = Files::from([("scenario.toml".to_string(), s.text().into_bytes())]);
        let pack = Pack::new(Kind::Scenario, files).unwrap().write();
        assert!(other.import(&pack, false).is_err(), "{text}");
    }
    assert_eq!(other.list(Kind::Scenario).len(), 1, "only the example");
    // Only its mod is missing. That can still come.
    let s = scenario(
        "mods = [\"tea\"]\n[[happening]]\nwhen = { owns = { \"tea.house\" = 1 } }\nthen = { troops = { \"tea.guard\" = 1 } }\n",
    );
    let files = Files::from([("scenario.toml".to_string(), s.text().into_bytes())]);
    let pack = Pack::new(Kind::Scenario, files).unwrap().write();
    let (_, id) = other.import(&pack, false).unwrap();
    let e = other.entry(Kind::Scenario, &id);
    assert!(
        hm_words::english(&e.problems[0]).contains("There is no mod \"tea\""),
        "{e:?}"
    );
}

#[test]
fn a_scenario_on_the_map_of_a_mod() {
    let map = String::from_utf8(samples::text(Kind::Map, "lantern_isles").unwrap().to_vec()).unwrap();
    let m = a_mod("sea", &[("maps/isles.toml", &map)]);
    let (lib, other) = (library("mods_map"), library("mods_map_there"));
    lib.save_mod(&m).unwrap();
    other.save_mod(&m).unwrap();
    // The mod need not be named twice.
    lib.save_scenario("trip", &scenario("map = \"sea/isles\"\n")).unwrap();
    assert_eq!(lib.entry(Kind::Scenario, "trip").problems, Vec::<String>::new());
    let l = lib.loadout(&[], Some("trip"), None).unwrap();
    assert_eq!((l.mods().len(), l.map().unwrap().name.as_str()), (1, "Lantern Isles"));
    let pack = lib.export(Kind::Scenario, "trip").unwrap();
    assert_eq!(Pack::read(&pack).unwrap().files.len(), 1);
    let (_, id) = other.import(&pack, false).unwrap();
    assert_eq!(other.loadout(&[], Some(&id), None).unwrap().map(), l.map());
    // One that is not there.
    lib.save_scenario("lost", &scenario("map = \"sea/nowhere\"\n")).unwrap();
    let e = lib.entry(Kind::Scenario, "lost");
    assert_eq!(
        [hm_words::english(&e.problems[0])],
        ["There is no map \"sea/nowhere\" here."]
    );
    assert!(scenario("map = \"sea/../x\"\n").card().is_err());
}

#[test]
fn a_map_knows_who_needs_it() {
    let lib = library("needed");
    lib.save_map("bay", &lib.map("four_rivers").unwrap()).unwrap();
    lib.save_scenario("regatta", &scenario("map = \"bay\"\n")).unwrap();
    assert_eq!(lib.played_on("bay"), ["T"]);
    assert!(lib.played_on("four_rivers").is_empty());
    assert!(lib.entry(Kind::Scenario, "regatta").problems.is_empty());
    lib.delete(Kind::Map, "bay").unwrap();
    let e = lib.entry(Kind::Scenario, "regatta");
    assert_eq!([hm_words::english(&e.problems[0])], ["There is no map \"bay\" here."]);
}

/// The tiles around a starting place on a tiny map with one of them, where three others want to live as well.
#[test]
fn a_map_with_a_single_place() {
    let mut m = MapFile::read("m", samples::text(Kind::Map, "four_rivers").unwrap()).unwrap();
    m.starts.truncate(1);
    let first: TilePos = m.starts[0];
    let l = Loadout::new(Vec::new(), None, Some(m)).unwrap();
    let mut sim = l.world(SimConfig {
        ai_civs: 6,
        ..Default::default()
    });
    assert_eq!(found(&mut sim).and_then(|me| sim.capital(me)), Some(first));
}
