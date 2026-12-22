use crate::state::Building;
use crate::table::Table;
use hm_content::*;
use hm_protocol::*;
use serde::{Deserialize, Serialize};

/// The tile grid plus which building stands where.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Land {
    pub w: u16,
    pub h: u16,
    pub tiles: Vec<Tile>,
    pub rev: u64,
    /// Building id + 1, or 0. Rebuilt on load.
    #[serde(skip)]
    occ: Vec<u32>,
    /// Which connected stretch of walkable ground each tile belongs to, ignoring buildings; 0 is not walkable.
    /// Depends on the tiles alone, so it is recomputed on load.
    #[serde(skip)]
    region: Vec<u16>,
    /// The same for connected stretches of water. Bridges are high enough to pass under.
    #[serde(skip)]
    sea: Vec<u16>,
    /// Tiles in each stretch of water.
    #[serde(skip)]
    sea_size: Vec<u32>,
    /// Water that touches land, corners included.
    #[serde(skip)]
    surf: Vec<bool>,
}

/// Water with fewer tiles than this is a lake or a pond, not the sea.
const SEA: u32 = 900;

impl Land {
    pub fn new(w: u16, h: u16, tiles: Vec<Tile>) -> Self {
        let n = tiles.len();
        let mut land = Self {
            w,
            h,
            tiles,
            rev: 1,
            occ: vec![0; n],
            region: Vec::new(),
            sea: Vec::new(),
            sea_size: Vec::new(),
            surf: Vec::new(),
        };
        land.refresh_regions();
        land
    }
    /// Must follow any change to what can be walked on: bridges and mountain passes.
    pub fn refresh_regions(&mut self) {
        self.region = self.flood(|t| t.road || t.terrain.move_cost().is_some());
        self.sea = self.flood(|t| t.terrain.is_water());
        self.sea_size = vec![0; 1 + usize::from(self.sea.iter().copied().max().unwrap_or(0))];
        for s in &self.sea {
            self.sea_size[usize::from(*s)] += 1;
        }
        let (w, h) = (i32::from(self.w), i32::from(self.h));
        self.surf = (0..self.tiles.len())
            .map(|i| {
                let p = self.pos_of(i);
                let dry = |(dx, dy): (i32, i32)| {
                    let (x, y) = (i32::from(p.x) + dx, i32::from(p.y) + dy);
                    (0..w).contains(&x) && (0..h).contains(&y) && self.sea[(y * w + x) as usize] == 0
                };
                self.sea[i] != 0 && (-1..=1).any(|dy| (-1..=1).any(|dx| dry((dx, dy))))
            })
            .collect();
    }
    /// Numbers the connected stretches of tiles that satisfy `is`, from 1. All other tiles get 0.
    fn flood(&self, is: impl Fn(&Tile) -> bool) -> Vec<u16> {
        let mut region = vec![0u16; self.tiles.len()];
        let walkable = |i: usize| is(&self.tiles[i]);
        let mut next = 0u16;
        let mut open = Vec::new();
        for start in 0..region.len() {
            if region[start] != 0 || !walkable(start) {
                continue;
            }
            // Beyond 65 535 islands the rest share a number, which only costs some path searches.
            next = next.saturating_add(1);
            region[start] = next;
            open.push(start);
            while let Some(i) = open.pop() {
                for q in self.edge(self.pos_of(i), 1) {
                    let j = self.idx(q);
                    if region[j] == 0 && walkable(j) {
                        region[j] = next;
                        open.push(j);
                    }
                }
            }
        }
        region
    }
    /// Whether a ship could sail from one tile to the other.
    pub fn sea_joined(&self, a: TilePos, b: TilePos) -> bool {
        self.has(a) && self.has(b) && self.sea[self.idx(a)] != 0 && self.sea[self.idx(a)] == self.sea[self.idx(b)]
    }
    pub fn surf(&self, p: TilePos) -> bool {
        self.has(p) && self.surf[self.idx(p)]
    }
    /// Water that leads out to sea.
    pub fn open_water(&self, p: TilePos) -> bool {
        let id = if self.has(p) { self.sea[self.idx(p)] } else { 0 };
        id != 0 && self.sea_size[usize::from(id)] >= SEA
    }
    /// The first sea tile beside a building, if it stands on the coast.
    pub fn berth(&self, at: TilePos, size: u32) -> Option<TilePos> {
        self.edge(at, size).find(|p| self.open_water(*p))
    }
    /// Whether two tiles could be connected on foot if no building stood in the way.
    pub fn joined(&self, a: TilePos, b: TilePos) -> bool {
        self.has(a)
            && self.has(b)
            && self.region[self.idx(a)] != 0
            && self.region[self.idx(a)] == self.region[self.idx(b)]
    }
    /// Steps along the sides of tiles to `goal` over walkable ground, ignoring buildings, or over water if `afloat`.
    /// `u32::MAX` where unknown: the search ends once it reaches `from`.
    pub fn steps_to(&self, goal: TilePos, from: TilePos, afloat: bool) -> Vec<u32> {
        let region = if afloat { &self.sea } else { &self.region };
        let mut steps = vec![u32::MAX; self.tiles.len()];
        let (start, end) = (self.idx(goal), self.idx(from));
        steps[start] = 0;
        let mut open = std::collections::VecDeque::from([start]);
        while let Some(i) = open.pop_front() {
            if i == end {
                break;
            }
            for q in self.edge(self.pos_of(i), 1) {
                let j = self.idx(q);
                if steps[j] == u32::MAX && region[j] != 0 {
                    steps[j] = steps[i] + 1;
                    open.push_back(j);
                }
            }
        }
        steps
    }
    /// The tile `n` steps further along a shortest way found by [`Self::steps_to`], or its end if that is nearer.
    pub fn downhill(&self, steps: &[u32], from: TilePos, goal: TilePos, n: usize) -> TilePos {
        let next = |p: &TilePos| {
            let here = steps[self.idx(*p)];
            // Many ways are equally short in steps; the one closest to the straight line is shortest on foot.
            self.edge(*p, 1)
                .filter(|q| steps[self.idx(*q)] < here)
                .min_by_key(|q| u32::from(q.x.abs_diff(goal.x)).pow(2) + u32::from(q.y.abs_diff(goal.y)).pow(2))
        };
        std::iter::successors(Some(from), next)
            .take(n + 1)
            .last()
            .unwrap_or(from)
    }
    pub fn rebuild_occupancy(&mut self, buildings: &Table<Building>) {
        self.occ = vec![0; self.tiles.len()];
        for b in buildings.iter() {
            self.occupy(b.at, b.size(), Some(b.id));
        }
    }
    pub fn has(&self, p: TilePos) -> bool {
        p.x < self.w && p.y < self.h
    }
    pub fn idx(&self, p: TilePos) -> usize {
        p.y as usize * self.w as usize + p.x as usize
    }
    pub fn pos_of(&self, i: usize) -> TilePos {
        TilePos::new((i % self.w as usize) as u16, (i / self.w as usize) as u16)
    }
    pub fn get(&self, p: TilePos) -> Option<&Tile> {
        self.has(p).then(|| &self.tiles[self.idx(p)])
    }
    pub fn building_at(&self, p: TilePos) -> Option<BuildingId> {
        if !self.has(p) {
            return None;
        }
        self.occ[self.idx(p)].checked_sub(1).map(BuildingId)
    }
    pub fn occupy(&mut self, at: TilePos, size: u32, id: Option<BuildingId>) {
        for p in self.square(at, size) {
            let i = self.idx(p);
            self.occ[i] = id.map_or(0, |b| b.0 + 1);
        }
    }
    /// Tiles of a footprint that lie on the map.
    pub fn square(&self, at: TilePos, size: u32) -> impl Iterator<Item = TilePos> + use<> {
        let (x0, y0) = (u32::from(at.x), u32::from(at.y));
        let (x1, y1) = ((x0 + size).min(u32::from(self.w)), (y0 + size).min(u32::from(self.h)));
        (y0..y1).flat_map(move |y| (x0..x1).map(move |x| TilePos::new(x as u16, y as u16)))
    }
    /// Tiles whose centres are within `r` of `c`.
    pub fn disc(&self, c: Pos, r: f32) -> impl Iterator<Item = TilePos> + use<> {
        let x0 = (c.x - r).max(0.0) as u16;
        let y0 = (c.y - r).max(0.0) as u16;
        let x1 = ((c.x + r).max(0.0) as u16).min(self.w.saturating_sub(1));
        let y1 = ((c.y + r).max(0.0) as u16).min(self.h.saturating_sub(1));
        (y0..=y1)
            .flat_map(move |y| (x0..=x1).map(move |x| TilePos::new(x, y)))
            .filter(move |t| t.center().dist(c) <= r)
    }
    /// The ring of tiles just outside a footprint, corners excluded.
    pub fn edge(&self, at: TilePos, size: u32) -> impl Iterator<Item = TilePos> + use<> {
        let (x, y, s) = (i32::from(at.x), i32::from(at.y), size as i32);
        let (w, h) = (i32::from(self.w), i32::from(self.h));
        (0..s)
            .flat_map(move |i| [(x + i, y - 1), (x + i, y + s), (x - 1, y + i), (x + s, y + i)])
            .filter(move |&(x, y)| x >= 0 && y >= 0 && x < w && y < h)
            .map(|(x, y)| TilePos::new(x as u16, y as u16))
    }
    pub fn set_feature(&mut self, p: TilePos, f: Feature) {
        let i = self.idx(p);
        if self.tiles[i].feature != f {
            self.tiles[i].feature = f;
            self.rev += 1;
        }
    }
    pub fn set_cover(&mut self, p: TilePos, cover: Cover) {
        let i = self.idx(p);
        if self.tiles[i].cover != cover {
            self.tiles[i].cover = cover;
            self.rev += 1;
        }
    }
    pub fn set_road(&mut self, p: TilePos, road: bool) {
        let i = self.idx(p);
        if self.tiles[i].road != road {
            self.tiles[i].road = road;
            self.rev += 1;
        }
    }
    /// How well the surroundings suit `kind`, before season and bonuses. `None` if it cannot work here at all.
    pub fn site_quality(&self, kind: BuildingKind, at: TilePos) -> Option<f32> {
        let def = kind.def();
        let c = center(at, def.size);
        match def.site {
            Site::Any => Some(1.0),
            Site::Near {
                features,
                radius,
                ideal,
            } => {
                let n = self.count(c, radius as f32 + def.size as f32 / 2.0, features);
                (n > 0).then(|| (n as f32 / ideal as f32).min(1.0))
            }
            Site::Fertile => {
                let sum: f32 = self
                    .square(at, def.size)
                    .map(|p| self.tiles[self.idx(p)].fertility())
                    .sum();
                (sum > 0.0).then_some(sum / (def.size * def.size) as f32)
            }
            Site::Shore => {
                let wet = |p: TilePos| self.tiles[self.idx(p)].terrain.is_water();
                if !self.edge(at, def.size).any(wet)
                    || kind == BuildingKind::Shipyard && self.berth(at, def.size).is_none()
                {
                    return None;
                }
                if kind == BuildingKind::Fishery {
                    let fish = self.count(c, def.radius, &[Feature::Fish]);
                    Some((0.5 + 0.2 * fish as f32).min(1.3))
                } else {
                    Some(1.0)
                }
            }
        }
    }
    /// Side yield: gold for mines, flax for foragers. 0..1
    pub fn side_quality(&self, kind: BuildingKind, at: TilePos) -> f32 {
        let c = center(at, kind.def().size);
        match kind {
            BuildingKind::Mine => (self.count(c, 4.0, &[Feature::GoldDeposit]) as f32 / 3.0).min(1.0),
            BuildingKind::Forager => (self.count(c, 6.0, &[Feature::Reeds]) as f32 / 5.0).min(1.0),
            _ => 0.0,
        }
    }
    pub fn count(&self, c: Pos, r: f32, features: &[Feature]) -> usize {
        self.disc(c, r)
            .filter(|p| features.contains(&self.tiles[self.idx(*p)].feature))
            .count()
    }
}

pub(crate) fn center(at: TilePos, size: u32) -> Pos {
    Pos::new(f32::from(at.x) + size as f32 / 2.0, f32::from(at.y) + size as f32 / 2.0)
}

/// Distance from `p` to the edge of a footprint; 0 inside.
pub(crate) fn gap(p: Pos, at: TilePos, size: u32) -> f32 {
    let (x, y, s) = (f32::from(at.x), f32::from(at.y), size as f32);
    let dx = (x - p.x).max(p.x - x - s).max(0.0);
    let dy = (y - p.y).max(p.y - y - s).max(0.0);
    dx.hypot(dy)
}
