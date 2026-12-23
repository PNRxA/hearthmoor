//! Scenarios made by players. The scenario editor changes the table itself, and this reads it.

use crate::{
    limits,
    map::MapFile,
    read::{Desk, Page, Pen, Problem, Problems, parse},
    rules::{self, Names, ids, techs},
};
use hm_content::*;
use hm_words::say;
use std::collections::BTreeMap;
use toml::{Table, Value};

pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub table: Table,
    /// For complaints.
    pub file: String,
    /// The mod it came with, whose things it can use without saying so.
    pub home: Option<String>,
}

/// What it says about itself and what it needs, before anything else is looked at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub name: String,
    pub author: String,
    pub tagline: String,
    /// The id of a map, or `mod_id/map_id`. Without one the world is made by chance.
    pub map: Option<String>,
    /// Ids of mods.
    pub mods: Vec<String>,
}

impl Source {
    pub fn read(file: &str, bytes: &[u8]) -> Result<Self, Problem> {
        let table = parse(file, bytes)?;
        let home = table.get("home").and_then(Value::as_str);
        Ok(Self {
            home: home.filter(|h| crate::read::is_id(h)).map(String::from),
            file: file.into(),
            table,
        })
    }
    /// All of it, and where it came from.
    pub fn text(&self) -> String {
        let mut t = self.table.clone();
        if let Some(h) = &self.home {
            t.insert("home".into(), Value::String(h.clone()));
        }
        t.to_string()
    }

    pub fn card(&self) -> Result<Card, Problems> {
        let desk = Desk::default();
        let p = Page::new(&desk, &self.file, &self.table);
        let c = Card {
            name: p.needs_text("name", limits::NAME),
            author: p.text("author", limits::NAME).unwrap_or_default(),
            tagline: p.text("tagline", limits::LINE).unwrap_or_default(),
            map: p.has("map").then(|| p.reference("map")),
            mods: p.texts("mods", limits::MODS, limits::ID).unwrap_or_default(),
        };
        if c.mods.iter().any(|m| !crate::read::is_id(m)) {
            p.wrong("mods", crate::read::id_rule());
        }
        desk.sign(c)
    }

    /// What it is called, as far as that can be read.
    pub fn name(&self) -> Option<String> {
        let name = crate::read::clean(self.table.get("name")?.as_str()?, limits::NAME);
        Some(name).filter(|n| !n.is_empty())
    }

    /// The seed of its world, if whoever made it has chosen one.
    pub fn seed(&self) -> Option<u64> {
        let world = self.table.get("world")?.as_table()?;
        world.get("seed")?.as_integer().and_then(|n| u64::try_from(n).ok())
    }

    /// What a player may know: all but the things that are still to happen, who starts where, and what the land is made from, since
    /// anybody could make the same land at home and look at all of it.
    pub fn redacted(&self) -> Self {
        let mut s = self.clone();
        for k in ["happening", "mood", "map"] {
            s.table.remove(k);
        }
        if let Some(Value::Table(w)) = s.table.get_mut("world") {
            for k in ["seed", "size", "lie"] {
                w.remove(k);
            }
        }
        if let Some(Value::Table(f)) = s.table.get_mut("founder") {
            f.remove("start");
        }
        if let Some(Value::Array(all)) = s.table.get_mut("realm") {
            all.iter_mut().filter_map(Value::as_table_mut).for_each(|r| {
                r.remove("start");
            });
        }
        s
    }

    /// Whether the starting places it speaks of are on the map.
    pub fn on_map(&self, map: &MapFile) -> Problems {
        let n = map.starts.len();
        let wrong = |at: String, v: Option<&Value>| {
            let k = v?.as_integer()?;
            let what = say!(
                "There is no starting place {place} on the map. It has {n}.",
                place = k,
                n
            );
            (!(1..=n as i64).contains(&k)).then(|| Problem::new(&self.file, &at, what))
        };
        let start = |v: &'_ Value| v.as_table().and_then(|t| t.get("start")).cloned();
        let founder = self.table.get("founder").and_then(start);
        let mut out: Problems = wrong("founder.start".into(), founder.as_ref()).into_iter().collect();
        let realms = self.table.get("realm").and_then(Value::as_array).into_iter().flatten();
        for (i, r) in realms.enumerate() {
            out.extend(wrong(format!("realm[{}].start", i + 1), start(r).as_ref()));
        }
        out
    }
}

/// Everything the scenario can call by name.
pub fn names(s: &Source, all: &BTreeMap<String, Names>) -> Names {
    let mut out = s.home.as_ref().and_then(|h| all.get(h)).cloned().unwrap_or_default();
    for (id, n) in all {
        let full = |k: &String| format!("{id}.{k}");
        out.buildings.extend(n.buildings.iter().map(|(k, v)| (full(k), *v)));
        out.units.extend(n.units.iter().map(|(k, v)| (full(k), *v)));
        out.stories.extend(n.stories.iter().map(|(k, v)| (full(k), *v)));
        out.moods.extend(n.moods.iter().map(|(k, v)| (full(k), *v)));
    }
    out
}

