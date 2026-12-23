//! The tools of the map editor. Everything works on a [`MapFile`] and remembers how to undo itself. No drawing and no input in here.

use crate::{
    check::{hall_fits, near},
    limits,
    map::{HerdSpot, MapFile, fits},
};
use hm_content::{Beast, Feature, MapKind, PoiKind, Terrain};
use hm_protocol::TilePos;
use hm_sim::worldgen;

/// Steps that can be undone, and tiles that all of them may hold together.
const STEPS: usize = 300;
const TILES: usize = 3_000_000;
/// Across, in tiles.
pub const BRUSH: i32 = 15;

/// Ground to paint with. Rivers and lakes are water with fresh water in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ground {
    pub terrain: Terrain,
    pub fresh: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Ground(Ground),
    /// Something that grows or lies on the ground, as dense as `density` in percent.
    Growth(Feature, u8),
    /// A level up or down: sea, shallows, beach, lowland, hills, peaks.
    Raise,
    Lower,
    /// Everything of the same ground that hangs together, or everything of the same growth.
    Fill(Ground),
    /// From where it is pressed to where it is let go.
    River,
    Start,
    Site(PoiKind),
    Herd(Beast),
    /// Takes away growth, and whatever stands there.
    Clear,
}

impl Tool {
    /// Whether it goes on for as long as it is held down.
    pub fn paints(self) -> bool {
        matches!(
            self,
            Tool::Ground(_) | Tool::Growth(..) | Tool::Raise | Tool::Lower | Tool::Clear
        )
    }
    /// Whether the size of the brush matters.
    pub fn is_broad(self) -> bool {
        self.paints() || self == Tool::River
    }
}

/// Where else a stroke lands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Symmetry {
    #[default]
    None,
    /// Left and right are alike.
    LeftRight,
    TopBottom,
    Both,
    /// Turned by half around the middle.
    Turned,
    /// Four corners alike, each a quarter turn from the next. Only for square maps.
    Quarters,
}

impl Symmetry {
    pub const ALL: [Symmetry; 6] = [
        Symmetry::None,
        Symmetry::LeftRight,
        Symmetry::TopBottom,
        Symmetry::Both,
        Symmetry::Turned,
        Symmetry::Quarters,
    ];

