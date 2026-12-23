//! Mods: what is in one, and whether it makes sense.

use crate::{
    art::{self, Picture, RISE, TILE},
    limits,
    map::MapFile,
    pack::{Files, Hash, Kind, Pack, language},
    read::{Desk, Page, Pen, Problem, Problems, parse},
    rules::{self, Names},
    scenario, speech,
};
use hm_content::*;
use hm_words::{po, say};
use std::collections::BTreeMap;
use toml::Table;

pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Info {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub about: String,
}

/// A mod that has been read and found to be in order.
#[derive(Clone, Debug)]
pub struct Mod {
    pub info: Info,
    pub hash: Hash,
    pub pack: Pack,
    tables: BTreeMap<String, Table>,
    pictures: BTreeMap<String, Picture>,
    pub maps: BTreeMap<String, MapFile>,
    /// What it says in other languages.
    pub speech: Vec<po::File>,
}

/// A summary for a list of what a mod does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contents {
    pub new_buildings: usize,
    pub changed_buildings: usize,
    pub new_units: usize,
    pub changed_units: usize,
    pub stories: usize,
    pub names: usize,
    pub maps: usize,
    pub scenarios: usize,
}

impl Mod {
    pub fn open(pack: Pack) -> Result<Self, Problems> {
        if pack.kind != Kind::Mod {
            return Err(vec![Problem::plain(say!("This is not a mod."))]);
        }
        let mut problems = Vec::new();
        if !pack.files.contains_key("mod.toml") {
            let what = say!("This file is missing. It says what the mod is called.");
            return Err(vec![Problem::new("mod.toml", "", what)]);
        }
        let mut m = Self {
            info: Info::default(),
            hash: pack.hash(),
            tables: BTreeMap::new(),
            pictures: BTreeMap::new(),
            maps: BTreeMap::new(),
            speech: Vec::new(),
            pack,
        };
        if m.pack.files.keys().filter(|n| n.starts_with("art/")).count() > limits::PICTURES {
            let what = say!("There may be {most} pictures.", most = limits::PICTURES);
            problems.push(Problem::new("art", "", what));
        }
        for (name, bytes) in &m.pack.files {
            if let Some(id) = inner(name, "art/", ".png") {
                match art::read(bytes) {
                    Ok(p) => {
                        m.pictures.insert(id.into(), p);
                    }
                    Err(what) => problems.push(Problem::new(name, "", what)),
                }
            } else if let Some(id) = inner(name, "maps/", ".toml") {
                match MapFile::read(name, bytes) {
                    Ok(map) => {
                        m.maps.insert(id.into(), map);
                    }
                    Err(p) => problems.extend(p),
                }
            } else if let Some(code) = language(name) {
                match speech::read(name, code, bytes) {
                    Ok(f) => m.speech.push(f),
                    Err(p) => problems.extend(p),
                }
            } else {
                match parse(name, bytes) {
                    Ok(t) => {
                        m.tables.insert(name.clone(), t);
                    }
                    Err(p) => problems.push(p),
                }
            }
        }
        if let Some(t) = m.tables.get("mod.toml") {
            let desk = Desk::default();
            let page = Page::new(&desk, "mod.toml", t);
            m.info = info(page);
            match desk.sign(()) {
                Ok(()) => {}
                Err(p) => problems.extend(p),
            }
        }
        speech::keep_own(&mut m.speech, m.tables.values());
        if problems.is_empty() {
            // By itself, to see whether everything in it makes sense.
            problems = compile(&[&m], None, &Pen::dry()).err().unwrap_or_default();
            for id in m.scenarios() {
                problems.extend(
                    compile(&[&m], Some(&m.scenario(&id)), &Pen::dry())
                        .err()
                        .unwrap_or_default(),
                );
            }
        }
        problems.truncate(limits::PROBLEMS);
        if problems.is_empty() { Ok(m) } else { Err(problems) }
    }

    pub fn from_files(files: Files) -> Result<Self, Problems> {
        Self::open(Pack::new(Kind::Mod, files).map_err(|p| vec![p])?)
    }

