//! What the wild looks like: water where there was a street, fire in the trees, cracked and snowed-up ground, herds, and
//! beasts with names. All of it comes from the tiles and from `Mirror::nature`; nothing here decides anything.
//!
//! Covers are drawn like the ground, as cells half a tile off whose corners are the tiles around them, so that their
//! edges are round. Droughts and snowdrifts have no tiles of their own: the server sends only where they are.

use super::{
    ambient::{draw_animal, wander},
    art::{Animal, Art, Sprite},
    batch::{Quad, Tint, flag},
    comfort,
    effects::Noise,
    scene::{Ctx, Layers, T, smoke, tile_px},
    stage::Quality,
    util::{hash, hashf, ramp},
};
use crate::mirror::Mirror;
use godot::builtin::{Rect2, Vector2};
use hm_content::*;
use hm_protocol::*;

/// Cells by mask of covered corners (NW=1 NE=2 SW=4 SE=8); the full one comes in four kinds.
type Cells = [Vec<Sprite>; 16];

pub struct WildArt {
    flood: Cells,
    silt: Cells,
    ash: Cells,
    drift: Cells,
    cracks: Vec<Sprite>,
    flames: [Option<Sprite>; 2],
    locust: Option<Sprite>,
    shade: Option<Sprite>,
    flotsam: Vec<Sprite>,
    glow: Option<Sprite>,
    /// By [`Beast`].
    beasts: Vec<Option<Animal>>,
    /// By [`Legend`], with the tracks they leave.
    legends: Vec<(Option<Animal>, Option<Sprite>)>,
}

impl WildArt {
    pub fn load(art: &Art) -> Self {
        let cells = |name: &str| -> Cells {
            std::array::from_fn(|m| {
                (0..4)
                    .filter_map(|v| art.get(&format!("cover/{name}/{m}/{v}")))
                    .collect()
            })
        };
        let animal = |name: &str| {
            let get = |a: &str| art.get(&format!("u/{name}/{a}"));
            let east = get("walk/e")?;
            Some(Animal {
                idle: get("idle").unwrap_or(east),
                walk: ["s", "e", "n"].map(|d| get(&format!("walk/{d}")).unwrap_or(east)),
            })
        };
        let beast = |b: &Beast| match b {
            Beast::Deer => animal("deer"),
            Beast::Boar => animal("boar"),
            Beast::Wolves => animal("wolf"),
            Beast::Bears => animal("bear"),
            Beast::Beavers => animal("beaver"),
        };
        let some = |ids: std::ops::Range<i32>, name: &str| -> Vec<Sprite> {
            ids.filter_map(|v| art.get(&format!("{name}/{v}"))).collect()
        };
        Self {
            flood: cells("flood"),
            silt: cells("silt"),
            ash: cells("ash"),
            drift: cells("drift"),
            cracks: some(0..4, "cover/cracks"),
            flames: ["tree", "low"].map(|k| art.get(&format!("wild/flames/{k}"))),
            locust: art.get("wild/locust"),
            shade: art.get("wild/swarm_shade"),
            flotsam: some(0..3, "wild/flotsam"),
            glow: art.get("fx/glow"),
            beasts: Beast::ALL.iter().map(beast).collect(),
            legends: (Legend::ALL.iter())
                .map(|l| (animal(l.id()), art.get(&format!("wild/prints/{}", l.id()))))
                .collect(),
        }
    }
}

/// When the present stage of a danger ends, by our own clock. The server says so only every few seconds.
#[derive(Clone, Copy)]
struct Swell {
    id: u32,
    stage: HazardStage,
    left: u32,
    until: f64,
}

/// Seconds in which cracks and drifts spread, and in which they go again.
const SPREAD: f32 = 16.0;
const FADE: f32 = 25.0;

pub struct Wild {
    art: WildArt,
    /// The tick of the world, running on between two updates.
    clock: f64,
    heard: u64,
    swells: Vec<Swell>,
    /// Until crackling, wind and howls may be heard again.
    crackle: f32,
    rush: f32,
    howl: f32,
    /// Earthquakes already felt.
    shaken: u32,
}

