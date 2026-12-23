//! Nonsense, and good files that have been tampered with. Nothing may crash, hang, or take much memory; it is either fine or refused
//! with a sentence. These tests only read, apart from one that puts two small files of its own into Cargo's folder for tests.

use hm_mods::{Kind, Library, Loadout, MapFile, Mod, Pack, art, limits, pack::Files, read, samples, scenario::Source};
use std::time::{Duration, Instant};

struct Dice(u64);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// Changes a few bytes, cuts something out, doubles something, or puts in something nasty.
fn spoil(d: &mut Dice, good: &[u8]) -> Vec<u8> {
    let nasty: [&[u8]; 16] = [
        b"nan",
        b"inf",
        b"-1",
        b"1e999",
        b"99999999999999999999",
        b"[",
        b"[[",
        b"{",
        b"\"\"\"",
        b"'''",
        b"=",
        b"..",
        b"\xff\xfe",
        b"true",
        b"[building]\n",
        b"\0",
    ];
    let mut v = good.to_vec();
    for _ in 0..=d.roll(4) {
        if v.is_empty() {
            break;
        }
        let at = d.roll(v.len());
        match d.roll(6) {
            0 => v[at] = d.roll(256) as u8,
            1 => v.truncate(at),
            2 => {
                let end = (at + d.roll(80)).min(v.len());
                v.drain(at..end);
            }
            3 => {
                let end = (at + d.roll(300)).min(v.len());
                let piece = v[at..end].to_vec();
                v.splice(at..at, piece);
            }
            4 => {
                v.splice(at..at, nasty[d.roll(nasty.len())].iter().copied());
            }
            _ => {
                // Another value altogether.
                if let Some(eq) = v[at..].iter().position(|b| *b == b'=') {
                    let from = at + eq + 1;
                    let end = v[from..].iter().position(|b| *b == b'\n').map_or(v.len(), |n| from + n);
                    let piece = nasty[d.roll(nasty.len())];
                    v.splice(from..end, piece.iter().copied());
                }
            }
        }
    }
    v
}

fn in_words(p: &[read::Problem]) {
    assert!(!p.is_empty() && p.len() <= limits::PROBLEMS + 1);
    for p in p {
        assert!(p.what.ends_with('.') && p.what.len() < 3000, "{p:?}");
    }
}

#[test]
fn spoilt_mods() {
    let good = samples::files("ferry_tales").unwrap();
    let names: Vec<&String> = good.keys().collect();
    let (mut d, mut fine) = (Dice(0x5EED), 0);
    for _ in 0..3000 {
        let name = names[d.roll(names.len())];
        let mut files = good.clone();
        files.insert(name.clone(), spoil(&mut d, &good[name]));
        match Mod::from_files(files) {
            Ok(m) => {
                fine += 1;
                // Whatever is accepted by itself has to be playable as well.
                Loadout::new(vec![m], None, None).unwrap();
            }
            Err(p) => in_words(&p),
        }
    }
    assert!(fine > 20, "{fine}");
}

#[test]
fn spoilt_maps_and_scenarios() {
    let mut d = Dice(77);
    let map = samples::text(Kind::Map, "four_rivers").unwrap();
    for _ in 0..400 {
        if let Err(p) = MapFile::read("map.toml", &spoil(&mut d, map)) {
            in_words(&p);
        }
    }
    let good = samples::text(Kind::Scenario, "lamplighters").unwrap();
    for _ in 0..3000 {
        match Source::read("scenario.toml", &spoil(&mut d, good)) {
            Ok(s) => {
                let _ = s.redacted().text();
                if let Err(p) = Loadout::new(Vec::new(), Some(s), None) {
                    in_words(&p);
                }
            }
            Err(p) => in_words(&[p]),
        }
    }
}

