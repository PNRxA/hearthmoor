//! Every example in docs/MODDING.md is read here as if a player had typed it in, and its lists have to be those of the game.

use hm_content::*;
use hm_mods::{Kind, Library, Loadout, MapFile, Mod, limits, pack::Files, scenario::Source};
use std::collections::BTreeMap;

const GUIDE: &str = include_str!("../../../docs/MODDING.md");

/// The examples by file. Several for the same file belong together.
fn examples() -> BTreeMap<String, String> {
    let mut out = BTreeMap::<String, String>::new();
    for block in GUIDE.split("```toml\n").skip(1) {
        let text = block.split("```").next().unwrap();
        let first = text.lines().next().unwrap();
        let file = first
            .strip_prefix("# ")
            .unwrap_or_else(|| panic!("this example does not say its file: {first}"));
        let all = out.entry(file.into()).or_default();
        all.push_str(text);
        all.push('\n');
    }
    out
}

fn example_mod() -> Mod {
    let mut files = Files::new();
    let speech = GUIDE.split("```po\n").nth(1).unwrap().split("```").next().unwrap();
    files.insert("lang/de.po".into(), speech.into());
    for (name, text) in examples() {
        if !name.starts_with("maps/") && !name.starts_with("scenarios/") {
            files.insert(name, text.into_bytes());
        }
    }
    // The picture that the guide talks about is that of the example mod.
    let art = hm_mods::samples::files("ferry_tales")
        .unwrap()
        .remove("art/ferry_bakery.png")
        .unwrap();
    files.insert("art/tea_house.png".into(), art);
    Mod::from_files(files).unwrap_or_else(|p| panic!("{p:#?}"))
}

fn example_map() -> MapFile {
    let text = &examples()["maps/two_shores.toml"];
    let mut m = MapFile::sea(64, 64);
    m.terrain.fill(Terrain::Grass);
    let m = m.write();
    // The guide leaves out most rows, because nobody wants to read them.
    let rows = m[m.find("ground = ").unwrap()..].to_string();
    let (head, lists) = text.split_once("[[start]]").unwrap();
    let head = head.split("ground = ").next().unwrap();
    let all = format!("{head}\n{rows}\n[[start]]{lists}");
    MapFile::read("maps/two_shores.toml", all.as_bytes()).unwrap_or_else(|p| panic!("{p:#?}"))
}

#[test]
fn the_examples_work() {
    let m = example_mod();
    let c = m.contents();
    assert!(
        c.new_buildings > 0 && c.changed_buildings > 0 && c.new_units > 0 && c.changed_units > 0,
        "{c:?}"
    );
    assert!(c.stories > 0 && c.names > 0, "{c:?}");
    let map = example_map();
    assert_eq!((map.starts.len(), map.sites.len(), map.herds.len()), (2, 1, 1));
    let scenarios: Vec<_> = examples()
        .into_iter()
        .filter(|(k, _)| k.starts_with("scenarios/"))
        .collect();
    assert!(scenarios.len() >= 2);
    for (file, text) in scenarios {
        let s = Source::read(&file, text.as_bytes()).unwrap_or_else(|p| panic!("{p}"));
        let l = Loadout::new(vec![example_mod()], Some(s), Some(map.clone())).unwrap_or_else(|p| panic!("{p:#?}"));
        l.book().unwrap();
    }
}

/// The settings that the guide gives for a server name things that are there.
#[test]
fn the_samples_it_names_are_there() {
    let l = Library::new("/nowhere/at/all");
    for kind in Kind::ALL {
        for e in l.list(kind) {
            assert!(GUIDE.contains(&format!("`{}`", e.id)), "{} is not in the guide", e.id);
        }
    }
}