/// Smooth noise over tiles, 0..1.
fn drifts(x: i32, y: i32, period: i32) -> f32 {
    let (cx, cy) = (x.div_euclid(period), y.div_euclid(period));
    let f = |v: i32| {
        let t = v.rem_euclid(period) as f32 / period as f32;
        t * t * (3.0 - 2.0 * t)
    };
    let (tx, ty) = (f(x), f(y));
    let h = |dx: i32, dy: i32| hashf(cx + dx, cy + dy, 131);
    let (a, b) = (h(0, 0) + (h(1, 0) - h(0, 0)) * tx, h(0, 1) + (h(1, 1) - h(0, 1)) * tx);
    a + (b - a) * ty
}

impl Wild {
    pub fn new(art: &Art) -> Self {
        Self {
            art: WildArt::load(art),
            clock: 0.0,
            heard: 0,
            swells: Vec::new(),
            crackle: 0.0,
            rush: 0.0,
            howl: 8.0,
            shaken: 0,
        }
    }

    /// The tick of the world, running on smoothly between two updates.
    pub fn clock(&self) -> f64 {
        self.clock
    }

    pub fn clear(&mut self) {
        (self.clock, self.heard, self.shaken) = (0.0, 0, 0);
        self.swells.clear();
    }

    /// Runs the clock and the swells. Returns where the ground shakes, and how hard.
    pub fn update(&mut self, m: &Mirror, dt: f32) -> Option<(Vector2, f32)> {
        let w = &m.world;
        self.clock += f64::from(dt) * f64::from(TICKS_PER_SECOND) * f64::from(w.pace());
        if w.tick != self.heard {
            self.heard = w.tick;
            let off = w.tick as f64 - self.clock;
            // Small differences are made up for little by little.
            self.clock += if off.abs() > 25.0 { off } else { off * 0.25 };
        }
        let list = &m.nature.hazards;
        self.swells.retain(|s| list.iter().any(|h| h.id == s.id));
        for h in list {
            let until = self.clock + f64::from(h.ticks_left);
            let new = Swell {
                id: h.id,
                stage: h.stage,
                left: h.ticks_left,
                until,
            };
            match self.swells.iter_mut().find(|s| s.id == h.id) {
                Some(s) if (s.stage, s.left) != (h.stage, h.ticks_left) => *s = new,
                Some(_) => {}
                None => self.swells.push(new),
            }
        }
        let quake = list
            .iter()
            .find(|h| h.kind == Hazard::Quake && h.stage == HazardStage::Raging);
        let quake = quake.filter(|h| h.id != self.shaken)?;
        self.shaken = quake.id;
        Some((tile_px(quake.at), 2.2))
    }

    /// How far a danger without tiles of its own has got, 0..1.
    fn level(&self, h: &HazardView) -> f32 {
        let Some(s) = self.swells.iter().find(|s| s.id == h.id) else {
            return 0.0;
        };
        let left = (s.until - self.clock) as f32 / TICKS_PER_SECOND as f32;
        match h.stage {
            HazardStage::Omen => 0.0,
            HazardStage::Raging => ((h.kind.def().lasts as f32 - left) / SPREAD).clamp(0.0, 1.0),
            HazardStage::Aftermath => 1.0 - ((AFTERMATH_SECS as f32 - left) / FADE).clamp(0.0, 1.0),
        }
    }

    /// Fire, wind and wolves, now and then, if they are near enough to be heard.
    pub fn listen(&mut self, m: &Mirror, view: Rect2, dt: f32, sounds: &mut Vec<Noise>) {
        if m.world.speed == 0 {
            return;
        }
        self.crackle -= dt;
        self.rush -= dt;
        self.howl -= dt;
        let near = view.grow(6.0 * T);
        for h in &m.nature.hazards {
            let at = tile_px(h.at);
            let reach = view.grow(h.radius * T);
            if h.stage != HazardStage::Raging || !reach.contains_point(at) {
                continue;
            }
            match h.kind {
                Hazard::Wildfire if self.crackle <= 0.0 => {
                    self.crackle = 1.7;
                    sounds.push(("fire", near.support(at)));
                }
                Hazard::Flood if self.rush <= 0.0 => {
                    self.rush = 5.5;
                    sounds.push(("flood_rush", near.support(at)));
                }
                Hazard::Blizzard | Hazard::Gale if self.rush <= 0.0 => {
                    self.rush = 6.5;
                    sounds.push(("wild_wind", near.support(at)));
                }
                Hazard::Locusts if self.rush <= 0.0 => {
                    self.rush = 3.2;
                    sounds.push(("locust_hum", near.support(at)));
                }
                _ => {}
            }
        }
        if self.howl <= 0.0 {
            self.howl = 11.0;
            let pack = m.nature.herds.iter().find(|h| h.kind == Beast::Wolves && h.bold);
            let pale = (m.nature.legends.iter())
                .find(|l| l.legend == Legend::PaleWinter && l.fate != LegendFate::Hunted)
                .and_then(|l| l.walk);
            if let Some(w) = pack.map(|h| h.walk).or(pale) {
                let p = w.pos(self.clock);
                let at = Vector2::new(p.x, p.y) * T;
                if near.contains_point(at) {
                    self.howl = 26.0;
                    sounds.push(("wolf_howl", at));
                }
            }
        }
    }