/// Names of what can be counted.
pub const COUNTS: [&str; 10] = [
    "people",
    "trade_gold",
    "rank",
    "stock",
    "buildings",
    "techs",
    "land",
    "camps",
    "sites",
    "score",
];

fn contest(p: &Page, d: &mut ScenarioDef, names: &Names) {
    let Some(c) = p.page("contest") else { return };
    c.needs("counts");
    c.needs("kind");
    c.needs("minutes");
    let counts = c
        .pick("counts", |s| COUNTS.iter().position(|c| *c == s), &COUNTS)
        .unwrap_or(0);
    d.tally = match COUNTS[counts] {
        "trade_gold" => Tally::TradeGold,
        "rank" => Tally::Rank,
        "stock" => {
            c.needs("of");
            let of = c.pick("of", Resource::from_id, &ids(Resource::ALL, Resource::id));
            Tally::Stock(of.unwrap_or(Resource::Gold))
        }
        "buildings" => {
            c.needs("of");
            let of = c.pick("of", |s| names.building(s), &names.building_ids());
            Tally::Buildings(of.unwrap_or(BuildingKind::House))
        }
        "techs" => Tally::Techs,
        "land" => Tally::Land,
        "camps" => Tally::Camps,
        "sites" => Tally::Sites,
        "score" => Tally::Score,
        _ => Tally::People,
    };
    let rank = d.tally == Tally::Rank;
    let race = c.pick(
        "kind",
        |s| ["at_the_bell", "race"].iter().position(|k| *k == s),
        &["at_the_bell", "race"],
    );
    if race == Some(1) {
        c.needs("goal");
        if rank {
            c.wrong(
                "counts",
                say!("A race cannot be about a place among the realms. Count something that grows."),
            );
        }
        let minutes = c.three("minutes", 240).unwrap_or([60, 45, 30]);
        if !(minutes[0] >= minutes[1] && minutes[1] >= minutes[2] && minutes[2] > 0) {
            let what = say!("Bronze gives the most minutes and gold the fewest, such as [60, 45, 30].");
            c.wrong("minutes", what);
        }
        d.minutes = minutes[0];
        d.contest = Some(Contest::Race {
            goal: c.whole("goal", 1, 1_000_000).unwrap_or(1),
            minutes,
            contested: c.flag("contested"),
        });
    } else {
        c.needs("marks");
        d.minutes = c.whole("minutes", 1, 240).unwrap_or(30);
        // There are no more places than realms.
        let most = if rank { limits::REALMS as u32 + 1 } else { 1_000_000 };
        let m = c.three("marks", most).unwrap_or([1; 3]);
        let rising = m[0] <= m[1] && m[1] <= m[2];
        let falling = m[0] >= m[1] && m[1] >= m[2];
        if m.contains(&0) || if rank { !falling } else { !rising } {
            let what = if rank {
                say!("These are places among the realms, and the best is 1, such as [4, 2, 1].")
            } else {
                say!("Gold has to take at least as much as silver, and silver as bronze, such as [40, 60, 80].")
            };
            c.wrong("marks", what);
        }
        d.contest = Some(Contest::AtTheBell(m));
    }
    c.done();
}