    fn page<'a>(&'a self, desk: &'a Desk, name: &'a str) -> Option<Page<'a>> {
        Some(Page::new(desk, name, self.tables.get(name)?))
    }
    /// Ids of its scenarios.
    pub fn scenarios(&self) -> Vec<String> {
        let ids = self.tables.keys().filter_map(|n| inner(n, "scenarios/", ".toml"));
        ids.map(String::from).collect()
    }
    pub fn scenario(&self, id: &str) -> scenario::Source {
        let file = format!("scenarios/{id}.toml");
        scenario::Source {
            table: self.tables.get(&file).cloned().unwrap_or_default(),
            file,
            home: Some(self.info.id.clone()),
        }
    }
    pub fn picture(&self, id: &str) -> Option<&Picture> {
        self.pictures.get(id)
    }

    /// Everything it adds that a scenario can call by name: of which sort, by which id, and what it is called.
    pub fn things(&self) -> Vec<(&'static str, String, String)> {
        let mut out = Vec::new();
        for (file, sort) in [
            ("buildings.toml", "building"),
            ("units.toml", "unit"),
            ("stories.toml", "story"),
            ("stories.toml", "mood"),
        ] {
            let all = self
                .tables
                .get(file)
                .and_then(|t| t.get(sort))
                .and_then(|v| v.as_table());
            for (id, v) in all.into_iter().flatten() {
                let name = v.get("name").and_then(|n| n.as_str()).unwrap_or(id);
                out.push((sort, id.clone(), name.into()));
            }
        }
        out
    }

    pub fn contents(&self) -> Contents {
        let count = |file: &str, key: &str| {
            let t = self.tables.get(file).and_then(|t| t.get(key));
            t.map_or(0, |v| {
                v.as_table()
                    .map_or_else(|| v.as_array().map_or(0, Vec::len), Table::len)
            })
        };
        Contents {
            new_buildings: count("buildings.toml", "building"),
            changed_buildings: count("buildings.toml", "change"),
            new_units: count("units.toml", "unit"),
            changed_units: count("units.toml", "change"),
            stories: count("stories.toml", "story"),
            names: count("names.toml", "culture"),
            maps: self.maps.len(),
            scenarios: self.scenarios().len(),
        }
    }
}

fn inner<'a>(name: &'a str, dir: &str, ending: &str) -> Option<&'a str> {
    name.strip_prefix(dir)?.strip_suffix(ending)
}

fn info(page: Page) -> Info {
    page.needs("format");
    page.whole("format", FORMAT, FORMAT);
    let i = Info {
        id: page.id("id"),
        name: page.needs_text("name", limits::NAME),
        version: page.needs_text("version", 16),
        author: page.text("author", limits::NAME).unwrap_or_default(),
        about: page.text("about", limits::TEXT).unwrap_or_default(),
    };
    page.done();
    i
}

/// How a building or unit that a mod has added looks.
#[derive(Clone, Debug, PartialEq)]
pub enum Look<K> {
    Like(K),
    Own(Picture),
}

/// What only those who draw the world need to know.
#[derive(Clone, Debug, Default)]
pub struct Looks {
    /// In the order of the spare places.
    pub buildings: Vec<Look<BuildingKind>>,
    /// The kind whose sounds, badges and icon stand in.
    pub akin: Vec<BuildingKind>,
    pub units: Vec<UnitKind>,
    /// The story whose picture is shown.
    pub stories: Vec<Dilemma>,
    /// New pictures for buildings of the game.
    pub repainted: Vec<(BuildingKind, Picture)>,
}