    /// Everything that lies on the ground. Goes first, under flowers and shadows.
    pub fn draw_ground(&self, c: &Ctx, l: &mut Layers) {
        let _span = super::perf::span("view.wild");
        let (x0, y0, x1, y1) = c.tiles();
        let cover = |x: i32, y: i32| {
            if x < 0 || y < 0 {
                return Cover::None;
            }
            (c.m.tile(TilePos::new(x as u16, y as u16))).map_or(Cover::None, |t| t.cover)
        };
        let dry: Vec<(&HazardView, f32)> = self.regions(c, Hazard::Drought);
        let snow: Vec<(&HazardView, f32)> = self.regions(c, Hazard::Blizzard);
        // Corners of this row and of the one above, so that every tile is looked up once.
        let w = (x1 - x0 + 2).max(0) as usize;
        let mut above: Vec<Cover> = (0..w).map(|i| cover(x0 - 1 + i as i32, y0 - 1)).collect();
        let deep = |x: i32, y: i32| {
            let p = Pos::new(x as f32 + 0.5, y as f32 + 0.5);
            let depth = (snow.iter())
                .filter(|(h, _)| hazard_reaches(h.at, h.radius, p))
                .map(|(_, v)| *v)
                .fold(0.0, f32::max);
            depth > 0.0 && drifts(x, y, 3) < depth * 0.62 && {
                let t = c.m.tile(TilePos::new(x.max(0) as u16, y.max(0) as u16));
                t.is_some_and(|t| !t.terrain.is_water() && t.cover != Cover::Flood)
            }
        };
        for y in y0..=y1 {
            let row: Vec<Cover> = (0..w).map(|i| cover(x0 - 1 + i as i32, y)).collect();
            for x in x0..=x1 {
                let i = (x - x0) as usize;
                if i + 1 >= w {
                    break;
                }
                let four = [above[i], above[i + 1], row[i], row[i + 1]];
                let h = hash(x, y, 132) as usize;
                let at = Vector2::new(x as f32 * T - 8.0, y as f32 * T - 8.0);
                if four != [Cover::None; 4] {
                    for (kind, cells, still) in [
                        (Cover::Silt, &self.art.silt, true),
                        (Cover::Ash, &self.art.ash, true),
                        (Cover::Flood, &self.art.flood, false),
                    ] {
                        let is = |k: Cover| k == kind || kind == Cover::Ash && k == Cover::Fire;
                        let mask = (0..4).fold(0, |m, k| m | usize::from(is(four[k])) << k);
                        if let Some(s) = cells[mask].get(h % cells[mask].len().max(1)) {
                            let s = if still {
                                *s
                            } else {
                                s.at(c.t + (x + y * 3) as f32 * 0.21)
                            };
                            l.flat.push(Quad::new(s, at.x, at.y));
                        }
                    }
                }
                if !snow.is_empty() {
                    let mask = usize::from(deep(x - 1, y - 1))
                        | usize::from(deep(x, y - 1)) << 1
                        | usize::from(deep(x - 1, y)) << 2
                        | usize::from(deep(x, y)) << 3;
                    if let Some(s) = self.art.drift[mask].get(h % self.art.drift[mask].len().max(1)) {
                        l.flat.push(Quad::new(*s, at.x, at.y));
                    }
                }
                if !dry.is_empty() && x < x1 && y < y1 {
                    self.crack(c, l, &dry, x, y, h);
                }
            }
            above = row;
        }
        self.draw_tracks(c, l);
    }