/// Puts the scenario into the place that the book keeps for it.
pub fn write(s: &Source, mut names: Names, book: &mut Book, desk: &Desk, pen: &Pen) {
    let p = Page::new(desk, &s.file, &s.table);
    let mut d = PLAIN_SCENARIO;
    p.needs("format");
    p.whole("format", FORMAT, FORMAT);
    // See to it that all of these count as known.
    let _ = (p.has("author"), p.has("map"), p.has("mods"), p.has("home"));
    let name = pen.text(p.needs_text("name", limits::NAME));
    let text = |key, most| pen.text(p.text(key, most).unwrap_or_default());
    d.tagline = text("tagline", limits::LINE);
    d.setup = text("setup", limits::TEXT);
    d.goal = text("goal", limits::TEXT);
    d.twist = text("twist", limits::TEXT);
    d.hint = text("hint", limits::TEXT);
    if let Some(e) = p.page("endings") {
        for (i, key) in ["nothing", "bronze", "silver", "gold"].into_iter().enumerate() {
            d.endings[i] = pen.text(e.text(key, limits::TEXT).unwrap_or_default());
        }
        e.done();
    }
    rules::moods(&p, &mut names, book, pen);

    if let Some(w) = p.page("world") {
        let or_none = |v: Vec<&'static str>| -> Vec<&'static str> { std::iter::once("none").chain(v).collect() };
        if let Some(k) = w.pick("lie", MapKind::from_id, &ids(MapKind::ALL, MapKind::id)) {
            d.map = k;
        }
        d.seed = w.seed("seed").unwrap_or(d.seed);
        d.size = w.whole("size", 128, 384).map_or(192, |n| n as u16);
        d.rivals = w.whole("rivals", 0, limits::REALMS as u32).unwrap_or(0) as u16;
        if let Some(k) = w.pick(
            "temperament",
            Temperament::from_id,
            &ids(Temperament::ALL, Temperament::id),
        ) {
            d.temperament = k;
        }
        let known = or_none(ids(RaiderMight::ALL, RaiderMight::id));
        let find = |s: &str| {
            if s == "none" {
                Some(None)
            } else {
                RaiderMight::from_id(s).map(Some)
            }
        };
        d.raiders = w.pick("raiders", find, &known).unwrap_or(Some(RaiderMight::Usual));
        if let Some(k) = w.pick("age", Age::from_id, &ids(Age::ALL, Age::id)) {
            d.age = k;
        }
        if let Some(k) = w.pick("pace", Pace::from_id, &ids(Pace::ALL, Pace::id)) {
            d.pace = k;
        }
        let known = or_none(ids(Wildness::ALL, Wildness::id));
        let find = |s: &str| {
            if s == "none" {
                Some(None)
            } else {
                Wildness::from_id(s).map(Some)
            }
        };
        d.wildness = w.pick("wildness", find, &known).unwrap_or(Some(Wildness::Normal));
        d.protection_minutes = w.whole("truce_minutes", 0, 240).unwrap_or(10);
        d.winter = w.flag("endless_winter");
        w.done();
    }

    if let Some(f) = p.page("founder") {
        d.start = f.whole("start", 1, limits::STARTS as u32).map(|n| n as u16 - 1);
        d.gifts = pen.list(f.goods("gifts", 5000.0).unwrap_or_default());
        d.lore = pen.list(
            f.picks("knows", Tech::COUNT, Tech::from_id, &techs())
                .unwrap_or_default(),
        );
        let simple = |s: &str| {
            let k = names.building(s)?;
            (!k.is_wonder() && !rules::many_faces(k) || matches!(k, BuildingKind::House | BuildingKind::Farm))
                .then_some(k)
        };
        let known: Vec<&str> = names
            .building_ids()
            .into_iter()
            .filter(|s| simple(s).is_some())
            .collect();
        d.works = pen.list(f.counts("works", 6, simple, &known).unwrap_or_default());
        let find = |s: &str| names.building(s).filter(|k| *k != BuildingKind::TownCenter);
        let banned = f.picks("sworn_off", BuildingKind::COUNT, find, &names.building_ids());
        d.banned = pen.list(banned.unwrap_or_default());
        f.done();
    }

    let mut realms = Vec::new();
    for r in p.pages("realm", limits::REALMS) {
        r.needs("culture");
        realms.push(RealmDef {
            name: pen.text(r.needs_text("name", hm_protocol::MAX_NAME_LEN)),
            culture: r
                .pick("culture", Culture::from_id, &ids(Culture::ALL, Culture::id))
                .unwrap_or(Culture::Aldermoor),
            start: r.whole("start", 1, limits::STARTS as u32).map(|n| n as u16 - 1),
            gifts: pen.list(r.goods("gifts", 5000.0).unwrap_or_default()),
            lore: pen.list(
                r.picks("knows", Tech::COUNT, Tech::from_id, &techs())
                    .unwrap_or_default(),
            ),
            opinion: r.num("opinion", -100.0, 100.0).unwrap_or(0.0),
        });
        r.done();
    }
    let mut taken: Vec<u16> = realms.iter().filter_map(|r| r.start).chain(d.start).collect();
    taken.sort_unstable();
    if taken.windows(2).any(|w| w[0] == w[1]) {
        p.wrong("realm", say!("Two realms are to start in the same place."));
    }
    d.rivals = d.rivals.max(realms.len() as u16);
    d.realms = pen.list(realms);

    contest(&p, &mut d, &names);

    let mut all = Vec::new();
    for h in p.pages("happening", limits::HAPPENINGS) {
        let when = rules::triggers(&h, &names);
        if when.is_empty() {
            h.wrong("when", rules::never());
        }
        let text = h.text("text", limits::TEXT).unwrap_or_default();
        let outcomes = rules::outcomes(&h, "then", &names, true, true, pen);
        if text.is_empty() && outcomes.is_empty() {
            h.wrong("", rules::nothing());
        }
        all.push(Happening {
            when: pen.list(when),
            again_minutes: h.num("again_minutes", 1.0, 240.0).unwrap_or(0.0),
            bad: h.flag("bad_news"),
            text: pen.text(text),
            outcomes: pen.list(outcomes),
        });
        h.done();
    }
    d.happenings = pen.list(all);
    p.done();
    book.scenarios[Scenario::Added.index()] = (name, d);
}

/// The smallest one there can be. Its land comes from `seed`.
pub fn blank(name: &str, seed: u32) -> Table {
    let mut t = Table::new();
    t.insert("format".into(), Value::Integer(FORMAT.into()));
    t.insert("name".into(), Value::String(name.into()));
    let mut world = Table::new();
    for (k, v) in [
        ("size", 192),
        ("rivals", 3),
        ("seed", seed.into()),
        ("truce_minutes", 10),
    ] {
        world.insert(k.into(), Value::Integer(v));
    }
    t.insert("world".into(), Value::Table(world));
    t
}