/// Puts mods and a scenario together. The mods have to be in the order of their ids, so that everybody gets the same.
pub fn compile(mods: &[&Mod], play: Option<&scenario::Source>, pen: &Pen) -> Result<(Book, Looks), Problems> {
    let desk = Desk::default();
    let mut book = Book::plain();
    let mut looks = Looks::default();
    let mut all: BTreeMap<String, Names> = BTreeMap::new();
    if mods.len() > limits::MODS {
        desk.complain(Problem::plain(say!(
            "There may be {most} mods in one world.",
            most = limits::MODS
        )));
    }

    // What everything is called comes first, because things refer to each other.
    let mut told = 0;
    for m in mods {
        let mut names = Names::default();
        let full = |what: String| {
            desk.complain(Problem::plain(format!("{}: {what}", m.info.name)));
        };
        for (id, _) in m
            .page(&desk, "buildings.toml")
            .iter()
            .flat_map(|p| p.named("building", 99))
        {
            match BuildingKind::SPARE.get(book.added_buildings) {
                Some(k) => {
                    book.added_buildings += 1;
                    names.buildings.insert(id.into(), *k);
                }
                None => full(say!(
                    "With this mod there would be too many new buildings in the world. There is room for {most}.",
                    most = limits::BUILDINGS
                )),
            }
        }
        for (id, _) in m.page(&desk, "units.toml").iter().flat_map(|p| p.named("unit", 99)) {
            match UnitKind::SPARE.get(book.added_units) {
                Some(k) => {
                    book.added_units += 1;
                    names.units.insert(id.into(), *k);
                }
                None => full(say!(
                    "With this mod there would be too many new units in the world. There is room for {most}.",
                    most = limits::UNITS
                )),
            }
        }
        for (id, _) in m.page(&desk, "stories.toml").iter().flat_map(|p| p.named("story", 99)) {
            match Dilemma::SPARE.get(told) {
                Some(k) => {
                    told += 1;
                    names.stories.insert(id.into(), *k);
                }
                None => full(say!(
                    "With this mod there would be too many new stories in the world. There is room for {most}.",
                    most = limits::STORIES
                )),
            }
        }
        if let Some(p) = m.page(&desk, "stories.toml") {
            rules::moods(&p, &mut names, &mut book, pen);
        }
        all.insert(m.info.id.clone(), names);
    }

    for m in mods {
        let names = &all[&m.info.id];
        if let Some(p) = m.page(&desk, "units.toml") {
            for (id, u) in p.named("unit", 99) {
                if let Some(k) = names.units.get(id) {
                    let (name, def, look) = rules::new_unit(&u, pen);
                    book.units[k.index()] = (name, def);
                    looks.units.push(look);
                }
                u.done();
            }
            for (id, u) in p.named("change", UnitKind::ALL.len()) {
                match UnitKind::from_id(id).filter(|k| !k.is_spare()) {
                    Some(k) => rules::changed_unit(&u, &mut book.units[k.index()], pen),
                    None => u.wrong("", say!("The game has no unit of this name.")),
                }
                u.done();
            }
            p.done();
        }
        if let Some(p) = m.page(&desk, "buildings.toml") {
            for (id, b) in p.named("building", 99) {
                if let Some(k) = names.buildings.get(id) {
                    let (name, def, akin, wanted) = rules::new_building(&b, names, pen);
                    let own = picture(m, &b, def.size);
                    looks.buildings.push(own.map_or(Look::Like(akin), Look::Own));
                    looks.akin.push(akin);
                    book.wanted.push(wanted);
                    book.buildings[k.index()] = (name, def);
                }
                b.done();
            }
            for (id, b) in p.named("change", BuildingKind::ALL.len()) {
                match BuildingKind::from_id(id).filter(|k| !k.is_spare()) {
                    Some(k) => {
                        rules::changed_building(&b, k, &mut book.buildings[k.index()], names, pen);
                        if let Some(p) = picture(m, &b, k.usual().size) {
                            if rules::many_faces(k) {
                                b.wrong(
                                    "picture",
                                    say!("This building has several pictures. They cannot be replaced by one."),
                                );
                            }
                            looks.repainted.push((k, p));
                        }
                    }
                    None => b.wrong("", say!("The game has no building of this name.")),
                }
                b.done();
            }
            p.done();
        }
        if let Some(p) = m.page(&desk, "stories.toml") {
            // Those have been read above.
            p.has("mood");
            for (id, s) in p.named("story", 99) {
                if let Some(k) = names.stories.get(id) {
                    let (name, def, tale, akin) = rules::story(&s, names, &book, pen);
                    looks.stories.push(akin);
                    book.dilemmas[k.index()] = (name, def);
                    book.tales.push(tale);
                }
                s.done();
            }
            for (id, s) in p.named("change", Dilemma::ALL.len()) {
                match Dilemma::from_id(id).filter(|k| !k.is_spare()) {
                    Some(k) => {
                        let d = &mut book.dilemmas[k.index()];
                        if let Some(t) = s.text("name", limits::NAME) {
                            d.0 = pen.text(t);
                        }
                        if let Some(t) = s.text("text", limits::TEXT) {
                            d.1.text = pen.text(t);
                        }
                        if s.flag("never") {
                            book.untold.push(k);
                        }
                    }
                    None => s.wrong("", say!("The game has no story of this name.")),
                }
                s.done();
            }
            p.done();
        }
        // Soldiers whom nobody can ever have are of no use to anybody. Buildings train them, and stories may send them.
        for (id, k) in &names.units {
            let train = |b: &(&str, BuildingDef)| b.1.trains.contains(k);
            if !names.trained.borrow().contains(k) && !book.buildings.iter().any(train) {
                let what = say!(
                    "Nobody ever gets this unit. Add it to the \"trains\" of a building, or to the \"troops\" of a story."
                );
                desk.complain(Problem::new("units.toml", &format!("unit.{id}"), what));
            }
        }
        if let Some(p) = m.page(&desk, "names.toml") {
            for (id, c) in p.named("culture", Culture::COUNT) {
                match Culture::from_id(id) {
                    Some(k) => rules::people(&c, k, &mut book, pen),
                    None => c.wrong("", say!("The game has no culture of this name.")),
                }
                c.done();
            }
            p.done();
        }
    }

    if let Some(s) = play {
        let names = scenario::names(s, &all);
        scenario::write(s, names, &mut book, &desk, pen);
    }
    desk.sign((book, looks))
}

fn picture(m: &Mod, page: &Page, size: u32) -> Option<Picture> {
    let id = page.text("picture", limits::ID)?;
    let Some(p) = m.picture(&id) else {
        page.wrong(
            "picture",
            say!("There is no picture of this name in the folder \"art\". Leave out the \".png\"."),
        );
        return None;
    };
    let (w, least) = (size * TILE, size * TILE);
    if p.w != w || !(least..=least + RISE).contains(&p.h) {
        let what = say!(
            "This picture is {width} by {height} pixels. For a building of this size it has to be {w} wide and {least} to {most} high.",
            width = p.w,
            height = p.h,
            w,
            least,
            most = least + RISE
        );
        page.wrong("picture", what);
        return None;
    }
    Some(p.clone())
}