    fn regions<'a>(&self, c: &Ctx<'a>, kind: Hazard) -> Vec<(&'a HazardView, f32)> {
        (c.m.nature.hazards.iter())
            .filter(|h| h.kind == kind)
            .map(|h| (h, self.level(h)))
            .filter(|(h, v)| *v > 0.01 && c.view.grow(h.radius * T).contains_point(tile_px(h.at)))
            .collect()
    }

    fn crack(&self, c: &Ctx, l: &mut Layers, dry: &[(&HazardView, f32)], x: i32, y: i32, h: usize) {
        let p = TilePos::new(x as u16, y as u16);
        let Some(t) = c.m.tile(p) else { return };
        let parched = matches!(
            t.terrain,
            Terrain::Grass | Terrain::Meadow | Terrain::Savanna | Terrain::Hills | Terrain::Marsh
        );
        if !parched || t.road || c.ground.building_on(x, y).is_some() || self.art.cracks.is_empty() {
            return;
        }
        let worst = (dry.iter())
            .filter(|(z, _)| hazard_reaches(z.at, z.radius, p.center()))
            .map(|(z, v)| v * (1.0 - ramp(z.radius * 0.7, z.radius, z.at.center().dist(p.center())) * 0.7))
            .fold(0.0, f32::max);
        // The middle of a field goes first.
        let shown = ramp(drifts(x, y, 4) * 0.6, drifts(x, y, 4) * 0.6 + 0.4, worst);
        if shown > 0.02 {
            let s = self.art.cracks[h % self.art.cracks.len()];
            l.flat.push(Quad::new(s, x as f32 * T, y as f32 * T).alpha(shown));
        }
    }

    /// Prints of legendary beasts, the freshest darkest.
    fn draw_tracks(&self, c: &Ctx, l: &mut Layers) {
        for t in &c.m.nature.legends {
            let Some(s) = self.art.legends[t.legend.index()].1 else {
                continue;
            };
            let n = t.trail.len();
            for (k, pair) in t.trail.windows(2).enumerate() {
                let (a, b) = (pair[0].center(), pair[1].center());
                let (from, step) = (Vector2::new(a.x, a.y) * T, Vector2::new(b.x - a.x, b.y - a.y) * T);
                let far = step.length();
                if far < 1.0 || far > 14.0 * T || !c.view.grow(2.0 * T).contains_point(from) {
                    continue;
                }
                let age = (k + 1) as f32 / n as f32;
                let steps = (far / 11.0) as i32;
                let turn = if step.x.abs() > step.y.abs() {
                    0.0
                } else {
                    std::f32::consts::FRAC_PI_2
                };
                for i in 0..steps {
                    let p = from + step * (i as f32 / steps as f32);
                    let mut q = Quad::new(s, p.x.round(), p.y.round()).alpha(0.35 + 0.65 * age);
                    q.rot = turn;
                    l.flat.push(q);
                }
            }
        }
    }

    /// Everything that stands, burns, flies or walks.
    pub fn draw(&self, c: &Ctx, l: &mut Layers) {
        let _span = super::perf::span("view.wild");
        self.draw_fires(c, l);
        self.draw_water_lines(c, l);
        self.draw_herds(c, l);
        self.draw_locusts(c, l);
        if c.quality > Quality::Low {
            self.draw_air(c, l);
        }
        self.draw_legends(c, l);
        self.draw_omens(c, l);
    }

    fn draw_fires(&self, c: &Ctx, l: &mut Layers) {
        // Woods far away may burn without us having been told why, so it is the tiles that count.
        let (x0, y0, x1, y1) = c.tiles();
        let calm = comfort::reduced_flashing();
        let wind = c.m.nature.wind;
        let lean = Vector2::new(wind.cos(), wind.sin());
        for y in y0..y1 {
            for x in x0..x1 {
                let p = TilePos::new(x as u16, y as u16);
                let Some(t) = c.m.tile(p).filter(|t| t.cover == Cover::Fire) else {
                    continue;
                };
                // Out of sight it is only a memory, and lies there as ash.
                if c.m.sight_at(p) != Sight::Visible {
                    continue;
                }
                let seed = hashf(x, y, 133);
                let foot = tile_px(p) + Vector2::new(8.0, 14.0);
                let tall = t.feature.is_tree();
                if let Some(s) = self.art.flames[usize::from(!tall)] {
                    // Slowly enough to be a glow rather than a flicker, for those who asked for that.
                    let beat = if calm { 0.12 } else { 1.0 };
                    let s = s.at((c.t + seed * 4.0) * beat);
                    l.sorted
                        .push_at(foot.y + 0.5, Quad::new(s, foot.x, foot.y).flags(flag::UNLIT));
                }
                if let Some(g) = self.art.glow {
                    let pulse = if calm {
                        0.6
                    } else {
                        0.55 + 0.12 * (c.t * 5.0 + seed * 20.0).sin()
                    };
                    let dark = 0.35 + 0.65 * c.sky.night;
                    l.flat.push(
                        Quad::new(g, foot.x, foot.y - 4.0)
                            .flags(flag::UNLIT)
                            .alpha(pulse * dark),
                    );
                    // Trees in front catch the light as well.
                    if c.quality == Quality::High && (x * 2 + y) % 5 == 0 {
                        let q = Quad::new(g, foot.x, foot.y - 16.0).scale(2.0, 2.0);
                        l.over
                            .push(q.flags(flag::UNLIT).alpha(pulse * (0.25 + 0.5 * c.sky.night)));
                    }
                }
                if c.quality == Quality::High || (x + y) % 3 == 0 {
                    let top = foot - Vector2::new(0.0, if tall { 24.0 } else { 10.0 });
                    plume(c, l, top, lean, seed);
                }
                if c.quality > Quality::Low && !calm {
                    ember(c, l, foot, lean, seed);
                }
            }
        }
    }

    /// Buildings stand in the water, not on it.
    fn draw_water_lines(&self, c: &Ctx, l: &mut Layers) {
        let wet = |h: &HazardView| h.kind == Hazard::Flood && h.stage != HazardStage::Omen;
        if !c.m.nature.hazards.iter().any(wet) || self.art.flood[15].is_empty() {
            return;
        }
        let near = c.view.grow(4.0 * T);
        for b in c.m.buildings.values().filter(|b| near.contains_point(tile_px(b.at))) {
            let size = b.kind.def().size as u16;
            let y = b.at.y + size - 1;
            for x in b.at.x..b.at.x + size {
                if c.m.tile(TilePos::new(x, y)).is_none_or(|t| t.cover != Cover::Flood) {
                    continue;
                }
                let h = hash(i32::from(x), i32::from(y), 132) as usize;
                let full = &self.art.flood[15];
                let s = full[h % full.len()].at(c.t + f32::from(x + y * 3) * 0.21).bottom(5);
                let at = tile_px(TilePos::new(x, y));
                let bob = comfort::sway((c.t * 1.6 + f32::from(x)).sin() * 0.7).round();
                let depth = super::scene::depth_of(b.kind, b.at) + 0.7;
                l.sorted.push_at(depth, Quad::new(s, at.x, at.y + bob));
            }
        }
        // A bench, a barrel, somebody's plank.
        let (x0, y0, x1, y1) = c.tiles();
        for y in y0..y1 {
            for x in x0..x1 {
                let h = hash(x, y, 134);
                if !h.is_multiple_of(23) || self.art.flotsam.is_empty() || c.ground.building_on(x, y).is_some() {
                    continue;
                }
                let p = TilePos::new(x as u16, y as u16);
                if c.m.tile(p).is_some_and(|t| t.cover == Cover::Flood) {
                    let s = self.art.flotsam[(h >> 8) as usize % self.art.flotsam.len()];
                    let t = c.t * 0.5 + (h >> 4 & 15) as f32;
                    let at = tile_px(p)
                        + Vector2::new(8.0 + comfort::sway(t.sin() * 3.0), 8.0 + comfort::sway((t * 1.3).cos()));
                    l.flat.push(Quad::new(s, at.x.round(), at.y.round()));
                }
            }
        }
    }

    fn draw_herds(&self, c: &Ctx, l: &mut Layers) {
        for h in &c.m.nature.herds {
            // Wolves that are after the sheep are more than decoration.
            if c.quality == Quality::Low && !h.bold {
                continue;
            }
            let Some(a) = &self.art.beasts[h.kind.index()] else {
                continue;
            };
            let p = h.walk.pos(self.clock);
            let mid = Vector2::new(p.x, p.y) * T;
            if !c.view.grow(5.0 * T).contains_point(mid) {
                continue;
            }
            let part = h.walk.part(self.clock);
            let way = Vector2::new(
                f32::from(h.walk.to.x) - f32::from(h.walk.from.x),
                f32::from(h.walk.to.y) - f32::from(h.walk.from.y),
            );
            let going = part < 1.0 && way.length() > 0.5;
            let wide = match h.kind {
                Beast::Deer => 30.0,
                Beast::Boar | Beast::Wolves => 20.0,
                Beast::Bears | Beast::Beavers => 13.0,
            };
            // Fewer of them on the map than in the books.
            let n = i32::from(h.heads).min(if c.quality == Quality::High { 9 } else { 4 });
            for i in 0..n {
                let seed = (h.id as i32 * 31 + i * 7) & 0xffff;
                let (off, step) = wander(
                    seed,
                    c.t,
                    Vector2::new(wide, wide * 0.6),
                    6.0 + hashf(seed, 1, 135) * 4.0,
                );
                let at = mid + off;
                let tile = Pos::new((at.x / T).max(0.0), (at.y / T).max(0.0)).tile();
                let dry = c.m.tile(tile).is_some_and(|t| t.terrain.move_cost().is_some());
                if !dry
                    || c.m.sight_at(tile) != Sight::Visible
                    || c.ground.building_on(tile.x.into(), tile.y.into()).is_some()
                {
                    continue;
                }
                draw_animal(c, l, a, at, if going { Some(way) } else { step }, seed, 0.0);
                // Eyes in the dark.
                if h.kind == Beast::Wolves && c.sky.night > 0.5 && i % 2 == 0 {
                    let px = c.art.shapes.px;
                    let (x, y) = (at.x.round() + 4.0, at.y.round() - 7.0);
                    let q = Quad::rect(px, x, y, 1.0, 1.0, Tint::Select).alpha(c.sky.night * 0.9);
                    l.sorted.push_at(at.y + 0.2, q);
                }
            }
        }
    }

    fn draw_legends(&self, c: &Ctx, l: &mut Layers) {
        for t in &c.m.nature.legends {
            let (Some(a), Some(w)) = (&self.art.legends[t.legend.index()].0, t.walk) else {
                continue;
            };
            let p = w.pos(self.clock);
            let at = Vector2::new(p.x, p.y) * T;
            if !c.view.grow(4.0 * T).contains_point(at) {
                continue;
            }
            let way = Vector2::new(
                f32::from(w.to.x) - f32::from(w.from.x),
                f32::from(w.to.y) - f32::from(w.from.y),
            );
            let going = w.part(self.clock) < 1.0 && way.length() > 0.5;
            let s = if going { a.walk[1] } else { a.idle };
            let (x, y) = (c.cam.snap(at.x), c.cam.snap(at.y));
            let afloat = t.legend == Legend::AuntieFathom;
            if !afloat {
                l.flat.push(
                    Quad::new(c.art.shapes.shadow[2], x, y)
                        .flags(flag::SOLID)
                        .tint(Tint::Shadow),
                );
            }
            let q = Quad::new(s.at(c.t), x, y).flip(way.x < 0.0);
            l.sorted.push_at(at.y, q);
            // Something this size cannot quite hide behind trees.
            let (cx, cy) = ((at.x / T) as i32, (at.y / T) as i32);
            let hidden = (0..3).any(|dy| {
                (-1..=1).any(|dx| {
                    let p = TilePos::new((cx + dx).max(0) as u16, (cy + dy).max(0) as u16);
                    c.m.tile(p).is_some_and(|t| t.feature.is_tree())
                })
            });
            if hidden {
                let shines = t.legend == Legend::LanternStag && c.sky.lamps > 0.05;
                l.over.push(if shines { q.flags(flag::UNLIT) } else { q }.alpha(0.55));
            }
            if matches!(t.legend, Legend::LanternStag | Legend::PaleWinter) && c.sky.lamps > 0.05 {
                // He brings his own light; she is seen by the snow.
                l.sorted
                    .push_at(at.y + 0.1, q.flags(flag::UNLIT).alpha(0.8 * c.sky.lamps));
                if let Some(g) = self.art.glow.filter(|_| t.legend == Legend::LanternStag) {
                    let q = Quad::new(g, x, y - 8.0).flags(flag::UNLIT);
                    l.flat.push(q.alpha(0.9 * c.sky.lamps));
                    l.over.push(q.scale(1.5, 1.5).alpha(0.3 * c.sky.lamps));
                }
            }
            if !comfort::reduced_motion() {
                let tw = (c.t * 0.45 + t.legend.index() as f32 * 0.3).fract();
                if tw < 0.35 {
                    let q = Quad::new(
                        c.art.fx.sparkle.once(tw / 0.35),
                        x + 9.0 - tw * 30.0,
                        y - 20.0 - tw * 8.0,
                    );
                    l.over.push(q.flags(flag::UNLIT));
                }
            }
        }
    }

    /// Locusts, and dust over dry land.
    /// A swarm has no ground of its own, so it shows at every quality, if thinner.
    fn draw_locusts(&self, c: &Ctx, l: &mut Layers) {
        let share = air_share(c.quality);
        for (h, v) in self.regions(c, Hazard::Locusts) {
            let mid = tile_px(h.at) + Vector2::ONE * 8.0;
            let r = h.radius * T * 0.8;
            // They know where the food is.
            let mut fields: Vec<&BuildingView> = (c.m.buildings.values())
                .filter(|b| super::scene::is_field(b.kind) && hazard_reaches(h.at, h.radius, b.at.center()))
                .collect();
            fields.sort_by_key(|b| b.id);
            for k in 0..8 {
                // Clouds of them, each on its own round, from one field to the next.
                let a = c.t * (0.12 + 0.05 * hashf(k, h.id as i32, 136)) + k as f32 * 0.9;
                let far = r * (0.25 + 0.65 * hashf(k, 1, 136));
                let stray = Vector2::new((a * 1.3).cos(), a.sin() * 0.8);
                let cloud = if fields.is_empty() || k % 4 == 3 {
                    mid + stray * far
                } else {
                    let leg = c.t / 11.0 + k as f32 * 0.37;
                    let stop = |n: i32| {
                        let b = fields[hash(n, k, 144) as usize % fields.len()];
                        tile_px(b.at) + Vector2::ONE * 1.5 * T
                    };
                    let (from, to) = (stop(leg.floor() as i32), stop(leg.floor() as i32 + 1));
                    from.lerp(to, ramp(0.7, 1.0, leg.fract())) + stray * 12.0
                };
                if let Some(s) = self.art.shade {
                    l.flat
                        .push(Quad::new(s, cloud.x.round(), cloud.y.round() + 14.0).alpha(v * 0.9));
                }
                let Some(s) = self.art.locust else { continue };
                for i in 0..(85.0 * share * v) as i32 {
                    let seed = hash(i, k, 137) as i32 & 0xffff;
                    let b = c.t * (1.4 + hashf(seed, 0, 138)) + seed as f32;
                    let o = Vector2::new(hashf(seed, 1, 138) - 0.5, hashf(seed, 2, 138) - 0.5);
                    let p = cloud + o * Vector2::new(58.0, 30.0) + Vector2::new(b.cos() * 5.0, (b * 1.7).sin() * 4.0);
                    let q = Quad::new(s.at(c.t + hashf(seed, 3, 138)), p.x.round(), p.y.round() - 9.0);
                    l.over.push(q.flip(a.sin() > 0.0));
                }
            }
        }
    }

    /// Dust and spray.
    fn draw_air(&self, c: &Ctx, l: &mut Layers) {
        let share = air_share(c.quality);
        for (h, v) in self.regions(c, Hazard::Drought) {
            let n = (c.view.size.x * c.view.size.y / 9000.0 * share * v) as i32;
            let wind = Vector2::new(c.m.nature.wind.cos(), c.m.nature.wind.sin()) * 17.0;
            for i in 0..n.min(60) {
                let life = c.t * 0.16 + hashf(i, 0, 139);
                let (lap, f) = (life.floor() as i32, life.fract());
                let p = Vector2::new(
                    c.view.position.x + hashf(i, lap, 140) * c.view.size.x,
                    c.view.position.y + hashf(i, lap, 141) * c.view.size.y,
                ) + wind * f * 4.0;
                let tile = Pos::new((p.x / T).max(0.0), (p.y / T).max(0.0));
                if hazard_reaches(h.at, h.radius, tile) && c.m.tile(tile.tile()).is_some_and(|t| !t.terrain.is_water())
                {
                    let q = Quad::new(c.art.fx.dust.once(f), p.x.round(), p.y.round());
                    l.over
                        .push(q.alpha(0.4 * ramp(0.0, 0.2, f) * (1.0 - ramp(0.6, 1.0, f))));
                }
            }
        }
        // Spray over the shore in a great storm.
        for (h, v) in self.regions(c, Hazard::Gale) {
            let (x0, y0, x1, y1) = c.tiles();
            for y in y0..y1 {
                for x in x0..x1 {
                    let k = hash(x, y, 142);
                    if !k.is_multiple_of(5) {
                        continue;
                    }
                    let p = TilePos::new(x as u16, y as u16);
                    let water = |t: Tile| t.terrain.is_water();
                    if !c.m.tile(p).is_some_and(water) || !hazard_reaches(h.at, h.radius, p.center()) {
                        continue;
                    }
                    let beat = c.t * 0.55 + (k >> 8 & 255) as f32 / 40.0;
                    let f = beat.fract();
                    if f < 0.45 {
                        let coast = c.m.tile(TilePos::new(p.x, p.y + 1)).is_some_and(|t| !water(t));
                        let size = if coast { 1.4 } else { 0.8 };
                        let at = tile_px(p) + Vector2::new(8.0 + f * 9.0, 10.0);
                        let q = Quad::new(c.art.fx.splash.once(f / 0.45), at.x.round(), at.y.round());
                        l.flat.push(q.scale(size, size).alpha(0.85 * v));
                    }
                }
            }
        }
    }

    /// The first signs, for those who look at the land and not at the news.
    fn draw_omens(&self, c: &Ctx, l: &mut Layers) {
        for h in c.m.nature.hazards.iter().filter(|h| h.stage == HazardStage::Omen) {
            let at = tile_px(h.at) + Vector2::ONE * 8.0;
            if !c.view.grow(3.0 * T).contains_point(at) {
                continue;
            }
            match h.kind {
                Hazard::Wildfire => smoke(c, l, at, at.y + 6.0, 3, 0.4, Tint::Soot, 0.5),
                Hazard::Quake => {
                    let f = (c.t * 0.7).fract();
                    let q = Quad::new(c.art.fx.dust.once(f), at.x, at.y).alpha(0.6 * (1.0 - f));
                    l.flat.push(q);
                }
                _ => {}
            }
        }
    }
}

