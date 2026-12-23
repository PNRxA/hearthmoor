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
        assert!(
            hm_words::english(&p.what).ends_with('.') && p.what.len() < 3000,
            "{p:?}"
        );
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

/// Writes mods and scenarios that are in order as far as the rules go, and otherwise as bad as they can be.
struct Scribbler(Dice);

impl Scribbler {
    fn n(&mut self, least: usize, most: usize) -> usize {
        match self.0.roll(4) {
            0 => least,
            1 => most,
            _ => least + self.0.roll(most - least + 1),
        }
    }
    fn odds(&mut self, percent: usize) -> bool {
        self.0.roll(100) < percent
    }
    fn one<'a>(&mut self, all: &[&'a str]) -> &'a str {
        all[self.0.roll(all.len())]
    }
    /// `{ wood = 3, stone = 5 }`, or nothing at all.
    fn table(&mut self, all: &[&str], kinds: usize, least: usize, most: usize) -> String {
        let mut some: Vec<&str> = (0..self.0.roll(kinds + 1)).map(|_| self.one(all)).collect();
        some.sort_unstable();
        some.dedup();
        let some: Vec<String> = some
            .iter()
            .map(|k| format!("\"{k}\" = {}", self.n(least, most)))
            .collect();
        format!("{{ {} }}", some.join(", "))
    }
    /// Some of these lines.
    fn some(&mut self, percent: usize, lines: Vec<String>, between: &str) -> String {
        let some: Vec<String> = lines.into_iter().filter(|_| self.odds(percent)).collect();
        some.join(between)
    }

    fn when(&mut self, w: &Words) -> String {
        let lines = vec![
            format!("people_at_most = {}", self.n(5, 5000)),
            format!("people_at_least = {}", self.n(0, 30)),
            format!("has = {}", self.table(&w.goods, 2, 0, 100)),
            format!("lacks = {}", self.table(&w.goods, 2, 10, 100_000)),
            format!("tally_at_least = {}", self.n(1, 40)),
            format!("happiness_at_most = {}", self.n(40, 100)),
            format!("at_war = {}", self.odds(20)),
            format!("owns = {}", self.table(&w.buildings, 1, 1, 2)),
        ];
        let more = self.some(12, lines, ", ");
        format!("{{ after_minutes = {}, {more} }}", self.0.roll(8))
            .replace(",  }", " }")
            .replace(", , ", ", ")
    }

    fn then(&mut self, w: &Words, ending: bool, chance: bool) -> String {
        let mut lines = vec![
            format!("gives = {}", self.table(&w.goods, 4, 0, 5000)),
            format!("takes = {}", self.table(&w.goods, 4, 0, 5000)),
            format!("people_come = {}", self.n(1, 50)),
            format!("people_leave = {}", self.n(1, 50)),
            format!(
                "mood = {{ id = \"{}\", minutes = {} }}",
                w.moods[self.0.roll(w.moods.len())],
                self.n(1, 240)
            ),
            format!("knowledge = {}", self.n(1, 2000)),
            format!("culture = {}", self.n(1, 2000)),
            format!("teaches = [\"{}\"]", self.one(&w.techs)),
            format!("reveals = {}", self.n(5, 120)),
            format!("raiders = {}", self.n(1, 30)),
            format!("danger = \"{}\"", self.one(&w.dangers)),
            format!("troops = {}", self.table(&w.soldiers, 9, 1, 10)),
            format!("opinion = {}", self.n(0, 100) as i32 - 50),
            format!(
                "later = {{ story = \"{}\", minutes = {} }}",
                self.one(&w.stories),
                self.n(1, 5)
            ),
        ];
        if ending && self.odds(4) {
            lines.push(format!("ends = \"{}\"", self.one(&["nothing", "gold"])));
        }
        if chance {
            let (a, b) = (self.then(w, false, false), self.then(w, false, false));
            lines.push(format!(
                "chance = {{ percent = {}, then = {a}, otherwise = {b} }}",
                self.n(1, 99)
            ));
        }
        format!("{{ {} }}", self.some(30, lines, ", "))
    }

    fn a_mod(&mut self, w: &Words) -> Mod {
        let mut files = Files::from([(
            "mod.toml".to_string(),
            b"format = 1\nid = \"wild\"\nname = \"Wild\"\nversion = \"1\"".to_vec(),
        )]);
        let (mut b, mut u, mut s) = (String::new(), String::new(), String::new());
        for i in 0..hm_mods::limits::BUILDINGS {
            b += &format!("[building.b{i}]\nname = \"B{i}\"\nabout = \"b\"\nlooks_like = \"tavern\"\nsize = 2\n");
            b += &format!(
                "category = \"{}\"\ncost = {}\n",
                self.one(&["industry", "military", "civic", "gathering"]),
                self.table(&w.goods, 3, 0, 2000)
            );
            b += &format!(
                "workers = {}\nbuild_seconds = {}\ncitizens_for_each = {}\n",
                self.n(1, 30),
                self.n(1, 600),
                self.n(5, 200)
            );
            let lines = vec![
                format!("strength = {}", self.n(10, 20_000)),
                format!("upkeep = {}", self.n(0, 100)),
                format!("knowledge = {}", self.n(0, 200)),
                format!("culture = {}", self.n(0, 200)),
                format!("storage = {}", self.n(0, 5000)),
                format!(
                    "recipe = {{ uses = {}, makes = {{ \"{}\" = {} }}, seconds = {} }}",
                    self.table(&w.goods, 2, 0, 500),
                    self.one(&w.goods),
                    self.n(1, 500),
                    self.n(1, 600)
                ),
                format!("trains = [\"u{}\", \"militia\"]", self.0.roll(8)),
                format!("limit = {}", self.n(0, 99)),
                format!("tech = \"{}\"", self.one(&w.techs)),
                self.one(&["on_shore = true", "on_shore = false"]).to_string(),
            ];
            b += &self.some(50, lines, "\n");
            b += "\n";
        }
        for k in &w.buildings {
            if self.odds(60) {
                b += &format!("[change.{k}]\n");
                let lines = vec![
                    format!("cost = {}", self.table(&w.goods, 3, 0, 2000)),
                    format!("build_seconds = {}", self.n(1, 2000)),
                    format!("strength = {}", self.n(10, 20_000)),
                    format!("upkeep = {}", self.n(0, 100)),
                    format!("culture = {}", self.n(0, 200)),
                    format!("knowledge = {}", self.n(0, 200)),
                    format!("storage = {}", self.n(0, 5000)),
                ];
                b += &self.some(50, lines, "\n");
                b += "\n";
            }
        }
        let numbers = |d: &mut Self, percent| {
            let lines = vec![
                format!("health = {}", d.n(10, 3000)),
                format!("attack = {}", d.n(0, 300)),
                format!("armour = {}", d.n(0, 50)),
                format!("range = {}", d.n(1, 12)),
                format!("attack_seconds = {}.3", d.n(0, 19)),
                format!("speed = {}.4", d.n(0, 4)),
                format!("vision = {}", d.n(2, 16)),
                format!("people = {}", d.n(1, 10)),
                format!("upkeep = {}", d.n(0, 50)),
                format!("train_seconds = {}", d.n(1, 600)),
            ];
            d.some(percent, lines, "\n") + "\n"
        };
        for i in 0..hm_mods::limits::UNITS {
            u += &format!("[unit.u{i}]\nname = \"U{i}\"\nabout = \"u\"\n");
            u += &format!(
                "looks_like = \"{}\"\ncost = {}\n",
                self.one(&["militia", "archer", "crossbowman", "knight", "cannon", "spearman"]),
                self.table(&w.goods, 3, 0, 2000)
            );
            u += &numbers(self, 60);
        }
        for k in ["militia", "settler", "scout", "raider", "caravan", "warlord"] {
            u += &format!("[change.{k}]\n");
            if self.odds(50) {
                u += &format!(
                    "speed = {}.4\ncost = {}\n",
                    self.n(0, 4),
                    self.table(&w.goods, 3, 0, 2000)
                );
            }
        }
        for m in &w.moods {
            let effects = [
                "happiness",
                "food",
                "industry",
                "growth",
                "attack",
                "unit_speed",
                "storage",
                "upkeep",
            ];
            let effects: Vec<String> = effects
                .iter()
                .map(|e| format!("{e} = {}", self.n(0, 100) as i32 - 50))
                .collect();
            s += &format!("[mood.{m}]\nname = \"{m}\"\neffects = {{ {} }}\n", effects.join(", "));
        }
        for t in &w.stories {
            s += &format!("[story.{t}]\nname = \"{t}\"\ntext = \"t\"\nwhen = {}\n", self.when(w));
            for n in 0..2 {
                s += &format!(
                    "[[story.{t}.answer]]\ntext = \"a\"\nresult = \"r\"\nthen = {}\n",
                    self.then(w, false, true)
                );
                if n == 0 {
                    s += &format!("price = {}\n", self.table(&w.goods, 2, 0, 100));
                }
            }
        }
        for d in hm_content::Dilemma::ALL {
            if self.odds(40) {
                s += &format!("[change.{}]\nnever = true\n", d.id());
            }
        }
        // Everything has to come from somewhere.
        let all: Vec<String> = (0..8).map(|i| format!("\"u{i}\"")).collect();
        b += &format!("[change.barracks]\ntrains_also = [{}]\n", all.join(", "));
        for (n, t) in [("buildings.toml", b), ("units.toml", u), ("stories.toml", s)] {
            files.insert(n.into(), t.into_bytes());
        }
        Mod::from_files(files).unwrap_or_else(|p| panic!("{p:#?}"))
    }

    fn scenario(&mut self, w: &Words) -> Source {
        let mut s = String::from("format = 1\nname = \"Wild\"\nhome = \"wild\"\n[world]\n");
        s += &format!("size = 128\nseed = {}\nrivals = {}\n", self.0.roll(1000), self.n(0, 8));
        let lines = vec![
            format!("raiders = \"{}\"", self.one(&["none", "bold", "timid"])),
            format!("wildness = \"{}\"", self.one(&["none", "harsh", "gentle"])),
            format!("lie = \"{}\"", self.one(&["islands", "two_lands", "highlands"])),
            format!("age = \"{}\"", self.one(&["bronze", "crown", "reason"])),
            format!("pace = \"{}\"", self.one(&["brisk", "relaxed"])),
            format!("temperament = \"{}\"", self.one(&["fierce", "gentle"])),
            format!("truce_minutes = {}", self.n(0, 20)),
            "endless_winter = true".into(),
        ];
        s += &self.some(60, lines, "\n");
        s += &format!(
            "\n[founder]\ngifts = {}\nknows = [\"{}\"]\nworks = {{ fishery = 2, mine = {}, market = {}, \"wild.b1\" = 3 }}\nsworn_off = [\"farm\"]\n",
            self.table(&w.goods, 5, 0, 5000),
            self.one(&w.techs),
            self.n(1, 6),
            self.n(1, 6)
        );
        for n in 0..self.0.roll(4) {
            s += &format!(
                "[[realm]]\nname = \"R{n}\"\nculture = \"rivermark\"\nstart = {}\nopinion = {}\n",
                n * 3 + 1,
                self.n(0, 200) as i32 - 100
            );
        }
        match self.0.roll(4) {
            0 => {}
            1 => s += "[contest]\ncounts = \"rank\"\nkind = \"at_the_bell\"\nminutes = 6\nmarks = [4, 2, 1]\n",
            2 => {
                let (goal, minutes) = (self.n(1, 90), self.n(3, 9));
                s += &format!(
                    "[contest]\ncounts = \"people\"\nkind = \"race\"\ncontested = true\ngoal = {goal}\nminutes = [{minutes}, {minutes}, 1]\n"
                );
            }
            _ => {
                s += "[contest]\ncounts = \"buildings\"\nof = \"wild.b2\"\nkind = \"at_the_bell\"\nminutes = 9\nmarks = [1, 2, 3]\n"
            }
        }
        for _ in 0..self.n(1, hm_mods::limits::HAPPENINGS) {
            s += &format!(
                "[[happening]]\nwhen = {}\ntext = \"x\"\nthen = {}\n",
                self.when(w),
                self.then(w, true, true)
            );
            if self.odds(80) {
                s += &format!("again_minutes = {}\n", self.n(1, 4));
            }
        }
        Source::read("wild.toml", s.as_bytes()).unwrap_or_else(|p| panic!("{p}\n{s}"))
    }
}