#[test]
fn the_limits_are_those_of_the_rules() {
    let rows = [
        ("New buildings in one world", limits::BUILDINGS),
        ("New units in one world", limits::UNITS),
        ("New stories in one world", limits::STORIES),
        ("Mods in one world", limits::MODS),
        ("Moods in one world", limits::MOODS),
        ("Files in one mod", limits::FILES),
        ("Pictures in one mod", limits::PICTURES),
        ("Happenings in one scenario", limits::HAPPENINGS),
        ("Realms that a scenario names", limits::REALMS),
        ("Starting places on one map", limits::STARTS),
        ("Camps and sites on one map", limits::SITES),
        ("Herds on one map", limits::HERDS),
        ("Names in one list", limits::NAMES),
    ];
    for (what, n) in rows {
        assert!(GUIDE.contains(&format!("| {what} | {n} |")), "| {what} | {n} |");
    }
}

/// If this fails because the game has something new, put what it prints into the guide.
#[test]
fn it_knows_every_id() {
    let mut out = String::new();
    let mut list = |title: &str, ids: Vec<&str>| {
        out += &format!(
            "**{title}**: {}\n\n",
            ids.iter().map(|i| format!("`{i}`")).collect::<Vec<_>>().join(", ")
        );
    };
    macro_rules! all {
        ($($title:literal $kind:ident),+ $(,)?) => { $(list($title, $kind::ALL.iter().map(|k| k.id()).collect());)+ };
    }
    all!("Goods" Resource, "Buildings" BuildingKind, "Units" UnitKind, "Technologies" Tech, "Ages" Age, "Peoples" Culture,
        "Services" Service, "Categories of buildings" BuildCategory, "Seasons" Season, "Dangers of nature" Hazard,
        "Growth and deposits" Feature, "Camps and sites" PoiKind, "Herds" Beast, "Lies of the land" MapKind,
        "Temperaments" Temperament, "Raiders" RaiderMight, "Paces" Pace, "Nature" Wildness, "Stories" Dilemma);
    assert!(GUIDE.contains(out.trim_end()), "the lists of ids should be:\n\n{out}");
}

#[test]
fn a_mod_speaks_other_languages_but_only_for_itself() {
    let m = example_mod();
    assert_eq!(m.speech.len(), 1);
    let said = |m: &Mod| -> Vec<String> {
        m.speech[0]
            .entries
            .iter()
            .flat_map(|e| e.said.clone())
            .skip(1)
            .collect()
    };
    // The last is the name of the house within a sentence.
    assert_eq!(
        said(&m),
        ["Teehaus", "Blätter, heißes Wasser und Meinungen.", "Teehaus"]
    );
    assert_eq!(m.speech[0].entries[3].text, "tea house");

    let with = |name: &str, more: &str| {
        let mut files = m.pack.files.clone();
        let mut text = files.remove("lang/de.po").unwrap();
        text.extend(more.as_bytes());
        files.insert(name.into(), text);
        Mod::from_files(files)
    };
    // What the game says is not the business of a mod.
    let other = with("lang/de.po", "\nmsgid \"Leave\"\nmsgstr \"Bleib\"\n").unwrap();
    assert_eq!(said(&other).len(), 3);
    let own = with("lang/de.po", "\nmsgid \"tea house\"\nmsgstr \"Teehause\"\n").unwrap();
    assert_eq!(said(&own)[2..], ["Teehause"]);
    for (name, more) in [
        ("lang/fr.po", ""),
        ("lang/DE.po", ""),
        ("lang/../de.po", ""),
        ("lang/de.po", "\nmsgid \"Kettle\"\nmsgstr \"[i ui/x]\"\n"),
        ("lang/de.po", "\nmsgid \"Kettle\"\nmsgstr \"a\u{e}b\"\n"),
        ("lang/de.po", "\nmsgid \"Kettle\"\nmsgstr \"a\u{202e}b\"\n"),
        ("lang/de.po", "\nmsgid \"Kettle\"\nmsgstr \"a\\nb\"\n"),
        (
            "lang/de.po",
            &format!("\nmsgid \"Kettle\"\nmsgstr \"{}\"\n", "K".repeat(81)),
        ),
        ("lang/de.po", "\nmsgid \"Kettle\"\nnonsense\n"),
    ] {
        assert!(with(name, more).is_err(), "{name} {more:?}");
    }
}
