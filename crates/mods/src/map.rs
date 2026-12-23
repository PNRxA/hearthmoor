//! Maps made by players: a picture in letters, one for each tile, and lists of what stands on it.

use crate::{
    limits,
    read::{Desk, Page, Problem, Problems, parse},
};
use hm_content::{Beast, Feature, PoiKind, Terrain};
use hm_protocol::TilePos;
use hm_sim::{MadeMap, worldgen};
use hm_words::say;
use std::fmt::Write;

pub const FORMAT: u32 = 1;

/// Letter, ground, and whether the water is a river or a lake.
const GROUND: [(u8, Terrain, bool); 13] = [
    (b'~', Terrain::DeepWater, false),
    (b'-', Terrain::Water, false),
    (b'=', Terrain::Water, true),
    (b'o', Terrain::DeepWater, true),
    (b':', Terrain::Sand, false),
    (b'%', Terrain::Marsh, false),
    (b',', Terrain::Savanna, false),
    (b'.', Terrain::Grass, false),
    (b';', Terrain::Meadow, false),
    (b'_', Terrain::Tundra, false),
    (b'*', Terrain::Snow, false),
    (b'n', Terrain::Hills, false),
    (b'^', Terrain::Mountain, false),
];
const GROWTH: [(u8, Feature); 13] = [
    (b'.', Feature::None),
    (b'T', Feature::Forest),
    (b'P', Feature::Pine),
    (b'Y', Feature::Palm),
    (b'b', Feature::Berries),
    (b'r', Feature::Reeds),
    (b's', Feature::StoneDeposit),
    (b'o', Feature::OreDeposit),
    (b'c', Feature::ClayDeposit),
    (b'g', Feature::GoldDeposit),
    (b'f', Feature::Fish),
    (b'u', Feature::Stumps),
    (b'y', Feature::Saplings),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HerdSpot {
    pub kind: Beast,
    pub at: TilePos,
    pub heads: u8,
}

/// A map as it is drawn and kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapFile {
    pub name: String,
    pub author: String,
    pub about: String,
    pub w: u16,
    pub h: u16,
    /// Row by row.
    pub terrain: Vec<Terrain>,
    pub feature: Vec<Feature>,
    /// Water of rivers and lakes. Only they flood, and only there do beavers build.
    pub fresh: Vec<bool>,
    /// Centres of the places where realms may start.
    pub starts: Vec<TilePos>,
    pub sites: Vec<(PoiKind, TilePos)>,
    /// Without any, herds are scattered as in every other world.
    pub herds: Vec<HerdSpot>,
}

/// Whether something can grow or lie on this ground.
pub fn fits(f: Feature, t: Terrain) -> bool {
    match f {
        Feature::None => true,
        Feature::Fish => t == Terrain::Water,
        _ => t.buildable(),
    }
}

impl MapFile {
    /// Open sea in every direction.
    pub fn sea(w: u16, h: u16) -> Self {
        let n = usize::from(w) * usize::from(h);
        Self {
            name: "New Map".into(),
            author: String::new(),
            about: String::new(),
            w,
            h,
            terrain: vec![Terrain::DeepWater; n],
            feature: vec![Feature::None; n],
            fresh: vec![false; n],
            starts: Vec::new(),
            sites: Vec::new(),
            herds: Vec::new(),
        }
    }

    pub fn from_world(m: worldgen::Map) -> Self {
        Self {
            fresh: (m.terrain.iter().zip(&m.fresh))
                .map(|(t, f)| t.is_water() && *f)
                .collect(),
            // Leftovers of fires and beavers have no letter, and no new world has any.
            feature: m.feature,
            terrain: m.terrain,
            starts: m.starts.into_iter().take(limits::STARTS).collect(),
            sites: m.pois.into_iter().take(limits::SITES).collect(),
            ..Self::sea(m.w, m.h)
        }
    }