#[test]
fn spoilt_packs() {
    let mut d = Dice(4242);
    let pack = Library::new("/nowhere").export(Kind::Mod, "ferry_tales").unwrap();
    assert_eq!(Pack::read(&pack).unwrap().write(), pack);
    for n in 0..pack.len().min(400) {
        assert!(Pack::read(&pack[..n]).is_err());
    }
    for _ in 0..2000 {
        let bad = spoil(&mut d, &pack);
        if bad != pack {
            assert!(Pack::read(&bad).is_err());
        }
        // With a proper sum at the end, so that the reader itself is put to the test.
        let mut bad = spoil(&mut d, &pack[..pack.len() - 32]);
        bad.extend(hm_mods::Hash::of(&bad).0);
        if let Ok(p) = Pack::read(&bad) {
            assert!(p.files.keys().all(|n| hm_mods::pack::belongs(p.kind, n)));
        }
    }
}

#[test]
fn only_known_names_are_taken() {
    let bad = [
        "../mod.toml",
        "/mod.toml",
        "art/../../x.png",
        "maps/..toml",
        "maps/.toml",
        "C:\\x.toml",
        "maps\\x.toml",
        "maps/a/b.toml",
        "art/x.png\0",
        "mod.toml ",
        "MOD.TOML",
        "maps/CON.toml",
        "maps/é.toml",
        "scenarios/a.toml.exe",
        "",
        "/",
        "maps/",
        "x.gd",
        "art/run.png.gd",
    ];
    for name in bad {
        let files = Files::from([(name.to_string(), vec![1])]);
        for kind in Kind::ALL {
            assert!(Pack::new(kind, files.clone()).is_err(), "{name:?}");
            // The same for a file that says so itself.
            let p = Pack {
                kind,
                files: files.clone(),
            };
            assert!(Pack::read(&p.write()).is_err(), "{name:?}");
        }
    }
    for id in [
        "",
        ".",
        "..",
        "../x",
        "a/b",
        "a\\b",
        "~",
        "$HOME",
        "x.toml",
        "C:",
        "a b",
        "Ä",
        "_x",
        "9x",
        &"x".repeat(33),
    ] {
        assert!(!read::is_id(id), "{id:?}");
    }
}

/// A link inside the folder of a mod is left out, wherever it leads.
#[cfg(unix)]
#[test]
fn links_are_not_followed() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("links");
    let dir = root.join("mods/sly");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("mod.toml"),
        "format = 1\nid = \"sly\"\nname = \"Sly\"\nversion = \"1\"",
    )
    .unwrap();
    std::fs::write(
        root.join("elsewhere.txt"),
        "[culture.rivermark]\ntowns = [\"Elsewhere\"]",
    )
    .unwrap();
    let link = dir.join("names.toml");
    if std::fs::symlink_metadata(&link).is_err() {
        std::os::unix::fs::symlink(root.join("elsewhere.txt"), &link).unwrap();
    }
    let m = Library::new(&root).a_mod("sly").unwrap();
    assert_eq!(m.pack.files.len(), 1);
}

#[test]
fn deep_and_huge_things_are_refused_at_once() {
    let long = |a: &str, n: usize| a.repeat(n);
    let cases = [
        format!("a = {}{}", long("[", 200_000), long("]", 200_000)),
        long("[", 900_000),
        format!("a = {}", long("{a=", 200_000)),
        format!("{}a = 1", long("a.", 300_000)),
        format!("[{}a]", long("a.", 300_000)),
        long("[[building.x]]\n", 60_000),
        format!("a = \"{}\"", long("x", 1_000_000)),
        long("a", 2_000_000),
        (0..60_000).map(|i| format!("a{i} = 1\n")).collect(),
        (0..40)
            .map(|i| format!("{} = 1\n", vec![format!("k{i}"); 150].join(".")))
            .collect(),
    ];
    for c in cases {
        let t = Instant::now();
        let mut files = samples::files("ferry_tales").unwrap();
        files.insert("buildings.toml".into(), c.clone().into_bytes());
        in_words(&Mod::from_files(files).unwrap_err());
        in_words(&MapFile::read("m", c.as_bytes()).unwrap_err());
        assert!(t.elapsed() < Duration::from_secs(5), "{:.40} took {:?}", c, t.elapsed());
    }
    let many: Files = (0..5000).map(|i| (format!("maps/m{i}.toml"), Vec::new())).collect();
    assert!(Pack::new(Kind::Mod, many).is_err());
}

