//! Map generation: a pure function from seed and size to terrain, features, points of interest and starting sites.
//!
//! The passes run from large to small: continent, relief, lakes, rivers, climate, beaches, smoothing, plants,
//! deposits, starting sites, points of interest. Every pass that could leave stray tiles is followed by a cleanup,
//! because the renderer blends terrain corners and single tiles look like noise.

use hm_content::{Feature, MapKind, PoiKind, Terrain};
use hm_protocol::TilePos;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Smallest supported side of a map.
pub const MIN_SIZE: u16 = 128;
/// Minimum distance between two starting sites, in tiles.
pub const START_SPACING: f32 = 28.0;
/// Fewest steps of open sea between an island made on purpose and any other land.
const CHANNEL: u16 = 8;
/// Starting sites have every basic resource within this many tiles.
pub const START_REACH: i32 = 11;

#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub w: u16,
    pub h: u16,
    /// Row-major.
    pub terrain: Vec<Terrain>,
    pub feature: Vec<Feature>,
    /// Rivers and lakes.
    pub fresh: Vec<bool>,
    pub pois: Vec<(PoiKind, TilePos)>,
    /// Centres of clear 3x3 sites, best first.
    pub starts: Vec<TilePos>,
}

/// Generates a map. Sizes below [`MIN_SIZE`] are raised to it.
pub fn generate(seed: u64, w: u16, h: u16) -> Map {
    generate_kind(seed, w, h, MapKind::Continent)
}

/// The same with another lie of the land.
pub fn generate_kind(seed: u64, w: u16, h: u16, kind: MapKind) -> Map {
    Gen::new(seed, w.max(MIN_SIZE), h.max(MIN_SIZE), kind).run()
}

// ---------------------------------------------------------------------------------------------------------------------
// Randomness and noise

fn mix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.0)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.below((hi - lo + 1).max(1) as usize) as i32
    }
}

/// Gradient noise, roughly -1..1.
fn noise(seed: u64, x: f32, y: f32) -> f32 {
    const G: [(f32, f32); 8] = [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (0.707, 0.707),
        (-0.707, 0.707),
        (0.707, -0.707),
        (-0.707, -0.707),
    ];
    let (fx, fy) = (x.floor(), y.floor());
    let (dx, dy) = (x - fx, y - fy);
    let (ix, iy) = (fx as i64 as u64, fy as i64 as u64);
    let g = |ox: u64, oy: u64| {
        let key = ix
            .wrapping_add(ox)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            .wrapping_add(iy.wrapping_add(oy).wrapping_mul(0xc2b2_ae3d_27d4_eb4f));
        let (gx, gy) = G[(mix(key ^ seed) >> 61) as usize];
        gx * (dx - ox as f32) + gy * (dy - oy as f32)
    };
    let fade = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (fade(dx), fade(dy));
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * u;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * u;
    (a + (b - a) * v) * 1.5
}

fn fbm(seed: u64, x: f32, y: f32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut norm, mut f) = (0.0, 1.0, 0.0, 1.0);
    for o in 0..octaves {
        sum += amp * noise(seed.wrapping_add(o as u64 * 7919), x * f, y * f);
        norm += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    sum / norm
}