/// What there is to call by name.
struct Words {
    goods: Vec<&'static str>,
    techs: Vec<&'static str>,
    dangers: Vec<&'static str>,
    buildings: Vec<&'static str>,
    soldiers: Vec<&'static str>,
    stories: Vec<&'static str>,
    moods: Vec<&'static str>,
}

/// Whole worlds with everything a stranger may write at once. No step may panic or take long, whatever comes out has to be numbers, and
/// it can be saved and opened again. Set `HM_FUZZ_WORLDS` to go on for longer, and `HM_FUZZ_SEED` to begin elsewhere.
#[test]
fn wild_worlds() {
    use hm_content::*;
    use hm_sim::*;
    let from = |key: &str, or: u64| std::env::var(key).ok().and_then(|n| n.parse().ok()).unwrap_or(or);
    let words = Words {
        goods: Resource::ALL.iter().map(|k| k.id()).collect(),
        techs: Tech::ALL.iter().map(|k| k.id()).collect(),
        dangers: Hazard::ALL.iter().map(|k| k.id()).collect(),
        buildings: (BuildingKind::ALL.iter())
            .filter(|k| **k != BuildingKind::Barracks)
            .map(|k| k.id())
            .collect(),
        soldiers: "u0 u1 u2 u3 u4 u5 u6 u7 militia archer knight cannon catapult"
            .split(' ')
            .collect(),
        stories: "s0 s1 s2 s3 s4 s5 s6 s7".split(' ').collect(),
        moods: "glad glum".split(' ').collect(),
    };
    let (seed, worlds) = (from("HM_FUZZ_SEED", 1), from("HM_FUZZ_WORLDS", 14));
    let run = |n: u64| {
        let mut d = Scribbler(Dice((seed + n).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1));
        for _ in 0..9 {
            d.0.roll(2);
        }
        let m = d.a_mod(&words);
        // Every third world is an ordinary one, where the mod is all there is.
        let story = (!n.is_multiple_of(3)).then(|| d.scenario(&words));
        let l = Loadout::new(vec![m], story, None).unwrap_or_else(|p| panic!("world {n}: {p:#?}"));
        let _open = book::borrow(l.book().unwrap());
        let mut sim = l.world(l.config(SimConfig {
            seed: n,
            width: 128,
            height: 128,
            ai_civs: 5,
            protection_ticks: 600,
            ..Default::default()
        }));
        let mut mine = Vec::new();
        for (k, culture) in Culture::ALL.iter().take(3).enumerate() {
            let spec = CivSpec {
                name: format!("P{k}"),
                culture: *culture,
                controller: Controller::Human,
            };
            let me = sim.spawn_civ(spec);
            assert!(k > 0 || me.is_some(), "world {n}: no room for the founder");
            mine.extend(me);
        }
        // They keep the part they take in the scenario, but the computer does the work.
        mine.iter().for_each(|me| sim.set_controller(*me, Controller::Ai));
        let (mut slowest, mut news, mut squads) = (Duration::ZERO, 0, 0);
        // Some go on until there are second towns.
        let minutes = if n.is_multiple_of(5) { 45 } else { 12 };
        for t in 0..minutes * 60 * TICKS_PER_SECOND {
            let start = Instant::now();
            sim.step();
            slowest = slowest.max(start.elapsed());
            news += sim.drain_events().len();
            if t % 3000 == 2999 {
                for me in &mine {
                    let v = sim.own(*me);
                    let fine = v.happiness.is_finite() && v.stock.iter().chain(&v.rates).all(|s| s.is_finite());
                    assert!(fine && v.population <= 6000, "world {n}: {v:?}");
                    sim.buildings_for(*me);
                    squads = squads.max(sim.units_for(*me).len());
                    let army = sim.units_for(*me).iter().filter(|u| u.owner == Some(*me)).count();
                    assert!(army <= 200, "world {n}: {army} squads");
                }
                sim = Sim::load(&sim.save()).unwrap_or_else(|e| panic!("world {n} cannot be opened again: {e:?}"));
            }
        }
        println!("world {n}: slowest step {slowest:?}, {news} events, {squads} squads in sight");
        assert!(slowest < Duration::from_secs(2), "world {n}: one step took {slowest:?}");
    };
    // Two at a time, because each world is slow and none knows of another.
    std::thread::scope(|s| {
        for half in 0..2 {
            s.spawn(move || (0..worlds).filter(|n| n % 2 == half).for_each(run));
        }
    });
}