    /// A tile and all the others that go with it.
    pub fn images(self, p: TilePos, w: u16, h: u16) -> Vec<TilePos> {
        let (x, y, r, b) = (p.x, p.y, w - 1 - p.x, h - 1 - p.y);
        let t = TilePos::new;
        let mut out = vec![p];
        match self {
            Symmetry::None => {}
            Symmetry::LeftRight => out.push(t(r, y)),
            Symmetry::TopBottom => out.push(t(x, b)),
            Symmetry::Both => out.extend([t(r, y), t(x, b), t(r, b)]),
            Symmetry::Turned => out.push(t(r, b)),
            Symmetry::Quarters if w == h => out.extend([t(b, x), t(r, b), t(y, r)]),
            Symmetry::Quarters => out.push(t(r, b)),
        }
        let mut seen = Vec::new();
        out.retain(|p| {
            !seen.contains(p) && {
                seen.push(*p);
                true
            }
        });
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cell {
    terrain: Terrain,
    feature: Feature,
    fresh: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Things {
    starts: Vec<TilePos>,
    sites: Vec<(PoiKind, TilePos)>,
    herds: Vec<HerdSpot>,
}

struct Step {
    tiles: Vec<(u32, Cell, Cell)>,
    things: Option<(Things, Things)>,
}

/// What a stroke in progress has done so far.
struct Stroke {
    tool: Tool,
    from: TilePos,
    last: TilePos,
    /// Tiles as they were before it, by index. Every tile is raised, lowered or sown only once in a stroke.
    before: std::collections::BTreeMap<u32, Cell>,
    things: Things,
    salt: u32,
}

/// Which tiles have changed since somebody last asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Dirt {
    #[default]
    Nothing,
    Some(Vec<TilePos>),
    All,
}

pub struct Editor {
    map: MapFile,
    pub symmetry: Symmetry,
    pub size: i32,
    pub round: bool,
    undo: Vec<Step>,
    redo: Vec<Step>,
    stroke: Option<Stroke>,
    dirt: Dirt,
    strokes: u32,
    /// Changes since it was last saved, counted so that undoing them all makes it clean again.
    at: i64,
    saved: Option<i64>,
}

/// A number for a tile that looks like chance, but is the same every time.
fn chance(x: u32, y: u32, salt: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

fn level(t: Terrain) -> u8 {
    match t {
        Terrain::DeepWater => 0,
        Terrain::Water => 1,
        Terrain::Sand => 2,
        Terrain::Hills => 4,
        Terrain::Mountain => 5,
        _ => 3,
    }
}
fn of_level(l: u8) -> Terrain {
    [
        Terrain::DeepWater,
        Terrain::Water,
        Terrain::Sand,
        Terrain::Grass,
        Terrain::Hills,
        Terrain::Mountain,
    ][usize::from(l.min(5))]
}

impl Editor {
    pub fn new(map: MapFile) -> Self {
        Self {
            map,
            symmetry: Symmetry::None,
            size: 3,
            round: true,
            undo: Vec::new(),
            redo: Vec::new(),
            stroke: None,
            dirt: Dirt::All,
            strokes: 0,
            at: 0,
            saved: Some(0),
        }
    }

    /// Grassland with a beach and the sea around it.
    pub fn blank(w: u16, h: u16) -> MapFile {
        let mut m = MapFile::sea(w, h);
        for i in 0..m.terrain.len() {
            let p = m.pos(i);
            let edge = p.x.min(p.y).min(w - 1 - p.x).min(h - 1 - p.y);
            m.terrain[i] = match edge {
                0..=2 => Terrain::DeepWater,
                3 => Terrain::Water,
                4 => Terrain::Sand,
                _ => Terrain::Grass,
            };
        }
        m
    }
    /// A world as the game would make it. Smaller ones than 128 tiles cannot be made by chance.
    pub fn random(seed: u64, w: u16, h: u16, kind: MapKind) -> MapFile {
        let w = w.clamp(worldgen::MIN_SIZE, limits::MAP_MOST);
        let h = h.clamp(worldgen::MIN_SIZE, limits::MAP_MOST);
        let mut m = MapFile::from_world(worldgen::generate_kind(seed, w, h, kind));
        m.tidy();
        m
    }

    pub fn map(&self) -> &MapFile {
        &self.map
    }
    pub fn describe(&mut self, name: String, author: String, about: String) {
        if (&self.map.name, &self.map.author, &self.map.about) != (&name, &author, &about) {
            (self.map.name, self.map.author, self.map.about) = (name, author, about);
            self.saved = None;
        }
    }
    pub fn is_saved(&self) -> bool {
        self.saved == Some(self.at)
    }
    /// There is no file of this map yet.
    pub fn is_new(&mut self) {
        self.saved = None;
    }
    pub fn has_saved(&mut self) {
        // A stroke that ended later would be a step more, and the steps would no longer agree with the file.
        self.release();
        self.saved = Some(self.at);
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    /// Where the stroke in progress began.
    pub fn began(&self) -> Option<TilePos> {
        self.stroke.as_ref().map(|s| s.from)
    }
    pub fn take_dirt(&mut self) -> Dirt {
        std::mem::take(&mut self.dirt)
    }

    // -- strokes --

    pub fn press(&mut self, tool: Tool, at: TilePos) {
        self.release();
        if at.x >= self.map.w || at.y >= self.map.h {
            return;
        }
        self.strokes += 1;
        self.stroke = Some(Stroke {
            tool,
            from: at,
            last: at,
            before: Default::default(),
            things: self.things(),
            salt: self.strokes,
        });
        self.dab(at);
    }

    /// Goes on to another tile, with everything in between.
    pub fn drag(&mut self, to: TilePos) {
        let Some(s) = &self.stroke else { return };
        if to == s.last || to.x >= self.map.w || to.y >= self.map.h {
            return;
        }
        let (last, tool) = (s.last, s.tool);
        if tool.paints() {
            for p in line(last, to) {
                self.dab(p);
            }
        }
        if let Some(s) = &mut self.stroke {
            s.last = to;
        }
    }

    /// Ends the stroke. All of it is undone at once.
    pub fn release(&mut self) {
        let Some(s) = &self.stroke else { return };
        if s.tool == Tool::River {
            let (from, to, salt) = (s.from, s.last, s.salt);
            self.river(from, to, salt);
        }
        let Some(s) = self.stroke.take() else { return };
        let now = self.things();
        let tiles: Vec<_> = (s.before.into_iter())
            .map(|(i, old)| (i, old, self.cell(i as usize)))
            .filter(|(_, old, new)| old != new)
            .collect();
        let things = (s.things != now).then_some((s.things, now));
        self.keep(Step { tiles, things });
    }

    fn keep(&mut self, s: Step) {
        if s.tiles.is_empty() && s.things.is_none() {
            return;
        }
        self.redo.clear();
        self.undo.push(s);
        self.at += 1;
        if self.saved.is_some_and(|s| s >= self.at) {
            // What was saved can no longer be reached by undoing or redoing.
            self.saved = None;
        }
        let mut sum: usize = self.undo.iter().map(|s| s.tiles.len()).sum();
        while self.undo.len() > STEPS || sum > TILES && self.undo.len() > 1 {
            sum -= self.undo.remove(0).tiles.len();
        }
    }

    pub fn undo(&mut self) -> bool {
        self.release();
        let Some(s) = self.undo.pop() else { return false };
        for (i, old, _) in &s.tiles {
            self.put(*i as usize, *old);
        }
        if let Some((old, _)) = &s.things {
            self.set_things(old.clone());
        }
        self.redo.push(s);
        self.at -= 1;
        true
    }
    pub fn redo(&mut self) -> bool {
        self.release();
        let Some(s) = self.redo.pop() else { return false };
        for (i, _, new) in &s.tiles {
            self.put(*i as usize, *new);
        }
        if let Some((_, new)) = &s.things {
            self.set_things(new.clone());
        }
        self.undo.push(s);
        self.at += 1;
        true
    }

    /// Something else altogether, which can be undone as well. The size stays the same or the past is forgotten.
    pub fn replace(&mut self, mut new: MapFile) {
        self.release();
        let old = self.things();
        (new.name, new.author, new.about) = (self.map.name.clone(), self.map.author.clone(), self.map.about.clone());
        if (new.w, new.h) != (self.map.w, self.map.h) {
            self.map = new;
            self.undo.clear();
            self.redo.clear();
            self.at += 1;
            self.saved = None;
            self.dirt = Dirt::All;
            return;
        }
        let before: Vec<Cell> = (0..self.map.terrain.len()).map(|i| self.cell(i)).collect();
        self.map = new;
        let tiles = before.into_iter().enumerate();
        let tiles: Vec<_> = tiles
            .map(|(i, c)| (i as u32, c, self.cell(i)))
            .filter(|(_, a, b)| a != b)
            .collect();
        let now = self.things();
        self.dirt = Dirt::All;
        let things = (old != now).then_some((old, now));
        self.keep(Step { tiles, things });
    }

    /// Makes the whole map as symmetrical as the brush is. The upper or left part is the model for the rest.
    pub fn mirror(&mut self) {
        if self.symmetry == Symmetry::None {
            return;
        }
        let (w, h) = (self.map.w, self.map.h);
        let mut new = self.map.clone();
        let model = |p: TilePos| {
            let all = self.symmetry.images(p, w, h);
            let first = match self.symmetry {
                Symmetry::LeftRight => all.iter().min_by_key(|q| (q.x, q.y)),
                Symmetry::Quarters => {
                    // The quarter to the left of both diagonals would be cut off slantwise, so take the upper left corner.
                    let half = |v: u16, side: u16| u32::from(v) * 2 >= u32::from(side);
                    all.iter().min_by_key(|q| (half(q.x, w), half(q.y, h), q.y, q.x))
                }
                _ => all.iter().min_by_key(|q| (q.y, q.x)),
            };
            first.copied().unwrap_or(p)
        };
        for i in 0..new.terrain.len() {
            let from = self.map.idx(model(self.map.pos(i)));
            new.terrain[i] = self.map.terrain[from];
            new.feature[i] = self.map.feature[from];
            new.fresh[i] = self.map.fresh[from];
        }
        let all = |p: TilePos| {
            if model(p) == p {
                self.symmetry.images(p, w, h)
            } else {
                Vec::new()
            }
        };
        new.starts = self
            .map
            .starts
            .iter()
            .flat_map(|p| all(*p))
            .take(limits::STARTS)
            .collect();
        let sites = self
            .map
            .sites
            .iter()
            .flat_map(|(k, p)| all(*p).into_iter().map(|q| (*k, q)));
        new.sites = sites.take(limits::SITES).collect();
        let herds = self
            .map
            .herds
            .iter()
            .flat_map(|h| all(h.at).into_iter().map(|at| HerdSpot { at, ..*h }));
        new.herds = herds.take(limits::HERDS).collect();
        self.replace(new);
    }

    // -- one dab of the brush --

    /// Tiles under the brush.
    pub fn under(&self, at: TilePos, tool: Tool) -> Vec<TilePos> {
        let n = if tool.is_broad() { self.size.clamp(1, BRUSH) } else { 1 };
        let (lo, r) = (-(n - 1) / 2, n as f32 / 2.0);
        let mid = lo as f32 + (n - 1) as f32 / 2.0;
        let mut out = Vec::new();
        for dy in lo..lo + n {
            for dx in lo..lo + n {
                let (a, b) = (dx as f32 - mid, dy as f32 - mid);
                if self.round && n > 2 && a * a + b * b > r * r + 0.3 {
                    continue;
                }
                out.extend(self.map.has(i32::from(at.x) + dx, i32::from(at.y) + dy));
            }
        }
        out
    }

    fn dab(&mut self, at: TilePos) {
        let Some(s) = &self.stroke else { return };
        let (tool, salt) = (s.tool, s.salt);
        let (w, h) = (self.map.w, self.map.h);
        match tool {
            Tool::River => {}
            Tool::Start | Tool::Site(_) | Tool::Herd(_) => self.place(tool, at),
            Tool::Fill(g) => {
                for p in self.symmetry.images(at, w, h) {
                    self.fill(p, g);
                }
            }
            _ => {
                for p in self.under(at, tool) {
                    for q in self.symmetry.images(p, w, h) {
                        self.touch(tool, q, salt, p);
                    }
                }
            }
        }
    }

    /// `like` is the tile that this one mirrors, so that chance falls the same way for both.
    fn touch(&mut self, tool: Tool, p: TilePos, salt: u32, like: TilePos) {
        let i = self.map.idx(p);
        let old = self.cell(i);
        let done = self.stroke.as_ref().is_some_and(|s| s.before.contains_key(&(i as u32)));
        let mut c = old;
        match tool {
            Tool::Ground(g) => (c.terrain, c.fresh) = (g.terrain, g.fresh),
            Tool::Growth(f, density) => {
                if done || !fits(f, c.terrain) || chance(like.x.into(), like.y.into(), salt) % 100 >= u32::from(density)
                {
                    // Remember that the dice have been thrown here.
                    self.remember(i, old);
                    return;
                }
                c.feature = f;
            }
            Tool::Raise | Tool::Lower if done => return,
            Tool::Raise => {
                let l = level(c.terrain);
                // The first step up from the lowland is hills, whatever grows on it.
                c.terrain = of_level(l + 1);
            }
            Tool::Lower => c.terrain = of_level(level(c.terrain).saturating_sub(1)),
            Tool::Clear => {
                c.feature = Feature::None;
                let before = self.things();
                self.map.starts.retain(|q| *q != p);
                self.map.sites.retain(|q| q.1 != p);
                self.map.herds.retain(|q| q.at != p);
                if before != self.things() {
                    self.spoil(p);
                }
            }
            _ => {}
        }
        if !fits(c.feature, c.terrain) {
            c.feature = Feature::None;
        }
        c.fresh &= c.terrain.is_water();
        self.remember(i, old);
        self.put(i, c);
    }

    fn fill(&mut self, at: TilePos, g: Ground) {
        let old = self.cell(self.map.idx(at));
        if (old.terrain, old.fresh) == (g.terrain, g.fresh) {
            return;
        }
        let mut todo = vec![at];
        while let Some(p) = todo.pop() {
            let i = self.map.idx(p);
            let c = self.cell(i);
            if (c.terrain, c.fresh) != (old.terrain, old.fresh) {
                continue;
            }
            self.touch(Tool::Ground(g), p, 0, p);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                todo.extend(self.map.has(i32::from(p.x) + dx, i32::from(p.y) + dy));
            }
        }
    }

    /// Fresh water along a line that cannot make up its mind.
    fn river(&mut self, from: TilePos, to: TilePos, salt: u32) {
        let (a, b) = (from.center(), to.center());
        let far = a.dist(b);
        let (w, h) = (self.map.w, self.map.h);
        let water = Tool::Ground(Ground {
            terrain: Terrain::Water,
            fresh: true,
        });
        let turn = chance(from.x.into(), to.y.into(), salt) % 628;
        let (turn, swing) = (turn as f32 / 100.0, (far / 9.0).min(5.0));
        let mut last = from;
        for k in 0..=(far.ceil() as u32).max(1) {
            let t = k as f32 / (far.ceil().max(1.0));
            // It starts and ends where it was told to.
            let calm = (t * (1.0 - t) * 4.0).min(1.0);
            let off = ((t * far / 6.0 + turn).sin() + 0.5 * (t * far / 2.9 + turn * 2.0).sin()) * swing * calm;
            let (nx, ny) = if far > 0.0 {
                ((a.y - b.y) / far, (b.x - a.x) / far)
            } else {
                (0.0, 0.0)
            };
            let x = (a.x + (b.x - a.x) * t + nx * off).clamp(0.0, f32::from(w) - 1.0);
            let y = (a.y + (b.y - a.y) * t + ny * off).clamp(0.0, f32::from(h) - 1.0);
            let p = TilePos::new(x as u16, y as u16);
            for p in line(last, p) {
                for q in self.under(p, Tool::River) {
                    for r in self.symmetry.images(q, w, h) {
                        // The sea stays the sea.
                        let c = self.cell(self.map.idx(r));
                        if !c.terrain.is_water() || c.fresh {
                            self.touch(water, r, 0, q);
                        }
                    }
                }
            }
            last = p;
        }
    }

    /// Puts something down, or takes it away again if the same thing is already there.
    fn place(&mut self, tool: Tool, at: TilePos) {
        let all = self.symmetry.images(at, self.map.w, self.map.h);
        let there = match tool {
            Tool::Start => self.map.starts.contains(&at),
            Tool::Site(k) => self.map.sites.contains(&(k, at)),
            Tool::Herd(k) => self.map.herds.iter().any(|h| h.at == at && h.kind == k),
            _ => false,
        };
        for p in all {
            self.map.sites.retain(|s| s.1 != p || matches!(tool, Tool::Herd(_)));
            self.map.herds.retain(|h| h.at != p || !matches!(tool, Tool::Herd(_)));
            self.map.starts.retain(|s| *s != p || matches!(tool, Tool::Herd(_)));
            if !there {
                match tool {
                    Tool::Start if self.map.starts.len() < limits::STARTS => self.map.starts.push(p),
                    Tool::Site(k) if self.map.sites.len() < limits::SITES => self.map.sites.push((k, p)),
                    Tool::Herd(kind) if self.map.herds.len() < limits::HERDS => {
                        let heads = kind.def().herd;
                        self.map.herds.push(HerdSpot { kind, at: p, heads });
                    }
                    _ => {}
                }
            }
            self.spoil(p);
        }
    }

    // -- the bits --

    fn things(&self) -> Things {
        Things {
            starts: self.map.starts.clone(),
            sites: self.map.sites.clone(),
            herds: self.map.herds.clone(),
        }
    }
    fn set_things(&mut self, t: Things) {
        (self.map.starts, self.map.sites, self.map.herds) = (t.starts, t.sites, t.herds);
        self.spoil(TilePos::new(0, 0));
    }
    fn cell(&self, i: usize) -> Cell {
        Cell {
            terrain: self.map.terrain[i],
            feature: self.map.feature[i],
            fresh: self.map.fresh[i],
        }
    }
    fn put(&mut self, i: usize, c: Cell) {
        if self.cell(i) != c {
            (self.map.terrain[i], self.map.feature[i], self.map.fresh[i]) = (c.terrain, c.feature, c.fresh);
            self.spoil(self.map.pos(i));
        }
    }
    fn remember(&mut self, i: usize, c: Cell) {
        if let Some(s) = &mut self.stroke {
            s.before.entry(i as u32).or_insert(c);
        }
    }
    fn spoil(&mut self, p: TilePos) {
        match &mut self.dirt {
            Dirt::Nothing => self.dirt = Dirt::Some(vec![p]),
            Dirt::Some(all) if all.len() < 20_000 => all.push(p),
            Dirt::Some(_) => self.dirt = Dirt::All,
            Dirt::All => {}
        }
    }

    /// Whether what this tool puts down makes sense here.
    pub fn suits(&self, tool: Tool, p: TilePos) -> bool {
        if p.x >= self.map.w || p.y >= self.map.h {
            return false;
        }
        let i = self.map.idx(p);
        match tool {
            Tool::Start => hall_fits(&self.map, p),
            Tool::Site(PoiKind::PirateCove) => {
                let sea = |j: usize| self.map.terrain[j].is_water() && !self.map.fresh[j];
                self.map.terrain[i].move_cost().is_some() && near(&self.map, p, 1.0, sea) > 0
            }
            Tool::Site(_) | Tool::Herd(_) => self.map.terrain[i].move_cost().is_some(),
            Tool::Growth(f, _) => self
                .under(p, tool)
                .iter()
                .any(|q| fits(f, self.map.terrain[self.map.idx(*q)])),
            _ => true,
        }
    }
}

/// Every tile from one to the other, both included.
fn line(a: TilePos, b: TilePos) -> Vec<TilePos> {
    let (x, y) = (i32::from(a.x), i32::from(a.y));
    let (dx, dy) = (i32::from(b.x) - x, i32::from(b.y) - y);
    let n = dx.abs().max(dy.abs());
    let at = |d: i32, k: i32| {
        if n == 0 {
            0
        } else {
            (d as f32 * k as f32 / n as f32).round() as i32
        }
    };
    (0..=n)
        .map(|k| TilePos::new((x + at(dx, k)) as u16, (y + at(dy, k)) as u16))
        .collect()
}