fn smoothstep(lo: f32, hi: f32, v: f32) -> f32 {
    let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Value below which `q` of the samples lie.
fn quantile(mut v: Vec<f32>, q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    let k = ((v.len() - 1) as f32 * q.clamp(0.0, 1.0)) as usize;
    *v.select_nth_unstable_by(k, f32::total_cmp).1
}

const N4: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
const N8: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

// ---------------------------------------------------------------------------------------------------------------------

/// Order-preserving integer key for heaps.
fn key(v: f32) -> i64 {
    (v * 1024.0) as i64
}

struct Gen {
    seed: u64,
    kind: MapKind,
    rng: Rng,
    w: i32,
    h: i32,
    terrain: Vec<Terrain>,
    feature: Vec<Feature>,
    /// How mountainous each tile is; only comparisons matter.
    relief: Vec<f32>,
    temp: Vec<f32>,
    moist: Vec<f32>,
    /// Steps to the open sea (not lakes or rivers).
    sea_dist: Vec<u16>,
    /// Water that is a river or lake.
    fresh: Vec<bool>,
    /// Middle tiles of the islands raised by `islands`: those big enough for a town, and the islets.
    isles: Vec<usize>,
    islets: Vec<usize>,
}

impl Gen {
    fn new(seed: u64, w: u16, h: u16, kind: MapKind) -> Self {
        let n = w as usize * h as usize;
        Self {
            seed: mix(seed ^ 0x6865_6172_7468),
            kind,
            rng: Rng(mix(seed ^ 0x6d6f_6f72)),
            w: w as i32,
            h: h as i32,
            terrain: vec![Terrain::DeepWater; n],
            feature: vec![Feature::None; n],
            relief: vec![0.0; n],
            temp: vec![0.0; n],
            moist: vec![0.0; n],
            sea_dist: vec![0; n],
            fresh: vec![false; n],
            isles: Vec::new(),
            islets: Vec::new(),
        }
    }

    fn run(mut self) -> Map {
        self.continent();
        self.mountains();
        self.lakes();
        let rivers = self.rivers();
        self.climate();
        self.smooth_terrain();
        self.draw_rivers(&rivers);
        self.marshes();
        self.connect_land();
        self.beaches();
        self.tidy();
        self.shelf();
        self.forests();
        self.undergrowth();
        self.deposits();
        self.island_riches();
        self.fish();
        let starts = self.starts();
        let pois = self.pois(&starts);
        Map {
            w: self.w as u16,
            h: self.h as u16,
            pois,
            starts: starts.iter().map(|&i| self.pos(i)).collect(),
            fresh: (self.fresh.iter().zip(&self.terrain))
                .map(|(f, t)| *f && t.is_water())
                .collect(),
            terrain: self.terrain,
            feature: self.feature,
        }
    }

    // -- helpers --

    fn len(&self) -> usize {
        self.terrain.len()
    }
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }
    fn xy(&self, i: usize) -> (i32, i32) {
        (i as i32 % self.w, i as i32 / self.w)
    }
    fn pos(&self, i: usize) -> TilePos {
        let (x, y) = self.xy(i);
        TilePos::new(x as u16, y as u16)
    }
    fn n4(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let ((x, y), w, h) = (self.xy(i), self.w, self.h);
        N4.into_iter().filter_map(move |(dx, dy)| {
            let (x, y) = (x + dx, y + dy);
            (x >= 0 && y >= 0 && x < w && y < h).then_some((y * w + x) as usize)
        })
    }
    fn n8(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let ((x, y), w, h) = (self.xy(i), self.w, self.h);
        N8.into_iter().filter_map(move |(dx, dy)| {
            let (x, y) = (x + dx, y + dy);
            (x >= 0 && y >= 0 && x < w && y < h).then_some((y * w + x) as usize)
        })
    }
    /// Tiles whose centre is within `r` of tile `i`.
    fn disc(&self, i: usize, r: f32) -> impl Iterator<Item = usize> + use<> {
        let ((cx, cy), w, h) = (self.xy(i), self.w, self.h);
        let ri = r as i32;
        (-ri..=ri).flat_map(move |dy| {
            (-ri..=ri).filter_map(move |dx| {
                let (x, y) = (cx + dx, cy + dy);
                ((dx * dx + dy * dy) as f32 <= r * r && x >= 0 && y >= 0 && x < w && y < h)
                    .then_some((y * w + x) as usize)
            })
        })
    }
    fn dist(&self, a: usize, b: usize) -> f32 {
        let ((ax, ay), (bx, by)) = (self.xy(a), self.xy(b));
        (((ax - bx).pow(2) + (ay - by).pow(2)) as f32).sqrt()
    }
    fn field(&self, salt: u64, i: usize, period: f32, octaves: u32) -> f32 {
        let (x, y) = self.xy(i);
        fbm(
            self.seed ^ mix(salt),
            x as f32 / period + 0.37,
            y as f32 / period + 0.71,
            octaves,
        )
    }
    fn walkable(&self, i: usize) -> bool {
        self.terrain[i].move_cost().is_some()
    }
    /// 4-connected steps from every tile matching `from`.
    fn distance(&self, from: impl Fn(usize) -> bool) -> Vec<u16> {
        let mut d = vec![u16::MAX; self.len()];
        let mut q: VecDeque<usize> = (0..self.len()).filter(|&i| from(i)).collect();
        for &i in &q {
            d[i] = 0;
        }
        while let Some(i) = q.pop_front() {
            for j in self.n4(i) {
                if d[j] == u16::MAX {
                    d[j] = d[i] + 1;
                    q.push_back(j);
                }
            }
        }
        d
    }
    /// 4-connected regions of equal class. `None` tiles belong to no region.
    fn regions<T: PartialEq + Copy>(&self, class: impl Fn(usize) -> Option<T>) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.len()];
        let mut out = Vec::new();
        for s in 0..self.len() {
            if seen[s] {
                continue;
            }
            let Some(c) = class(s) else { continue };
            seen[s] = true;
            let mut region = vec![s];
            let mut k = 0;
            while k < region.len() {
                for j in self.n4(region[k]) {
                    if !seen[j] && class(j) == Some(c) {
                        seen[j] = true;
                        region.push(j);
                    }
                }
                k += 1;
            }
            out.push(region);
        }
        out
    }

    // -- continent and relief --

    fn continent(&mut self) {
        let (w, h) = (self.w as f32, self.h as f32);
        let side = w.min(h);
        let shape = side / 2.9;
        let mut e = vec![0.0f32; self.len()];
        for (i, e) in e.iter_mut().enumerate() {
            let (x, y) = self.xy(i);
            let (x, y) = (x as f32, y as f32);
            // Warping the domain turns blobs into headlands, bays and peninsulas.
            let wx = x + fbm(self.seed ^ 11, x / 52.0, y / 52.0, 3) * 30.0;
            let wy = y + fbm(self.seed ^ 12, x / 52.0, y / 52.0, 3) * 30.0;
            let (nx, ny) = (x / w * 2.0 - 1.0, y / h * 2.0 - 1.0);
            // Between a circle and a square, so continents fill the map without looking cut out of it.
            let r = (nx.powi(4) + ny.powi(4)).sqrt().sqrt() * 0.6 + (nx * nx + ny * ny).sqrt() * 0.4;
            let base = 1.0 - smoothstep(0.35, 1.12, r) * 1.35;
            let detail = fbm(self.seed ^ 13, wx / shape, wy / shape, 6);
            // Inlets and offshore islands: matters near the coast, drowned out inland.
            let ragged = fbm(self.seed ^ 14, wx / 27.0, wy / 27.0, 3);
            // The true border is always sea, however the noise falls.
            let rim = x.min(y).min(w - 1.0 - x).min(h - 1.0 - y);
            *e = base + detail * 1.0 + ragged * 0.55 - (1.0 - smoothstep(3.0, 15.0, rim)) * 2.0;
        }
        self.part(&mut e);
        // Of the whole map, and of its largest landmass.
        let (mut land, least) = match self.kind {
            MapKind::Continent | MapKind::Highlands => (0.56, 0.46),
            MapKind::TwoLands => (0.52, 0.2),
            MapKind::Islands => (0.38, 0.0),
        };
        loop {
            let sea = quantile(e.clone(), 1.0 - land);
            for (t, e) in self.terrain.iter_mut().zip(&e) {
                *t = if *e > sea { Terrain::Grass } else { Terrain::DeepWater };
            }
            self.smooth_mask(|t| !t.is_water(), Terrain::Grass, Terrain::DeepWater, 2);
            let biggest = self
                .regions(|i| (!self.terrain[i].is_water()).then_some(()))
                .into_iter()
                .map(|r| r.len())
                .max()
                .unwrap_or(0);
            if biggest as f32 >= self.len() as f32 * least || land > 0.72 {
                break;
            }
            land += 0.03;
        }
        self.drop_specks(18, 40);
        self.islands();
        // Water that the ocean cannot reach is a lake; everything else is sea.
        let mut sea = vec![false; self.len()];
        let mut q = vec![0usize];
        sea[0] = true;
        while let Some(i) = q.pop() {
            for j in self.n4(i) {
                if !sea[j] && self.terrain[j].is_water() {
                    sea[j] = true;
                    q.push(j);
                }
            }
        }
        for (i, &s) in sea.iter().enumerate() {
            self.fresh[i] = self.terrain[i].is_water() && !s;
        }
        self.sea_dist = self.distance(|i| sea[i]);
    }

    /// Cuts the continent up, for worlds that have more than one.
    fn part(&self, e: &mut [f32]) {
        let (w, h) = (self.w as f32, self.h as f32);
        match self.kind {
            MapKind::Continent | MapKind::Highlands => {}
            MapKind::TwoLands => {
                // A winding strait from one side to the other, a little off the middle.
                let upright = mix(self.seed ^ 71).is_multiple_of(2);
                let off = noise(self.seed ^ 72, 0.5, 0.5) * 0.06;
                for (i, e) in e.iter_mut().enumerate() {
                    let (x, y) = self.xy(i);
                    let (along, across, wide) = if upright {
                        (y as f32, x as f32, w)
                    } else {
                        (x as f32, y as f32, h)
                    };
                    let bend = fbm(self.seed ^ 73, along / 60.0, 0.3, 3) * wide * 0.13;
                    let bank = (across - wide * (0.5 + off) - bend).abs();
                    // Wide enough that nobody mistakes it for a river.
                    let ragged = fbm(self.seed ^ 74, x as f32 / 20.0, y as f32 / 20.0, 2) * 5.0;
                    *e -= (1.0 - smoothstep(9.0, 24.0, bank + ragged)) * 4.0;
                }
            }
            MapKind::Islands => {
                // One island in each square of a loose grid, every other row pushed aside, with water kept open between them.
                let cells = |side: f32| (side / 75.0).round().max(2.0);
                let (cols, rows) = (cells(w), cells(h));
                let (cw, ch) = (w / cols, h / rows);
                let mut dice = Rng(mix(self.seed ^ 75));
                let mut roll = || dice.below(1000) as f32 / 1000.0;
                let mut hearts = Vec::new();
                for r in 0..rows as i32 {
                    for c in 0..cols as i32 {
                        let aside = if r % 2 == 0 { -0.14 } else { 0.14 };
                        let x = (c as f32 + 0.5 + aside + (roll() - 0.5) * 0.42) * cw;
                        let y = (r as f32 + 0.5 + (roll() - 0.5) * 0.42) * ch;
                        hearts.push((x, y, cw.min(ch) * (0.4 + roll() * 0.28)));
                    }
                }
                for (i, e) in e.iter_mut().enumerate() {
                    let (x, y) = self.xy(i);
                    let (x, y) = (x as f32, y as f32);
                    let wx = x + fbm(self.seed ^ 76, x / 40.0, y / 40.0, 4) * 30.0;
                    let wy = y + fbm(self.seed ^ 77, x / 40.0, y / 40.0, 4) * 30.0;
                    // The two nearest; halfway between them runs a channel.
                    let (mut near, mut next) = (f32::MAX, f32::MAX);
                    for (hx, hy, r) in &hearts {
                        let d = ((wx - hx).powi(2) + (wy - hy).powi(2)).sqrt() / r;
                        if d < near {
                            (near, next) = (d, near);
                        } else {
                            next = next.min(d);
                        }
                    }
                    let ragged = fbm(self.seed ^ 78, x / 22.0, y / 22.0, 3) * 0.5;
                    let rim = x.min(y).min(w - 1.0 - x).min(h - 1.0 - y);
                    *e = 1.0 - near + ragged
                        - (1.0 - smoothstep(0.1, 0.55, next - near)) * 1.5
                        - (1.0 - smoothstep(3.0, 13.0, rim)) * 2.0;
                }
            }
        }
    }

    /// The lands on which realms begin, joined into one list, largest first. Everything else is an island to be settled later.
    fn homelands(&self) -> Vec<usize> {
        let mut regions = self.regions(|i| self.walkable(i).then_some(()));
        regions.sort_by_key(|r| Reverse(r.len()));
        let least = match self.kind {
            MapKind::Continent | MapKind::Highlands => usize::MAX,
            MapKind::TwoLands => regions[0].len() / 4,
            MapKind::Islands => 700,
        };
        let count = 1 + regions[1..].iter().filter(|r| r.len() >= least).count();
        regions.truncate(count);
        regions.concat()
    }

    /// Raises islands in the widest stretches of open sea: some big enough for a town, and islets for whoever likes
    /// to be left alone. Has dice of its own, so the shape of the continent does not depend on it.
    fn islands(&mut self) {
        let mut dice = Rng(mix(self.seed ^ 0x6973_6c65));
        let scale = self.len() as f32 / 65536.0;
        for (town, count, size, least) in [(true, 5.0, (200, 390), 160), (false, 4.0, (26, 46), 20)] {
            for _ in 0..(count * scale).round().max(1.0) as usize {
                let land = self.distance(|i| !self.terrain[i].is_water());
                let free: Vec<bool> = (0..self.len())
                    .map(|i| {
                        let (x, y) = self.xy(i);
                        land[i] >= CHANNEL && x.min(y).min(self.w - 1 - x).min(self.h - 1 - y) >= 5
                    })
                    .collect();
                let room = self.distance(|i| !free[i]);
                let salt = dice.next();
                // Wide water first, and well apart, so that every coast has something on its horizon.
                let apart = |i: usize| {
                    let others = self.isles.iter().chain(&self.islets);
                    others.map(|&o| self.dist(o, i)).fold(90.0, f32::min) as u64
                };
                let heart = (0..self.len()).filter(|&i| free[i]).max_by_key(|&i| {
                    let luck = mix(i as u64 ^ salt) % 50;
                    (u64::from(room[i].min(9)) * 30 + apart(i) * 2 + luck, i)
                });
                let Some(heart) = heart else { break };
                let want = dice.range(size.0, size.1) as usize;
                // Grows outwards over free sea, further in some directions than in others.
                let mut heap = BinaryHeap::from([Reverse((0i64, heart))]);
                let mut seen = vec![false; self.len()];
                seen[heart] = true;
                let mut isle = Vec::new();
                while let Some(Reverse((_, i))) = heap.pop() {
                    isle.push(i);
                    if isle.len() >= want {
                        break;
                    }
                    for j in self.n4(i) {
                        if !seen[j] && free[j] {
                            seen[j] = true;
                            let ragged = 1.0 + self.field(15, j, 11.0, 2) * 1.3;
                            heap.push(Reverse((key(self.dist(heart, j) * ragged.max(0.3)), j)));
                        }
                    }
                }
                if isle.len() < least {
                    break;
                }
                let mut dry = vec![false; self.len()];
                for i in isle {
                    dry[i] = true;
                }
                // Neither pinholes nor hairs along the shore.
                for _ in 0..2 {
                    let old = dry.clone();
                    for i in (0..self.len()).filter(|&i| free[i]) {
                        let n = self.n8(i).filter(|&j| old[j]).count();
                        dry[i] = if old[i] { n >= 3 } else { n >= 6 };
                    }
                }
                for i in (0..self.len()).filter(|&i| dry[i]) {
                    self.terrain[i] = Terrain::Grass;
                }
                if town {
                    self.isles.push(heart);
                } else {
                    self.islets.push(heart);
                }
            }
        }
    }

    /// The walkable tiles around `heart`.
    fn island(&self, heart: usize) -> Vec<usize> {
        let mut seen = vec![false; self.len()];
        let mut out = vec![heart];
        seen[heart] = true;
        let mut k = 0;
        while k < out.len() {
            for j in self.n4(out[k]) {
                if !seen[j] && !self.terrain[j].is_water() {
                    seen[j] = true;
                    out.push(j);
                }
            }
            k += 1;
        }
        out
    }

    /// Makes the larger islands worth the voyage: soil, timber, stone, clay, ore and often gold, around a clear
    /// place for a town hall.
    fn island_riches(&mut self) {
        for (n, heart) in self.isles.clone().into_iter().enumerate() {
            let isle = self.island(heart);
            let climate = if self.temp[heart] > 0.72 {
                Terrain::Savanna
            } else {
                Terrain::Grass
            };
            for &i in &isle {
                let near = self.dist(heart, i);
                let inland = self.disc(i, 2.3).all(|j| !self.terrain[j].is_water());
                if inland && self.terrain[i].fertility() < 0.7 && near < 9.0 {
                    self.terrain[i] = climate;
                }
                if near < 4.0 {
                    self.feature[i] = Feature::None;
                }
            }
            let mut goods = vec![
                (Feature::StoneDeposit, 6),
                (Feature::OreDeposit, 6),
                (Feature::ClayDeposit, 5),
                (Feature::Berries, 6),
            ];
            if n.is_multiple_of(2) {
                goods.insert(0, (Feature::GoldDeposit, 5));
            }
            for (f, size) in goods {
                self.place_on_island(heart, &isle, f, size);
            }
            let kind = match self.temp[heart] {
                t if t < 0.36 => Feature::Pine,
                t if t > 0.86 => Feature::Palm,
                _ => Feature::Forest,
            };
            for _ in 0..3 {
                if isle.iter().filter(|&&i| self.feature[i].is_tree()).count() < 40 {
                    self.place_on_island(heart, &isle, kind, 18);
                }
            }
        }
    }

    /// Puts a clump on the island, clear of its middle and of other deposits.
    fn place_on_island(&mut self, heart: usize, isle: &[usize], f: Feature, n: i32) {
        let free = |g: &Self, i: usize| {
            g.terrain[i].buildable() && g.feature[i].clearable() && g.feature[i] != f && g.dist(heart, i) > 4.0
        };
        let salt = self.rng.next();
        let best = (isle.iter().copied().filter(|&i| free(self, i))).max_by_key(|&i| {
            let room = self.disc(i, 2.0).filter(|&j| free(self, j)).count() as u64;
            let crowd = self.disc(i, 3.5).filter(|&j| !self.feature[j].clearable()).count() as u64;
            let far = self.dist(heart, i).min(9.0) as u64;
            (
                100 + room * 5 + mix(i as u64 ^ salt) % 24 - crowd.min(9) * 8 - far * 2,
                i,
            )
        });
        if let Some(i) = best {
            self.clump(i, n, f, |g, j| free(g, j) && g.dist(heart, j) < 13.0);
        }
    }

    /// Fills tiny islands with water and tiny ponds with grass.
    fn drop_specks(&mut self, island: usize, pond: usize) {
        for r in self.regions(|i| Some(self.terrain[i].is_water())) {
            let wet = self.terrain[r[0]].is_water();
            if r.len() < if wet { pond } else { island } {
                for i in r {
                    self.terrain[i] = if wet { Terrain::Grass } else { Terrain::DeepWater };
                }
            }
        }
    }

    /// Cellular majority vote on a two-way split of the terrain.
    fn smooth_mask(&mut self, is: impl Fn(Terrain) -> bool, yes: Terrain, no: Terrain, rounds: u32) {
        for _ in 0..rounds {
            let old: Vec<bool> = self.terrain.iter().map(|&t| is(t)).collect();
            for i in 0..self.len() {
                let n = self.n8(i).filter(|&j| old[j]).count();
                if old[i] && n < 4 {
                    self.terrain[i] = no;
                } else if !old[i] && n > 4 {
                    self.terrain[i] = yes;
                }
            }
        }
    }

    fn mountains(&mut self) {
        for i in 0..self.len() {
            let (x, y) = self.xy(i);
            let (x, y) = (x as f32, y as f32);
            let wx = x + fbm(self.seed ^ 21, x / 30.0, y / 30.0, 3) * 14.0;
            let wy = y + fbm(self.seed ^ 22, x / 30.0, y / 30.0, 3) * 14.0;
            let ridge = 1.0 - noise(self.seed ^ 23, wx / 62.0, wy / 62.0).abs() * 2.2;
            let mask = smoothstep(-0.35, 0.45, fbm(self.seed ^ 24, x / 85.0, y / 85.0, 2));
            let rough = fbm(self.seed ^ 25, x / 13.0, y / 13.0, 3);
            let inland = smoothstep(2.0, 13.0, self.sea_dist[i] as f32);
            self.relief[i] = (ridge.max(0.0) * (0.35 + 0.65 * mask) + rough * 0.24) * inland - (1.0 - inland);
        }
        let land: Vec<f32> = (0..self.len())
            .filter(|&i| !self.terrain[i].is_water())
            .map(|i| self.relief[i])
            .collect();
        let (hill, peak) = match self.kind {
            MapKind::Highlands => (0.56, 0.82),
            _ => (0.80, 0.935),
        };
        let (hill, peak) = (quantile(land.clone(), hill), quantile(land, peak));
        for i in 0..self.len() {
            if !self.terrain[i].is_water() {
                self.terrain[i] = match self.relief[i] {
                    r if r > peak => Terrain::Mountain,
                    r if r > hill => Terrain::Hills,
                    _ => Terrain::Grass,
                };
            }
        }
    }

    // -- water --

    fn lakes(&mut self) {
        let ok = |g: &Self, i: usize| g.terrain[i] == Terrain::Grass && g.sea_dist[i] >= 9;
        let field: Vec<f32> = (0..self.len()).map(|i| self.field(31, i, 26.0, 3)).collect();
        let inland: Vec<f32> = (0..self.len()).filter(|&i| ok(self, i)).map(|i| field[i]).collect();
        let level = quantile(inland, 0.968);
        let lake: Vec<bool> = (0..self.len()).map(|i| ok(self, i) && field[i] > level).collect();
        for r in self.regions(|i| lake[i].then_some(())) {
            if r.len() >= 14 {
                for i in r {
                    self.terrain[i] = Terrain::Water;
                    self.fresh[i] = true;
                }
            }
        }
    }

    /// Courses from the hills to the sea, longest first. Tributaries end where they join another river.
    fn rivers(&mut self) -> Vec<Vec<usize>> {
        let n = self.len();
        // Water follows the creases of a noise field, which wind like valleys do, and is drawn through lakes.
        let cost: Vec<f32> = (0..n)
            .map(|i| {
                let valley = self.field(41, i, 24.0, 2).abs() * 9.0 + self.field(42, i, 9.0, 1).abs() * 2.5;
                let lake = if self.fresh[i] { 0.15 } else { 1.0 };
                (0.3 + valley + self.relief[i].max(0.0) * 1.5) * lake
            })
            .collect();
        let mut down = vec![usize::MAX; n];
        let mut far = vec![i64::MAX; n];
        let mut heap = BinaryHeap::new();
        for i in (0..n).filter(|&i| self.sea_dist[i] == 0) {
            (down[i], far[i]) = (i, 0);
            heap.push(Reverse((0, i)));
        }
        while let Some(Reverse((d, i))) = heap.pop() {
            if d > far[i] {
                continue;
            }
            for j in self.n8(i) {
                let next = d + key(self.dist(i, j) * (cost[i] + cost[j])) + 1;
                if next < far[j] {
                    (down[j], far[j]) = (i, next);
                    heap.push(Reverse((next, j)));
                }
            }
        }
        let mut springs: Vec<usize> = (0..n)
            .filter(|&i| self.terrain[i] == Terrain::Hills && self.sea_dist[i] >= 14)
            .filter(|&i| self.n8(i).any(|j| self.terrain[j] == Terrain::Mountain))
            .collect();
        springs.sort_by_key(|&i| Reverse((self.sea_dist[i], mix(i as u64 ^ self.seed))));
        let want = (n / 5000).max(3);
        let mut chosen: Vec<usize> = Vec::new();
        for s in springs {
            if chosen.len() < want && chosen.iter().all(|&c| self.dist(c, s) >= 24.0) {
                chosen.push(s);
            }
        }
        let mut used = vec![false; n];
        let mut out = Vec::new();
        for s in chosen {
            let mut course = vec![s];
            let mut i = s;
            while self.sea_dist[i] > 0 && !used[i] {
                i = down[i];
                course.push(i);
            }
            if course.len() >= 14 {
                for &i in &course {
                    used[i] = true;
                }
                out.push(course);
            }
        }
        out
    }

    fn draw_rivers(&mut self, rivers: &[Vec<usize>]) {
        for course in rivers {
            let mut since_ford = self.rng.range(0, 8);
            let mut gap = 0;
            let mut next = self.rng.range(20, 28);
            for (k, &i) in course.iter().enumerate() {
                since_ford += 1;
                let near_end = course.len() - k < 6 || self.fresh_lake_near(i);
                if gap == 0 && since_ford >= next && !near_end {
                    gap = 5;
                    since_ford = 0;
                    next = self.rng.range(22, 32);
                }
                if gap > 0 {
                    gap -= 1;
                    continue;
                }
                // Averaging over a stretch of the course rounds off the corners of the grid.
                let part = &course[k.saturating_sub(2)..(k + 3).min(course.len())];
                let mean = |f: &dyn Fn((i32, i32)) -> i32| {
                    part.iter().map(|&j| f(self.xy(j))).sum::<i32>() as f32 / part.len() as f32
                };
                let (x, y) = (mean(&|p| p.0), mean(&|p| p.1));
                // Bends. A warp of the plane, so tributaries still meet their river.
                let (x, y) = (
                    x + noise(self.seed ^ 43, x / 9.0, y / 9.0) * 3.6,
                    y + noise(self.seed ^ 44, x / 9.0, y / 9.0) * 3.6,
                );
                let radius = 0.95 + (k as f32 / 60.0).min(0.75);
                for dy in -2..=2 {
                    for dx in -2..=2 {
                        let (tx, ty) = (x.round() as i32 + dx, y.round() as i32 + dy);
                        let d2 = (tx as f32 - x).powi(2) + (ty as f32 - y).powi(2);
                        if let Some(j) = self.at(tx, ty)
                            && d2 <= radius * radius
                            && !self.terrain[j].is_water()
                        {
                            self.terrain[j] = Terrain::Water;
                            self.fresh[j] = true;
                        }
                    }
                }
            }
        }
    }

    fn fresh_lake_near(&self, i: usize) -> bool {
        self.disc(i, 3.0).filter(|&j| self.fresh[j]).count() > 16
    }

    fn marshes(&mut self) {
        let fresh = self.distance(|i| self.fresh[i]);
        let mut wet = vec![false; self.len()];
        for (i, wet) in wet.iter_mut().enumerate() {
            let lowland = matches!(self.terrain[i], Terrain::Grass | Terrain::Meadow | Terrain::Savanna);
            let reach = (self.field(51, i, 17.0, 2) + 0.05) * 14.0;
            *wet = lowland && fresh[i] > 0 && (fresh[i] as f32) < reach && self.temp[i] > 0.25;
        }
        for r in self.regions(|i| wet[i].then_some(())) {
            if r.len() >= 10 {
                for i in r {
                    self.terrain[i] = Terrain::Marsh;
                }
            }
        }
    }

    /// Opens passes and fords so that large regions are not cut off from the main landmass. Islands stay islands.
    fn connect_land(&mut self) {
        for _ in 0..40 {
            let mut regions = self.regions(|i| self.walkable(i).then_some(()));
            regions.sort_by_key(|r| Reverse(r.len()));
            if regions.is_empty() {
                return;
            }
            let main = regions.remove(0);
            let mut region_of = vec![0u32; self.len()];
            for (k, r) in regions.iter().enumerate() {
                if r.len() >= 30 {
                    for &i in r {
                        region_of[i] = k as u32 + 1;
                    }
                }
            }
            let mut cost = vec![f32::INFINITY; self.len()];
            let mut prev = vec![usize::MAX; self.len()];
            let mut heap = BinaryHeap::new();
            for &i in &main {
                cost[i] = 0.0;
                heap.push(Reverse((0i64, i)));
            }
            let mut found = None;
            while let Some(Reverse((k, i))) = heap.pop() {
                if k > key(cost[i]) {
                    continue;
                }
                if region_of[i] > 0 {
                    found = Some(i);
                    break;
                }
                for j in self.n4(i) {
                    let step = match self.terrain[j] {
                        Terrain::Mountain => 1.0,
                        t if t.is_water() && self.fresh[j] => 1.5,
                        t if t.is_water() => 9.0,
                        _ => 0.1,
                    };
                    let c = cost[i] + step;
                    if c < cost[j] && c < 14.0 {
                        cost[j] = c;
                        prev[j] = i;
                        heap.push(Reverse((key(c), j)));
                    }
                }
            }
            let Some(mut i) = found else { break };
            while i != usize::MAX {
                // Two tiles wide, so the pass reads as one.
                let (x, y) = self.xy(i);
                for j in [Some(i), self.at(x + 1, y), self.at(x, y + 1)].into_iter().flatten() {
                    self.terrain[j] = match self.terrain[j] {
                        Terrain::Mountain => Terrain::Hills,
                        t if t.is_water() => Terrain::Sand,
                        t => t,
                    };
                    self.fresh[j] = false;
                }
                i = prev[i];
            }
        }
        // Pockets walled in by mountains can never be used.
        for r in self.regions(|i| self.walkable(i).then_some(())) {
            if r.len() < 30 {
                let peaks = r
                    .iter()
                    .flat_map(|&i| self.n4(i))
                    .filter(|&j| self.terrain[j] == Terrain::Mountain)
                    .count();
                if peaks > 0 {
                    for i in r {
                        self.terrain[i] = Terrain::Mountain;
                    }
                }
            }
        }
    }

    // -- climate --

    fn climate(&mut self) {
        let water = self.distance(|i| self.terrain[i].is_water());
        // Latitude is measured across the land, not the map, so every world has a full range of climates.
        let mut rows: Vec<f32> = (0..self.len())
            .filter(|&i| !self.terrain[i].is_water())
            .map(|i| self.xy(i).1 as f32)
            .collect();
        rows.sort_by(f32::total_cmp);
        let (north, south) = (rows[rows.len() / 100], rows[rows.len() - 1 - rows.len() / 100]);
        for (i, &water) in water.iter().enumerate() {
            let lat = (self.xy(i).1 as f32 - north) / (south - north).max(1.0);
            self.temp[i] = lat + self.field(61, i, 55.0, 3) * 0.20 + self.field(62, i, 12.0, 2) * 0.05
                - self.relief[i].max(0.0) * 0.06;
            let coast = 1.0 - (water.min(12) as f32) / 12.0;
            self.moist[i] = self.field(63, i, 46.0, 3) + coast * 0.25 - self.relief[i].max(0.0) * 0.1;
        }
        for i in 0..self.len() {
            if self.terrain[i] != Terrain::Grass {
                continue;
            }
            let (t, m) = (self.temp[i], self.moist[i]);
            self.terrain[i] = match t {
                _ if t < 0.10 => Terrain::Snow,
                _ if t < 0.235 => Terrain::Tundra,
                _ if t > 0.90 && m < 0.12 || t > 0.80 && m < -0.12 => Terrain::Sand,
                _ if t > 0.70 && m < 0.30 || t > 0.60 && m < -0.10 => Terrain::Savanna,
                _ if self.field(64, i, 21.0, 3) + m * 0.35 > 0.20 => Terrain::Meadow,
                _ => Terrain::Grass,
            };
        }
    }

    /// Majority filter plus removal of patches too small to read.
    fn smooth_terrain(&mut self) {
        for _ in 0..3 {
            let old = self.terrain.clone();
            for i in 0..self.len() {
                let mut votes = [0u8; Terrain::COUNT];
                votes[old[i].index()] += 1;
                for j in self.n8(i) {
                    votes[old[j].index()] += 1;
                }
                let (best, n) = votes
                    .iter()
                    .enumerate()
                    .max_by_key(|&(k, &n)| (n, k == old[i].index()))
                    .expect("terrains exist");
                // Never move the shoreline, only what lies on either side of it.
                let new = Terrain::ALL[best];
                if n >= &5 && new.is_water() == old[i].is_water() {
                    self.terrain[i] = new;
                }
            }
        }
        self.merge_patches(9);
    }

    /// Dissolves land patches smaller than `min` into their most common neighbour.
    fn merge_patches(&mut self, min: usize) {
        for r in self.regions(|i| (!self.terrain[i].is_water()).then_some(self.terrain[i])) {
            if r.len() >= min {
                continue;
            }
            let own = self.terrain[r[0]];
            let mut votes = [0u32; Terrain::COUNT];
            for j in r.iter().flat_map(|&i| self.n4(i)) {
                let t = self.terrain[j];
                if t != own && !t.is_water() && t != Terrain::Mountain {
                    votes[t.index()] += 1;
                }
            }
            if let Some((best, _)) = votes.iter().enumerate().filter(|v| *v.1 > 0).max_by_key(|v| *v.1) {
                for i in r {
                    self.terrain[i] = Terrain::ALL[best];
                }
            }
        }
    }

    fn beaches(&mut self) {
        let sea = self.distance(|i| self.terrain[i].is_water() && !self.fresh[i]);
        for (i, &sea) in sea.iter().enumerate() {
            let t = self.terrain[i];
            if t.is_water() || matches!(t, Terrain::Hills | Terrain::Mountain | Terrain::Snow) {
                continue;
            }
            // Wide strands, narrow ones and stretches of green shore, wider towards the warm south.
            let width = 1.6 + self.field(71, i, 24.0, 2) * 3.4 + (self.temp[i] - 0.45) * 2.2;
            if (sea as f32) <= width {
                self.terrain[i] = Terrain::Sand;
            }
        }
    }

    /// Last word on stray tiles, after everything that draws terrain.
    fn tidy(&mut self) {
        // Water that touches water only at one side is a spur; fill or open it.
        for _ in 0..2 {
            let old = self.terrain.clone();
            for i in 0..self.len() {
                let land: Vec<usize> = self.n4(i).filter(|&j| !old[j].is_water()).collect();
                if old[i].is_water() && land.len() >= 4 {
                    self.terrain[i] = old[land[0]];
                } else if !old[i].is_water() && land.is_empty() {
                    self.terrain[i] = Terrain::Water;
                }
            }
        }
        self.merge_patches(6);
        // Mountains always rise out of hills.
        let old = self.terrain.clone();
        for i in 0..self.len() {
            if !old[i].is_water() && old[i] != Terrain::Mountain && self.n8(i).any(|j| old[j] == Terrain::Mountain) {
                self.terrain[i] = Terrain::Hills;
            }
        }
    }

    /// Splits water into shallows and depths.
    fn shelf(&mut self) {
        let land = self.distance(|i| !self.terrain[i].is_water());
        for (i, &land) in land.iter().enumerate() {
            if self.terrain[i].is_water() {
                let shelf = 3.6 + self.field(81, i, 22.0, 2) * 5.0;
                let (x, y) = self.xy(i);
                let rim = x.min(y).min(self.w - 1 - x).min(self.h - 1 - y);
                self.terrain[i] = if rim < 2 || land as f32 > shelf.max(1.6) {
                    Terrain::DeepWater
                } else {
                    Terrain::Water
                };
            }
        }
        for _ in 0..2 {
            let old = self.terrain.clone();
            for i in 0..self.len() {
                if !old[i].is_water() {
                    continue;
                }
                let deep = self.n8(i).filter(|&j| old[j] == Terrain::DeepWater).count();
                let shallow = self.n8(i).filter(|&j| old[j] == Terrain::Water).count();
                if old[i] == Terrain::DeepWater && shallow >= 5 {
                    self.terrain[i] = Terrain::Water;
                } else if old[i] == Terrain::Water && deep >= 6 {
                    self.terrain[i] = Terrain::DeepWater;
                }
            }
        }
        for r in self.regions(|i| self.terrain[i].is_water().then_some(self.terrain[i])) {
            // Specks of depth in the shallows, and of shallows in the deep.
            let own = self.terrain[r[0]];
            let shore = r.iter().flat_map(|&i| self.n8(i)).any(|j| !self.terrain[j].is_water());
            if r.len() < 8 && !shore {
                let other = if own == Terrain::Water {
                    Terrain::DeepWater
                } else {
                    Terrain::Water
                };
                for i in r {
                    self.terrain[i] = other;
                }
            }
        }
    }

    // -- plants, deposits and fish --

    fn forests(&mut self) {
        let water = self.distance(|i| self.terrain[i].is_water());
        let mut trees = vec![false; self.len()];
        for (i, tree) in trees.iter_mut().enumerate() {
            let density = match self.terrain[i] {
                Terrain::Grass => 0.10,
                Terrain::Meadow => -0.16,
                Terrain::Tundra => 0.02,
                Terrain::Snow => -0.12,
                Terrain::Hills => 0.02,
                Terrain::Savanna => -0.20,
                Terrain::Marsh => -0.14,
                // Palms hug the water; the open desert is bare.
                Terrain::Sand if self.temp[i] > 0.5 && (2..=6).contains(&water[i]) => -0.06,
                _ => continue,
            };
            let woods = self.field(91, i, 19.0, 3) + self.moist[i] * 0.25 + density;
            let clearing = self.field(92, i, 8.0, 2);
            *tree = woods > 0.0 && clearing < 0.30 + woods * 0.8;
        }
        for _ in 0..2 {
            let old = trees.clone();
            for i in 0..self.len() {
                let n = self.n8(i).filter(|&j| old[j]).count();
                trees[i] = matches!((old[i], n), (true, 3..) | (false, 6..));
            }
        }
        for r in self.regions(|i| trees[i].then_some(())) {
            if r.len() < 5 {
                for i in r {
                    trees[i] = false;
                }
            }
        }
        for (i, tree) in trees.into_iter().enumerate() {
            let t = self.terrain[i];
            if !tree || !t.buildable() {
                continue;
            }
            let cool = self.temp[i] + self.field(93, i, 14.0, 2) * 0.12;
            self.feature[i] = if t == Terrain::Sand || t == Terrain::Savanna && self.moist[i] > 0.0 {
                Feature::Palm
            } else if cool < 0.36 || t == Terrain::Hills && cool < 0.55 {
                Feature::Pine
            } else {
                Feature::Forest
            };
        }
    }

    /// Grows a clump of `n` tiles from `i` over tiles that satisfy `ok`. Returns how many were placed.
    fn clump(&mut self, i: usize, n: i32, f: Feature, ok: impl Fn(&Self, usize) -> bool) -> i32 {
        let mut placed: Vec<usize> = Vec::new();
        let mut frontier = vec![i];
        while (placed.len() as i32) < n && !frontier.is_empty() {
            // Prefer tiles with more placed neighbours: rounder clumps read better.
            let best = (0..frontier.len())
                .max_by_key(|&k| {
                    let touching = self.n8(frontier[k]).filter(|&j| self.feature[j] == f).count() as u64;
                    touching * 4 + mix(self.seed ^ frontier[k] as u64) % 7
                })
                .expect("frontier is not empty");
            let j = frontier.swap_remove(best);
            if self.feature[j] == f || !ok(self, j) {
                continue;
            }
            self.feature[j] = f;
            placed.push(j);
            frontier.extend(self.n4(j).filter(|&k| self.feature[k] != f));
        }
        placed.len() as i32
    }

    /// Scatters clumps over candidate tiles, `spacing` apart from others of the same feature.
    fn scatter(&mut self, f: Feature, spots: Vec<usize>, count: usize, spacing: f32, size: (i32, i32)) {
        let mut spots = spots;
        let mut done: Vec<usize> = Vec::new();
        let mut tries = 0;
        while done.len() < count && !spots.is_empty() && tries < count * 60 {
            tries += 1;
            let k = self.rng.below(spots.len());
            let i = spots.swap_remove(k);
            if done.iter().any(|&d| self.dist(d, i) < spacing) {
                continue;
            }
            let n = self.rng.range(size.0, size.1);
            let wet = f == Feature::Fish;
            let start = self.terrain[i];
            let placed = self.clump(i, n, f, |g, j| {
                if wet {
                    g.terrain[j] == Terrain::Water
                } else {
                    g.feature[j].clearable()
                        && g.terrain[j].buildable()
                        && !(start != g.terrain[j] && start == Terrain::Marsh)
                }
            });
            if placed > 0 {
                done.push(i);
            }
        }
    }

    fn undergrowth(&mut self) {
        let n = self.len();
        let edge: Vec<usize> = (0..n)
            .filter(|&i| {
                self.feature[i] == Feature::None
                    && matches!(
                        self.terrain[i],
                        Terrain::Grass | Terrain::Meadow | Terrain::Tundra | Terrain::Savanna
                    )
                    && self.n8(i).any(|j| self.feature[j].is_tree())
            })
            .collect();
        self.scatter(Feature::Berries, edge, n / 900, 13.0, (4, 7));
        let fresh = self.distance(|i| self.fresh[i] && self.terrain[i].is_water());
        let bank: Vec<usize> = (0..n)
            .filter(|&i| self.feature[i] == Feature::None && self.walkable(i))
            .filter(|&i| self.terrain[i] != Terrain::Hills && self.temp[i] > 0.2)
            .filter(|&i| fresh[i] <= 2 || self.terrain[i] == Terrain::Marsh)
            .collect();
        self.scatter(Feature::Reeds, bank, n / 700, 7.0, (4, 8));
    }

    fn deposits(&mut self) {
        let n = self.len();
        let water = self.distance(|i| self.fresh[i] && self.terrain[i].is_water());
        let hills = self.distance(|i| self.terrain[i] == Terrain::Hills);
        let ground: Vec<usize> = (0..n)
            .filter(|&i| self.terrain[i].buildable() && self.feature[i].clearable())
            .collect();
        let pick = |f: &dyn Fn(usize) -> bool| ground.iter().copied().filter(|&i| f(i)).collect::<Vec<_>>();
        let near_hills = pick(&|i| hills[i] <= 4);
        let in_hills = pick(&|i| self.terrain[i] == Terrain::Hills);
        let banks = pick(&|i| (1..=5).contains(&water[i]) && self.terrain[i] != Terrain::Hills);
        let plains = pick(&|i| hills[i] > 6);
        self.scatter(Feature::GoldDeposit, in_hills.clone(), n / 5500, 26.0, (3, 5));
        self.scatter(Feature::OreDeposit, in_hills, n / 1900, 15.0, (4, 7));
        self.scatter(Feature::StoneDeposit, near_hills, n / 1900, 15.0, (4, 8));
        self.scatter(Feature::StoneDeposit, plains, n / 4500, 24.0, (3, 6));
        self.scatter(Feature::ClayDeposit, banks, n / 2200, 15.0, (4, 7));
    }

    fn fish(&mut self) {
        let land = self.distance(|i| !self.terrain[i].is_water());
        let shoals: Vec<usize> = (0..self.len())
            .filter(|&i| self.terrain[i] == Terrain::Water && (2..=4).contains(&land[i]))
            .collect();
        self.scatter(Feature::Fish, shoals, self.len() / 900, 9.0, (3, 6));
    }

    // -- starting sites --

    fn starts(&mut self) -> Vec<usize> {
        let main = &self.homelands();
        let mut on_main = vec![false; self.len()];
        for &i in main {
            on_main[i] = true;
        }
        let water = self.distance(|i| self.terrain[i].is_water());
        // Summed-area table of farming value, for fast scoring.
        let (w, h) = (self.w as usize, self.h as usize);
        let mut sum = vec![0.0f64; (w + 1) * (h + 1)];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let t = self.terrain[i];
                let v = if on_main[i] && t.buildable() {
                    0.3 + t.fertility().min(1.2) as f64
                } else {
                    0.0
                };
                sum[(y + 1) * (w + 1) + x + 1] =
                    v + sum[y * (w + 1) + x + 1] + sum[(y + 1) * (w + 1) + x] - sum[y * (w + 1) + x];
            }
        }
        let area = |x: i32, y: i32, r: i32| {
            let (x0, y0) = ((x - r).max(0) as usize, (y - r).max(0) as usize);
            let (x1, y1) = ((x + r + 1).min(w as i32) as usize, (y + r + 1).min(h as i32) as usize);
            let s = |x: usize, y: usize| sum[y * (w + 1) + x];
            (s(x1, y1) + s(x0, y0) - s(x0, y1) - s(x1, y0)) as f32 / ((2 * r + 1) * (2 * r + 1)) as f32
        };
        let mut score = vec![f32::NEG_INFINITY; self.len()];
        let mut sites = Vec::new();
        for &i in main {
            let (x, y) = self.xy(i);
            let flat = (-2..=2).all(|dy| {
                (-2..=2).all(|dx| {
                    self.at(x + dx, y + dy).is_some_and(|j| {
                        on_main[j]
                            && self.terrain[j].buildable()
                            && self.terrain[j] != Terrain::Hills
                            && self.feature[j].clearable()
                    })
                })
            });
            let arable = |j: usize| on_main[j] && self.terrain[j].buildable() && self.terrain[j] != Terrain::Hills;
            if !flat || self.disc(i, 9.0).filter(|&j| arable(j)).count() < 150 {
                continue;
            }
            let shore = match water[i] {
                0..=3 => -0.05,
                4..=9 => 0.12,
                10..=14 => 0.05,
                _ => 0.0,
            };
            let cold = if self.terrain[i] == Terrain::Snow { -0.25 } else { 0.0 };
            score[i] = area(x, y, 5) * 0.6 + area(x, y, 10) + shore + cold;
            sites.push(i);
        }
        let want = ((self.len() as f32 / 65536.0 * 26.0).round() as usize).clamp(6, 64);
        let mut best: Vec<usize> = Vec::new();
        // Few sites are picky about quality, many are not: lower the bar until enough fit.
        for floor in [0.85f32, 0.7, 0.55, 0.4, 0.0] {
            let bar = quantile(sites.iter().map(|&i| score[i]).collect(), 1.0) * floor;
            let good: Vec<usize> = sites.iter().copied().filter(|&i| score[i] >= bar).collect();
            for _ in 0..6 {
                let picked = self.pack(&good, &score, want);
                if picked.len() > best.len() {
                    best = picked;
                }
                if best.len() >= want {
                    break;
                }
            }
            if best.len() >= want {
                break;
            }
        }
        best.sort_by(|&a, &b| score[b].total_cmp(&score[a]).then(a.cmp(&b)));
        for &s in &best {
            self.prepare_start(s, &best);
        }
        if self.kind != MapKind::Continent {
            // Between peaks and shores there is not always room for all of it. Nobody starts where something is missing.
            best.retain(|&s| self.provided(s));
        }
        best
    }

    /// Greedy packing: start somewhere good, then keep choosing good sites that sit snugly beside the chosen ones.
    fn pack(&mut self, sites: &[usize], score: &[f32], want: usize) -> Vec<usize> {
        if sites.is_empty() {
            return Vec::new();
        }
        let first = sites[self.rng.below(sites.len())];
        let mut near: Vec<f32> = sites.iter().map(|&i| self.dist(i, first)).collect();
        let mut out = vec![first];
        while out.len() < want {
            let next = (0..sites.len()).filter(|&k| near[k] >= START_SPACING).max_by(|&a, &b| {
                let v = |k: usize| score[sites[k]] - (near[k] - START_SPACING).min(40.0) * 0.05;
                v(a).total_cmp(&v(b))
            });
            let Some(k) = next else { break };
            let site = sites[k];
            out.push(site);
            for (n, &s) in near.iter_mut().zip(sites) {
                *n = n.min(self.dist(s, site));
            }
        }
        out
    }

    /// Clears the site and tops up whatever the surroundings lack, so that no start is hopeless.
    fn prepare_start(&mut self, s: usize, all: &[usize]) {
        // Deposits right on the doorstep would block the first houses.
        for i in self.disc(s, 4.5).collect::<Vec<_>>() {
            self.feature[i] = Feature::None;
        }
        let climate = if self.temp[s] > 0.72 {
            Terrain::Savanna
        } else {
            Terrain::Grass
        };
        let count = |g: &Self, r: f32, f: &dyn Fn(usize) -> bool| g.disc(s, r).filter(|&i| f(i)).count() as i32;
        // Farmland: improve poor soil outwards from the centre, with a ragged edge.
        let fertile = |g: &Self| count(g, 9.0, &|i| g.terrain[i].fertility() >= 0.7);
        let mut radius = 4.0;
        while (radius <= 5.0 || fertile(self) < 130) && radius < 14.0 {
            for i in self.disc(s, radius).collect::<Vec<_>>() {
                let ragged = self.dist(s, i) + self.field(95, i, 6.0, 2) * 5.0 < radius;
                let poor = self.terrain[i].buildable() && self.terrain[i].fertility() < 0.7;
                if ragged && poor && self.terrain[i] != Terrain::Hills && self.dist(s, i) < 11.0 {
                    self.terrain[i] = climate;
                }
            }
            radius += 1.0;
        }
        let reach = START_REACH as f32;
        // Room to build: thin out forests that would smother the town.
        let open = |g: &Self| count(g, 8.0, &|i| g.terrain[i].buildable() && g.feature[i] == Feature::None);
        let mut r = 5.0;
        while open(self) < 120 && r <= 11.0 {
            for i in self.disc(s, r).collect::<Vec<_>>() {
                let ragged = self.dist(s, i) + self.field(96, i, 6.0, 2) * 6.0 < r;
                if ragged && self.feature[i].clearable() {
                    self.feature[i] = Feature::None;
                }
            }
            r += 1.0;
        }
        let needs = [
            (Feature::StoneDeposit, 4, 6),
            (Feature::OreDeposit, 4, 6),
            (Feature::ClayDeposit, 4, 6),
            (Feature::Berries, 6, 7),
        ];
        for (f, min, size) in needs {
            if count(self, reach - 1.0, &|i| self.feature[i] == f) < min {
                self.place_near_start(s, all, f, size);
            }
        }
        let trees = |g: &Self| count(g, reach, &|i| g.feature[i].is_tree());
        for _ in 0..5 {
            if trees(self) >= 50 {
                break;
            }
            let kind = match self.temp[s] {
                t if t < 0.36 => Feature::Pine,
                t if t > 0.86 => Feature::Palm,
                _ => Feature::Forest,
            };
            self.place_near_start(s, all, kind, 26);
        }
    }

    /// Whether a start has every basic within reach.
    fn provided(&self, s: usize) -> bool {
        let count = |f: &dyn Fn(usize) -> bool| self.disc(s, START_REACH as f32).filter(|&i| f(i)).count();
        use Feature::*;
        [StoneDeposit, OreDeposit, ClayDeposit, Berries]
            .iter()
            .all(|f| count(&|i| self.feature[i] == *f) >= 3)
            && count(&|i| self.feature[i].is_tree()) >= 30
            && count(&|i| self.terrain[i].fertility() >= 0.7) >= 90
    }

    /// Puts a clump 6 to 10 tiles from a start, in the direction with the most free room for it.
    fn place_near_start(&mut self, s: usize, all: &[usize], f: Feature, n: i32) {
        let free = |g: &Self, i: usize| {
            g.terrain[i].buildable()
                && matches!(g.feature[i], Feature::None | Feature::Reeds)
                && all.iter().all(|&o| g.dist(o, i) > 5.0)
        };
        let prefers = |t: Terrain| match f {
            Feature::StoneDeposit | Feature::OreDeposit => t == Terrain::Hills,
            Feature::ClayDeposit => matches!(t, Terrain::Marsh | Terrain::Sand),
            _ => matches!(t, Terrain::Grass | Terrain::Meadow | Terrain::Tundra),
        };
        let ring: Vec<usize> = self
            .disc(s, 9.5)
            .filter(|&i| self.dist(s, i) >= 6.5 && free(self, i))
            .collect();
        let jitter = self.rng.next();
        let best = ring.into_iter().max_by_key(|&i| {
            let room = self.disc(i, 2.3).filter(|&j| free(self, j)).count() as u64;
            // Keep deposits apart from each other so each can be recognised.
            let crowded = self
                .disc(i, 4.0)
                .filter(|&j| !self.feature[j].clearable() && self.feature[j] != f)
                .count() as u64;
            room * 6 + u64::from(prefers(self.terrain[i])) * 40 + mix(i as u64 ^ jitter) % 24 + 200
                - crowded.min(12) * 10
        });
        if let Some(i) = best {
            self.clump(i, n, f, |g, j| {
                free(g, j) && g.dist(s, j) > 5.0 && g.dist(s, j) <= START_REACH as f32 + 1.0
            });
        }
    }

    // -- points of interest --

    fn pois(&mut self, starts: &[usize]) -> Vec<(PoiKind, TilePos)> {
        let land = self.homelands();
        // Camps need victims within walking distance.
        let mut lived_in = vec![false; self.len()];
        let mut open = starts.to_vec();
        while let Some(i) = open.pop() {
            if !std::mem::replace(&mut lived_in[i], true) {
                open.extend(self.n4(i).filter(|&j| !lived_in[j] && self.walkable(j)));
            }
        }
        let from_start: Vec<f32> = land
            .iter()
            .map(|&i| starts.iter().map(|&s| self.dist(s, i)).fold(f32::MAX, f32::min))
            .collect();
        let coast = self.distance(|i| self.terrain[i].is_water());
        let scale = self.len() as f32 / 65536.0;
        let plan = [
            (PoiKind::RaiderCamp, 10.0, 16.0),
            (PoiKind::Ruins, 12.0, 11.0),
            (PoiKind::AncientShrine, 7.0, 11.0),
            (PoiKind::HermitHut, 6.0, 11.0),
            (PoiKind::SunkenHoard, 6.0, 11.0),
        ];
        let mut out: Vec<(PoiKind, usize)> = Vec::new();
        for (kind, n, away) in plan {
            let n = (n * scale).round().max(2.0) as usize;
            let fits = |t: Terrain, f: Feature, coast: u16| match kind {
                PoiKind::RaiderCamp => t == Terrain::Hills || f.is_tree() || t == Terrain::Savanna,
                PoiKind::Ruins => !matches!(t, Terrain::Marsh),
                PoiKind::AncientShrine => t == Terrain::Hills || f.is_tree(),
                PoiKind::HermitHut => t == Terrain::Marsh || f.is_tree() || t == Terrain::Snow,
                PoiKind::SunkenHoard => coast <= 2,
                // Only by the sea: `island_pois` sees to them.
                PoiKind::PirateCove => false,
            };
            let mut left = n;
            // Relax taste first, then the spacing; never put anything beside a start.
            for (picky, spacing, away) in [(true, 14.0, away), (true, 10.0, away - 1.5), (false, 8.0, away - 3.0)] {
                for _ in 0..400 {
                    if left == 0 {
                        break;
                    }
                    let k = self.rng.below(land.len());
                    let i = land[k];
                    if from_start[k] >= away
                        && (kind != PoiKind::RaiderCamp || lived_in[i])
                        && self.feature[i].clearable()
                        && (!picky || fits(self.terrain[i], self.feature[i], coast[i]))
                        && self.n8(i).all(|j| self.walkable(j))
                        && out.iter().all(|&(_, o)| self.dist(o, i) >= spacing)
                    {
                        out.push((kind, i));
                        left -= 1;
                    }
                }
            }
        }
        self.island_pois(starts, &mut out);
        for &(_, i) in &out {
            for j in self.disc(i, 1.5).collect::<Vec<_>>() {
                if self.feature[j].clearable() {
                    self.feature[j] = Feature::None;
                }
            }
        }
        out.into_iter().map(|(k, i)| (k, self.pos(i))).collect()
    }

    /// Something to find on every island, and pirates where nobody lives.
    fn island_pois(&mut self, starts: &[usize], out: &mut Vec<(PoiKind, usize)>) {
        let finds = [PoiKind::AncientShrine, PoiKind::Ruins, PoiKind::SunkenHoard];
        for (n, heart) in self.isles.clone().into_iter().enumerate() {
            let spots: Vec<usize> = (self.island(heart).into_iter())
                .filter(|&i| self.dist(heart, i) >= 5.5 && self.feature[i].clearable() && self.terrain[i].buildable())
                .filter(|&i| self.n8(i).all(|j| self.walkable(j)))
                .collect();
            if !spots.is_empty() {
                out.push((finds[n % finds.len()], spots[self.rng.below(spots.len())]));
            }
        }
        // Coves lie on the open sea, on islets first and then on lonely stretches of coast.
        let beach = |g: &Self, i: usize| {
            g.terrain[i].buildable()
                && g.feature[i].clearable()
                && g.n4(i).any(|j| g.terrain[j].is_water() && !g.fresh[j])
                && g.n4(i).any(|j| g.walkable(j))
        };
        let mut coves = (3.0 * self.len() as f32 / 65536.0).round().max(1.0) as usize;
        for heart in self.islets.clone() {
            let spots: Vec<usize> = self.island(heart).into_iter().filter(|&i| beach(self, i)).collect();
            if spots.is_empty() {
                continue;
            }
            let i = spots[self.rng.below(spots.len())];
            if coves > 0 {
                coves -= 1;
                out.push((PoiKind::PirateCove, i));
            } else {
                out.push((PoiKind::SunkenHoard, heart));
            }
        }
        for _ in 0..3000 {
            if coves == 0 {
                break;
            }
            let i = self.rng.below(self.len());
            if beach(self, i)
                && starts.iter().all(|&s| self.dist(s, i) >= 24.0)
                && self.isles.iter().all(|&s| self.dist(s, i) >= 14.0)
                && out.iter().all(|&(_, o)| self.dist(o, i) >= 12.0)
            {
                coves -= 1;
                out.push((PoiKind::PirateCove, i));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dist(a: TilePos, b: TilePos) -> f32 {
        a.center().dist(b.center())
    }

    /// Islands off the main landmass with room for a town and the stone, ore, clay and timber to run it.
    fn isles(m: &Map, main: &[bool]) -> usize {
        let (w, h) = (m.w as i32, m.h as i32);
        let at = |x: i32, y: i32| (y * w + x) as usize;
        let mut seen = main.to_vec();
        let mut n = 0;
        for s in 0..seen.len() {
            if seen[s] || m.terrain[s].move_cost().is_none() {
                continue;
            }
            seen[s] = true;
            let mut isle = vec![s];
            let mut k = 0;
            while k < isle.len() {
                let (x, y) = (isle[k] as i32 % w, isle[k] as i32 / w);
                for (dx, dy) in N4 {
                    let j = at((x + dx).clamp(0, w - 1), (y + dy).clamp(0, h - 1));
                    if !seen[j] && m.terrain[j].move_cost().is_some() {
                        seen[j] = true;
                        isle.push(j);
                    }
                }
                k += 1;
            }
            let has = |f: Feature| isle.iter().filter(|i| m.feature[**i] == f).count();
            let trees = isle.iter().filter(|i| m.feature[**i].is_tree()).count();
            let good = [Feature::StoneDeposit, Feature::OreDeposit, Feature::ClayDeposit];
            n += usize::from(isle.len() >= 150 && trees >= 14 && good.iter().all(|f| has(*f) >= 3));
        }
        n
    }

    fn check(seed: u64, w: u16, h: u16, min_starts: usize) {
        check_kind(MapKind::Continent, seed, w, h, min_starts);
    }

    /// Whatever the lie of the land, everybody starts with the same chances.
    fn check_kind(kind: MapKind, seed: u64, w: u16, h: u16, min_starts: usize) {
        let m = generate_kind(seed, w, h, kind);
        let at = |x: i32, y: i32| y as usize * m.w as usize + x as usize;
        assert!(m.starts.len() >= min_starts, "seed {seed}: {} starts", m.starts.len());
        for x in 0..w as i32 {
            assert_eq!(m.terrain[at(x, 0)], Terrain::DeepWater);
            assert_eq!(m.terrain[at(x, h as i32 - 1)], Terrain::DeepWater);
        }
        for y in 0..h as i32 {
            assert_eq!(m.terrain[at(0, y)], Terrain::DeepWater);
            assert_eq!(m.terrain[at(w as i32 - 1, y)], Terrain::DeepWater);
        }
        for (i, f) in m.feature.iter().enumerate() {
            let t = m.terrain[i];
            match f {
                Feature::None => {}
                Feature::Fish => assert_eq!(t, Terrain::Water),
                _ => assert!(t.buildable(), "seed {seed}: {f:?} on {t:?}"),
            }
        }
        // The lands with starts on them, and how many starts each has. Camps are nowhere else.
        let mut seen = vec![false; m.terrain.len()];
        let mut lands: Vec<(usize, usize)> = Vec::new();
        for s in &m.starts {
            if seen[at(s.x as i32, s.y as i32)] {
                continue;
            }
            let mut land = vec![(s.x as i32, s.y as i32)];
            seen[at(s.x as i32, s.y as i32)] = true;
            let mut k = 0;
            while k < land.len() {
                let (x, y) = land[k];
                for (dx, dy) in N4 {
                    let j = at(x + dx, y + dy);
                    if !seen[j] && m.terrain[j].move_cost().is_some() {
                        seen[j] = true;
                        land.push((x + dx, y + dy));
                    }
                }
                k += 1;
            }
            let on = m.starts.iter().filter(|s| land.contains(&(s.x as i32, s.y as i32)));
            lands.push((land.len(), on.count()));
        }
        match kind {
            MapKind::Continent | MapKind::Highlands => assert_eq!(lands.len(), 1, "seed {seed}: cut off {lands:?}"),
            MapKind::TwoLands => {
                assert_eq!(lands.len(), 2, "seed {seed}: {lands:?}");
                assert!(
                    lands.iter().all(|l| l.1 >= 2),
                    "seed {seed}: a lopsided world {lands:?}"
                );
            }
            MapKind::Islands => {
                assert!(lands.len() >= 3, "seed {seed}: {lands:?}");
                assert!(lands.iter().all(|l| l.0 >= 700), "seed {seed}: marooned {lands:?}");
                let crowd = lands.iter().map(|l| l.1).max().unwrap_or(0);
                assert!(crowd * 2 <= m.starts.len(), "seed {seed}: all on one island {lands:?}");
            }
        }
        for (k, a) in m.starts.iter().enumerate() {
            let (ax, ay) = (a.x as i32, a.y as i32);
            assert!(seen[at(ax, ay)], "seed {seed}: start {a:?} cut off");
            for b in &m.starts[..k] {
                assert!(dist(*a, *b) >= START_SPACING);
            }
            let mut n = [0; Feature::COUNT];
            let (mut trees, mut fertile) = (0, 0);
            for y in ay - 12..=ay + 12 {
                for x in ax - 12..=ax + 12 {
                    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                        continue;
                    }
                    let t = TilePos::new(x as u16, y as u16);
                    let (d, j) = (dist(*a, t), at(x, y));
                    if d <= 12.0 {
                        n[m.feature[j].index()] += 1;
                        trees += i32::from(m.feature[j].is_tree());
                        fertile += i32::from(m.terrain[j].fertility() >= 0.7);
                    }
                    if (x - ax).abs() <= 1 && (y - ay).abs() <= 1 {
                        assert!(m.terrain[j].buildable() && m.feature[j] == Feature::None);
                    }
                }
            }
            for f in [
                Feature::StoneDeposit,
                Feature::ClayDeposit,
                Feature::OreDeposit,
                Feature::Berries,
            ] {
                assert!(
                    n[f.index()] >= 3,
                    "seed {seed}: start {k} at {a:?} has {} {f:?}",
                    n[f.index()]
                );
            }
            assert!(trees >= 30, "seed {seed}: start {k} at {a:?} has {trees} trees");
            assert!(
                fertile >= 90,
                "seed {seed}: start {k} at {a:?} has {fertile} fertile tiles"
            );
        }
        for (kind, p) in &m.pois {
            // Islands have places of their own, but camps need to walk to their victims.
            let (x, y) = (p.x as i32, p.y as i32);
            assert!(m.terrain[at(x, y)].move_cost().is_some(), "{kind:?} unreachable");
            assert!(*kind != PoiKind::RaiderCamp || seen[at(x, y)], "{kind:?} on an island");
            if *kind == PoiKind::PirateCove {
                assert!(N4.iter().any(|(dx, dy)| m.terrain[at(x + dx, y + dy)].is_water()));
            }
            assert!(m.starts.iter().all(|s| dist(*s, *p) >= 7.0));
        }
        let camps = m.pois.iter().filter(|p| p.0 == PoiKind::RaiderCamp).count();
        assert!(camps >= 2);
        if w == 256 && kind == MapKind::Continent {
            assert!(
                isles(&m, &seen) >= 3,
                "seed {seed}: {} islands to settle",
                isles(&m, &seen)
            );
            assert!(
                m.pois.iter().any(|p| p.0 == PoiKind::PirateCove),
                "seed {seed}: no pirates"
            );
            assert!(m.pois.len() >= 32, "seed {seed}: {} pois", m.pois.len());
        }
    }

    #[test]
    fn default_size_is_fair() {
        for seed in 0..10 {
            check(seed, 256, 256, 24);
        }
    }

    #[test]
    fn other_sizes_work() {
        for seed in 0..6 {
            check(seed, 128, 128, 5);
            check(seed, 192, 160, 8);
        }
        check(3, 384, 384, 40);
    }

    #[test]
    fn every_kind_of_world_is_fair() {
        for seed in 0..8 {
            check_kind(MapKind::Highlands, seed, 256, 256, 16);
            check_kind(MapKind::TwoLands, seed, 256, 256, 16);
            check_kind(MapKind::Islands, seed, 256, 256, 12);
            check_kind(MapKind::Highlands, seed, 160, 160, 5);
            check_kind(MapKind::TwoLands, seed, 160, 160, 5);
            check_kind(MapKind::Islands, seed, 160, 160, 5);
        }
        check_kind(MapKind::Islands, 3, 384, 384, 30);
        check_kind(MapKind::TwoLands, 3, 384, 384, 30);
    }

    #[test]
    fn deterministic() {
        assert_eq!(generate(7, 160, 160), generate(7, 160, 160));
        assert_ne!(generate(7, 160, 160).terrain, generate(8, 160, 160).terrain);
    }

    /// `HM_MAP_DIR=/tmp/maps cargo test -p hm-sim render_maps -- --ignored` writes a PPM per seed.
    /// `HM_MAP_KIND=islands` draws another kind of world.
    #[test]
    #[ignore = "writes debug images"]
    fn render_maps() {
        let dir = std::env::var("HM_MAP_DIR").expect("HM_MAP_DIR");
        let kind = std::env::var("HM_MAP_KIND").ok().and_then(|k| MapKind::from_id(&k));
        let kind = kind.unwrap_or(MapKind::Continent);
        for seed in 0..9u64 {
            let t = std::time::Instant::now();
            let m = generate_kind(seed, 256, 256, kind);
            println!(
                "seed {seed}: {:?}, {} starts, {} pois",
                t.elapsed(),
                m.starts.len(),
                m.pois.len()
            );
            const S: usize = 4;
            let (w, h) = (m.w as usize, m.h as usize);
            let mut px = vec![[0u8; 3]; w * h * S * S];
            for (i, (t, f)) in m.terrain.iter().zip(&m.feature).enumerate() {
                let ground = match t {
                    Terrain::DeepWater => [38, 66, 110],
                    Terrain::Water => [72, 126, 170],
                    Terrain::Sand => [224, 204, 146],
                    Terrain::Marsh => [98, 118, 86],
                    Terrain::Savanna => [190, 178, 96],
                    Terrain::Grass => [118, 166, 82],
                    Terrain::Meadow => [150, 194, 88],
                    Terrain::Tundra => [158, 160, 134],
                    Terrain::Snow => [232, 238, 244],
                    Terrain::Hills => [142, 124, 92],
                    Terrain::Mountain => [92, 86, 92],
                };
                let mark = match f {
                    Feature::None | Feature::Stumps | Feature::Saplings | Feature::Charred | Feature::BeaverDam => {
                        ground
                    }
                    Feature::Forest => [52, 104, 52],
                    Feature::Pine => [34, 82, 70],
                    Feature::Palm => [92, 146, 50],
                    Feature::Berries => [206, 60, 110],
                    Feature::Reeds => [180, 200, 140],
                    Feature::StoneDeposit => [200, 200, 204],
                    Feature::OreDeposit => [214, 110, 50],
                    Feature::ClayDeposit => [180, 90, 70],
                    Feature::GoldDeposit => [255, 220, 40],
                    Feature::Fish => [190, 220, 240],
                };
                for k in 0..S * S {
                    let (x, y) = (i % w * S + k % S, i / w * S + k / S);
                    let inner = (1..S - 1).contains(&(k % S)) || (1..S - 1).contains(&(k / S));
                    px[y * w * S + x] = if inner { mark } else { ground };
                }
            }
            let mut dot = |p: TilePos, c: [u8; 3]| {
                for dy in 0..3 * S {
                    for dx in 0..3 * S {
                        px[((p.y as usize - 1) * S + dy) * w * S + (p.x as usize - 1) * S + dx] = c;
                    }
                }
            };
            for s in &m.starts {
                dot(*s, [255, 255, 255]);
            }
            for (k, p) in &m.pois {
                dot(
                    *p,
                    if *k == PoiKind::RaiderCamp {
                        [220, 20, 20]
                    } else if *k == PoiKind::PirateCove {
                        [0, 0, 0]
                    } else {
                        [150, 40, 200]
                    },
                );
            }
            let mut out = format!("P6 {} {} 255\n", w * S, h * S).into_bytes();
            out.extend(px.iter().flatten());
            std::fs::write(format!("{dir}/map{seed}.ppm"), out).unwrap();
        }
    }
}