#[test]
fn pictures() {
    let good = samples::files("ferry_tales").unwrap()["art/ferry_bakery.png"].clone();
    let p = art::read(&good).unwrap();
    assert_eq!((p.w, p.h, p.px.len()), (32, 56, 32 * 56 * 4));
    let mut d = Dice(31337);
    for _ in 0..4000 {
        let _ = art::read(&spoil(&mut d, &good));
    }
    // One whose header claims more than there may be, and one that really is too large.
    let mut claims = good.clone();
    claims[16..24].copy_from_slice(&[0x7F, 0xFF, 0xFF, 0xFF, 0x7F, 0xFF, 0xFF, 0xFF]);
    assert!(art::read(&claims).is_err());
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, 1000, 1000);
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(&vec![0; 4_000_000]).unwrap();
    assert!(art::read(&out).is_err());
}

/// Every number may be anything within its range, and the world still runs.
#[test]
fn wild_numbers_do_not_break_the_world() {
    let mut d = Dice(2026);
    for round in 0..6 {
        let mut n = |lo: f32, hi: f32| match d.roll(4) {
            0 => lo,
            1 => hi,
            _ => lo + (hi - lo) * d.roll(1000) as f32 / 1000.0,
        };
        let b = format!(
            "[building.odd]\nname = \"Odd\"\nabout = \"Odd\"\ncategory = \"industry\"\nsize = 2\ncost = {{ wood = {} }}\nbuild_seconds = {}\n\
             strength = {}\nupkeep = {}\nknowledge = {}\nculture = {}\nstorage = {}\nworkers = 1\nlooks_like = \"tavern\"\n\
             recipe = {{ uses = {{ wood = {} }}, makes = {{ gold = 500, food = 500 }}, seconds = {} }}\ncitizens_for_each = 5\n\
             [change.house]\nstrength = {}\n[change.lumber_camp]\nrecipe = {{ makes = {{ wood = {} }}, seconds = {} }}\n\
             [change.barracks]\ntrains_also = [\"odd\"]",
            n(0.0, 2000.0),
            n(1.0, 20000.0),
            n(10.0, 20000.0),
            n(0.0, 100.0),
            n(0.0, 200.0),
            n(0.0, 200.0),
            n(0.0, 5000.0),
            n(0.0, 500.0),
            n(1.0, 600.0),
            n(10.0, 20000.0),
            n(0.1, 500.0),
            n(1.0, 600.0)
        );
        let u = format!(
            "[unit.odd]\nname = \"Odd\"\nabout = \"Odd\"\nlooks_like = \"militia\"\ncost = {{ food = 1 }}\nhealth = {}\nattack = {}\n\
             armour = {}\nrange = {}\nattack_seconds = {}\nspeed = {}\nvision = {}\nupkeep = {}\ntrain_seconds = 1\n[change.militia]\nspeed = {}",
            n(10.0, 3000.0),
            n(0.0, 300.0),
            n(0.0, 50.0),
            n(1.0, 12.0),
            n(0.3, 20.0),
            n(0.4, 5.0),
            n(2.0, 16.0),
            n(0.0, 50.0),
            n(0.4, 5.0)
        );
        let files = Files::from([
            (
                "mod.toml".into(),
                b"format = 1\nid = \"odd\"\nname = \"Odd\"\nversion = \"1\"".to_vec(),
            ),
            ("buildings.toml".into(), b.into_bytes()),
            ("units.toml".into(), u.into_bytes()),
        ]);
        let l = Loadout::new(vec![Mod::from_files(files).unwrap()], None, None).unwrap();
        let _open = hm_content::book::borrow(l.book().unwrap());
        let mut sim = l.world(hm_sim::SimConfig {
            seed: round,
            width: 128,
            height: 128,
            ai_civs: 4,
            protection_ticks: 0,
            ..Default::default()
        });
        for _ in 0..15 * 600 {
            sim.step();
        }
        let v = sim.own(hm_protocol::CivId(0));
        assert!(
            v.happiness.is_finite() && v.stock.iter().all(|s| s.is_finite()),
            "{v:?}"
        );
        hm_sim::Sim::load(&sim.save()).unwrap();
    }
}