    pub fn idx(&self, p: TilePos) -> usize {
        usize::from(p.y) * usize::from(self.w) + usize::from(p.x)
    }
    pub fn has(&self, x: i32, y: i32) -> Option<TilePos> {
        let on = (0..i32::from(self.w)).contains(&x) && (0..i32::from(self.h)).contains(&y);
        on.then(|| TilePos::new(x as u16, y as u16))
    }
    pub fn pos(&self, i: usize) -> TilePos {
        TilePos::new((i % usize::from(self.w)) as u16, (i / usize::from(self.w)) as u16)
    }

    /// The world to play in.
    pub fn made(&self) -> MadeMap {
        MadeMap {
            map: worldgen::Map {
                w: self.w,
                h: self.h,
                terrain: self.terrain.clone(),
                feature: self.feature.clone(),
                fresh: self.fresh.clone(),
                pois: self.sites.clone(),
                starts: self.starts.clone(),
            },
            herds: self.herds.iter().map(|h| (h.kind, h.at, h.heads)).collect(),
        }
    }

    pub fn read(file: &str, bytes: &[u8]) -> Result<Self, Problems> {
        let table = parse(file, bytes).map_err(|p| vec![p])?;
        let desk = Desk::default();
        let page = Page::new(&desk, file, &table);
        page.whole("format", FORMAT, FORMAT);
        let side = |key| page.whole(key, limits::MAP_LEAST.into(), limits::MAP_MOST.into());
        let (Some(w), Some(h)) = (side("width"), side("height")) else {
            page.wrong("", say!("A map needs a width and a height."));
            return desk.sign(Self::sea(1, 1));
        };
        let (w, h) = (w as u16, h as u16);
        let mut m = Self {
            name: page.needs_text("name", limits::NAME),
            author: page.text("author", limits::NAME).unwrap_or_default(),
            about: page.text("about", limits::TEXT).unwrap_or_default(),
            ..Self::sea(w, h)
        };
        let rows = |key: &'static str| -> Vec<&str> {
            let text = table.get(key).and_then(|v| v.as_str()).unwrap_or_default();
            page.has(key);
            let rows: Vec<&str> = text.lines().map(str::trim_end).filter(|l| !l.is_empty()).collect();
            if rows.len() != usize::from(h) {
                let what = say!(
                    "There are {n} rows. The height of the map is {most}.",
                    n = rows.len(),
                    most = h
                );
                page.wrong(key, what);
                return Vec::new();
            }
            if let Some(y) = rows.iter().position(|r| r.len() != usize::from(w)) {
                let what = say!(
                    "Row {row} does not have {width} letters, which is the width of the map.",
                    row = y + 1,
                    width = w
                );
                page.wrong(key, what);
                return Vec::new();
            }
            rows
        };
        let strange = |key: &'static str, x: usize, y: usize| {
            page.wrong(
                key,
                say!(
                    "Letter {letter} of row {row} means nothing.",
                    letter = x + 1,
                    row = y + 1
                ),
            );
        };
        'ground: for (y, row) in rows("ground").iter().enumerate() {
            for (x, b) in row.bytes().enumerate() {
                let Some(g) = GROUND.iter().find(|g| g.0 == b) else {
                    strange("ground", x, y);
                    break 'ground;
                };
                let i = y * usize::from(w) + x;
                (m.terrain[i], m.fresh[i]) = (g.1, g.2);
            }
        }
        'growth: for (y, row) in rows("growth").iter().enumerate() {
            for (x, b) in row.bytes().enumerate() {
                let i = y * usize::from(w) + x;
                let Some(g) = GROWTH.iter().find(|g| g.0 == b) else {
                    strange("growth", x, y);
                    break 'growth;
                };
                if desk.is_clear() && !fits(g.1, m.terrain[i]) {
                    let what = say!(
                        "These two cannot be in one place, at letter {letter} of row {row}: {what}, {ground}.",
                        letter = x + 1,
                        row = y + 1,
                        what = g.1.word(),
                        ground = m.terrain[i].word()
                    );
                    page.wrong("growth", what);
                    break 'growth;
                }
                m.feature[i] = g.1;
            }
        }
        for s in page.pages("start", limits::STARTS) {
            m.starts.extend(s.place("at", w, h));
            s.needs("at");
            s.done();
        }
        let kinds: Vec<&str> = PoiKind::ALL.iter().map(|k| k.id()).collect();
        for s in page.pages("site", limits::SITES) {
            let (kind, at) = (s.pick("kind", PoiKind::from_id, &kinds), s.place("at", w, h));
            s.needs("kind");
            s.needs("at");
            m.sites.extend(kind.zip(at));
            s.done();
        }
        let kinds: Vec<&str> = Beast::ALL.iter().map(|k| k.id()).collect();
        for s in page.pages("herd", limits::HERDS) {
            let (kind, at) = (s.pick("kind", Beast::from_id, &kinds), s.place("at", w, h));
            s.needs("kind");
            s.needs("at");
            if let Some((kind, at)) = kind.zip(at) {
                let full = u32::from(kind.def().herd);
                let heads = s.whole("heads", 1, full).unwrap_or(full) as u8;
                m.herds.push(HerdSpot { kind, at, heads });
            }
            s.done();
        }
        page.done();
        desk.sign(m)
    }

    pub fn write(&self) -> String {
        let q = |s: &str| toml::Value::String(s.into()).to_string();
        let n = self.terrain.len();
        let mut out = String::with_capacity(n * 2 + 4096);
        let _ = write!(
            out,
            "# A map for Hearthmoor. docs/MODDING.md says what every letter means.\nformat = {FORMAT}\nname = {}\nauthor = {}\n\
             about = {}\nwidth = {}\nheight = {}\n",
            q(&self.name),
            q(&self.author),
            q(&self.about),
            self.w,
            self.h
        );
        let mut picture = |key: &str, letter: &dyn Fn(usize) -> u8| {
            let _ = write!(out, "\n{key} = '''\n");
            for y in 0..usize::from(self.h) {
                let row = y * usize::from(self.w);
                out.extend((row..row + usize::from(self.w)).map(|i| char::from(letter(i))));
                out.push('\n');
            }
            out.push_str("'''\n");
        };
        picture("ground", &|i| {
            let fresh = self.fresh[i] && self.terrain[i].is_water();
            (GROUND.iter().find(|g| g.1 == self.terrain[i] && g.2 == fresh)).map_or(b'~', |g| g.0)
        });
        picture("growth", &|i| {
            GROWTH.iter().find(|g| g.1 == self.feature[i]).map_or(b'.', |g| g.0)
        });
        for p in &self.starts {
            let _ = write!(out, "\n[[start]]\nat = [{}, {}]\n", p.x, p.y);
        }
        for (k, p) in &self.sites {
            let _ = write!(out, "\n[[site]]\nkind = \"{}\"\nat = [{}, {}]\n", k.id(), p.x, p.y);
        }
        for h in &self.herds {
            let (k, p) = (h.kind.id(), h.at);
            let _ = write!(
                out,
                "\n[[herd]]\nkind = \"{k}\"\nat = [{}, {}]\nheads = {}\n",
                p.x, p.y, h.heads
            );
        }
        out
    }

    /// Changes what cannot be, such as fish on dry land. For maps that came from a brush.
    pub fn tidy(&mut self) {
        for i in 0..self.terrain.len() {
            if !fits(self.feature[i], self.terrain[i]) || !GROWTH.iter().any(|g| g.1 == self.feature[i]) {
                self.feature[i] = Feature::None;
            }
            self.fresh[i] &= self.terrain[i].is_water();
        }
    }
}

/// For whoever only needs to know what a map is called and how large it is.
pub fn title(bytes: &[u8]) -> Result<MapFile, Problem> {
    MapFile::read("map.toml", bytes).map_err(|mut p| p.swap_remove(0))
}