/// Smoke that goes where the wind goes: black at first, then paler as it climbs, so that it shows against dark woods
/// and light fields alike.
/// How much of what is in the air is drawn.
fn air_share(q: Quality) -> f32 {
    let share = match q {
        Quality::High => 1.0,
        Quality::Medium => 0.45,
        Quality::Low => 0.2,
    };
    share * if comfort::reduced_motion() { 0.4 } else { 1.0 }
}

fn plume(c: &Ctx, l: &mut Layers, from: Vector2, lean: Vector2, seed: f32) {
    for i in 0..4 {
        let age = c.t * 0.26 + seed * 9.0 + i as f32 / 4.0;
        let a = age.fract();
        let drift = lean * (a * a * 70.0);
        let p = from + Vector2::new(drift.x + (a * 6.0 + seed * 30.0).sin() * 3.0, drift.y * 0.4 - a * 62.0);
        let fade = ramp(0.0, 0.12, a) * (1.0 - ramp(0.45, 1.0, a));
        let size = 1.3 + a * 2.3;
        let tint = if a < 0.42 { Tint::Soot } else { Tint::Neutral };
        let thick = if a < 0.42 { 0.8 } else { 0.5 };
        let q = Quad::new(c.art.fx.smoke.once(a * 0.55), p.x.round(), p.y.round());
        l.over.push(q.tint(tint).scale(size, size).alpha(thick * fade));
    }
}

fn ember(c: &Ctx, l: &mut Layers, foot: Vector2, lean: Vector2, seed: f32) {
    let age = c.t * 0.8 + seed * 11.0;
    let (lap, a) = (age.floor() as i32, age.fract());
    if hashf(lap, (seed * 999.0) as i32, 143) > 0.55 {
        return;
    }
    let p = foot
        + Vector2::new(
            lean.x * a * 22.0 + (a * 9.0).sin() * 3.0,
            lean.y * a * 9.0 - 14.0 - a * 26.0,
        );
    let tint = if a < 0.5 { Tint::Select } else { Tint::Warn };
    l.over
        .push(Quad::rect(c.art.shapes.px, p.x.round(), p.y.round(), 1.0, 1.0, tint).alpha(1.0 - a));
}

/// The nearest point of a rectangle, so that something just outside the view is heard from its edge.
trait Nearest {
    fn support(&self, p: Vector2) -> Vector2;
}
impl Nearest for Rect2 {
    fn support(&self, p: Vector2) -> Vector2 {
        Vector2::new(
            p.x.clamp(self.position.x, self.end().x),
            p.y.clamp(self.position.y, self.end().y),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drifts_are_smooth() {
        for x in -20..20 {
            for y in -20..20 {
                let v = drifts(x, y, 4);
                assert!((0.0..=1.0).contains(&v));
                assert!((v - drifts(x + 1, y, 4)).abs() < 0.5);
            }
        }
    }
}
