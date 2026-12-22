//! Trees are felled, and grow back. A tile that has lost its trees keeps a record of what grew there; building on it or
//! laying a road ends that.

use super::*;

/// Wood that comes out of one tile of trees.
const WOOD_PER_TREE: f32 = 130.0;
/// Lumberjacks leave this many standing within reach, so that no camp ever runs dry.
const KEEP: usize = 9;
const TREES: [Feature; 3] = [Feature::Forest, Feature::Pine, Feature::Palm];
/// Until stumps or ash sprout, and until saplings are trees.
const SPROUT: u64 = 3 * MINUTE;
const GROW: u64 = 5 * MINUTE;
/// How often woods are looked at, and foresters plant.
const LOOK: u64 = 2 * SECOND;
const PLANT: u64 = 24 * SECOND;
/// Woods a forester is content with.
const GROVE: usize = 44;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Woods {
    growing: BTreeMap<u32, Growth>,
    /// Silt and ash, and until when they lie.
    lying: BTreeMap<u32, u64>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Growth {
    /// What it will be in the end.
    tree: Feature,
    due: u64,
}

impl Woods {
    pub fn tiles(&self) -> impl Iterator<Item = u32> {
        self.growing.keys().chain(self.lying.keys()).copied()
    }
}

impl Sim {
    /// Work that takes something out of the land: called for each finished round of a lumber camp or hunting lodge.
    pub(crate) fn harvested(&mut self, id: BuildingId) {
        if self.wildness().is_none() {
            return;
        }
        let Some(b) = self.buildings.get(id.0) else { return };
        let (at, kind) = (b.center(), b.kind);
        if kind == BuildingKind::HuntingLodge {
            return self.bag(at);
        }
        let wood = b.def().recipe.map_or(0.0, |r| r.outputs[0].1);
        if !self.nature.rng.chance(wood / WOOD_PER_TREE) {
            return;
        }
        let trees: Vec<TilePos> = (self.land.disc(at, 6.0))
            .filter(|p| TREES.contains(&self.tile(*p).feature))
            .collect();
        if trees.len() <= KEEP {
            return;
        }
        // Roughly from the camp outwards, as people do who have to carry it.
        let far = |p: &TilePos| p.center().dist(at) + 2.5 * Self::grain(self.land.idx(*p), id.0);
        if let Some(p) = trees.into_iter().min_by(|a, b| far(a).total_cmp(&far(b))) {
            self.clear_trees(p, Feature::Stumps);
            self.refresh_sites(p.center());
        }
    }

    /// Takes the trees off a tile and leaves `rest`, from which they will grow back.
    pub(super) fn clear_trees(&mut self, p: TilePos, rest: Feature) {
        let i = self.land.idx(p);
        let was = self.land.tiles[i].feature;
        let tree = match self.nature.woods.growing.get(&(i as u32)) {
            Some(g) => g.tree,
            None if TREES.contains(&was) => was,
            None => return,
        };
        self.land.set_feature(p, rest);
        let due = self.tick + self.lifetime(SPROUT, i);
        self.nature.woods.growing.insert(i as u32, Growth { tree, due });
    }

    /// Not everything grows at the same pace.
    fn lifetime(&self, ticks: u64, i: usize) -> u64 {
        let slow = self.wildness().map_or(1.0, Wildness::regrowth);
        (ticks as f32 * slow * (0.75 + 0.5 * Self::grain(i, 77))) as u64
    }

    /// Lets something lie on a tile for a while.
    pub(super) fn strew(&mut self, p: TilePos, cover: Cover, ticks: u64) {
        let i = self.land.idx(p);
        self.land.set_cover(p, cover);
        let until = self.tick + (ticks as f32 * (0.8 + 0.4 * Self::grain(i, 5))) as u64;
        self.nature.woods.lying.insert(i as u32, until);
    }

    pub(super) fn woods_step(&mut self, _: Wildness) {
        let now = self.tick;
        if self.nature.woods.growing.is_empty() && self.nature.woods.lying.is_empty() {
            return self.plant();
        }
        let lodges: Vec<Pos> = (self.standing(BuildingKind::ForesterLodge))
            .filter(|b| b.operating())
            .map(Building::center)
            .collect();
        let reach = BuildingKind::ForesterLodge.def().radius + 0.5;
        let w = u32::from(self.land.w);
        let mut ripe = Vec::new();
        for (i, g) in &mut self.nature.woods.growing {
            if !lodges.is_empty() {
                let p = Pos::new((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
                if lodges.iter().any(|l| l.dist(p) <= reach) {
                    g.due = g.due.saturating_sub(2 * LOOK);
                }
            }
            if g.due <= now {
                ripe.push((*i, g.tree));
            }
        }
        let mut grown: Vec<Pos> = Vec::new();
        for (i, tree) in ripe {
            let p = self.land.pos_of(i as usize);
            let t = self.tile(p);
            if !t.feature.is_regrowing() || t.road || self.land.building_at(p).is_some() {
                self.nature.woods.growing.remove(&i);
                continue;
            }
            // Water and fire first.
            if matches!(t.cover, Cover::Flood | Cover::Fire) {
                continue;
            }
            if t.feature == Feature::Saplings {
                self.land.set_feature(p, tree);
                self.nature.woods.growing.remove(&i);
                // One look at the camps around is enough for trees that stand together.
                if !grown.iter().any(|q| q.dist(p.center()) < 1.5) {
                    grown.push(p.center());
                }
            } else {
                self.land.set_feature(p, Feature::Saplings);
                let due = now + self.lifetime(GROW, i as usize);
                self.nature.woods.growing.insert(i, Growth { tree, due });
            }
        }
        for p in grown {
            self.refresh_sites(p);
        }
        self.sweep();
        self.plant();
    }

    /// Rain and ploughs take care of old silt and ash.
    fn sweep(&mut self) {
        let now = self.tick;
        if !(now / SECOND).is_multiple_of(10) {
            return;
        }
        let gone: Vec<u32> = (self.nature.woods.lying.iter())
            .filter(|(_, until)| **until <= now)
            .map(|(i, _)| *i)
            .collect();
        let mut fields: Vec<Pos> = Vec::new();
        for i in gone {
            self.nature.woods.lying.remove(&i);
            let p = self.land.pos_of(i as usize);
            if matches!(self.tile(p).cover, Cover::Silt | Cover::Ash) {
                self.land.set_cover(p, Cover::None);
                if self.land.building_at(p).is_some() && !fields.iter().any(|f| f.dist(p.center()) < 3.0) {
                    fields.push(p.center());
                }
            }
        }
        for f in fields {
            self.refresh_fields(f, 3.0);
        }
    }

    /// Foresters put saplings on open ground around their lodges.
    fn plant(&mut self) {
        if !self.tick.saturating_sub(7).is_multiple_of(PLANT) {
            return;
        }
        let lodges: Vec<Pos> = (self.standing(BuildingKind::ForesterLodge))
            .filter(|b| b.operating())
            .map(Building::center)
            .collect();
        for at in lodges {
            let r = BuildingKind::ForesterLodge.def().radius;
            let woods = (self.land.disc(at, r))
                .filter(|p| {
                    let f = self.tile(*p).feature;
                    TREES.contains(&f) || f.is_regrowing()
                })
                .count();
            if woods >= GROVE {
                continue;
            }
            let free: Vec<TilePos> = (self.land.disc(at, r))
                .filter(|p| {
                    let t = self.tile(*p);
                    // A lane around every building, and nothing on roads.
                    let clear = |q: TilePos| self.land.building_at(q).is_none();
                    t.feature == Feature::None
                        && !t.road
                        && t.cover != Cover::Flood
                        && t.terrain.buildable()
                        && t.terrain != Terrain::Marsh
                        && clear(*p)
                        && self.land.edge(*p, 1).all(|q| clear(q) && !self.tile(q).road)
                })
                .collect();
            if free.is_empty() {
                continue;
            }
            // Beside other trees by preference, so that it becomes a wood and not a rash.
            let picks: Vec<TilePos> = (0..5).map(|_| free[self.nature.rng.below(free.len())]).collect();
            let company = |p: &TilePos| {
                (self.land.edge(*p, 1))
                    .filter(|q| {
                        let f = self.tile(*q).feature;
                        TREES.contains(&f) || f.is_regrowing()
                    })
                    .count()
            };
            if let Some(p) = picks.into_iter().max_by_key(company) {
                self.sow(p);
            }
        }
    }

    /// Saplings of whatever suits the ground.
    pub(super) fn sow(&mut self, p: TilePos) {
        let i = self.land.idx(p);
        let tree = match self.land.tiles[i].terrain {
            Terrain::Sand | Terrain::Savanna => Feature::Palm,
            Terrain::Tundra | Terrain::Snow | Terrain::Hills => Feature::Pine,
            _ => Feature::Forest,
        };
        self.land.set_feature(p, Feature::Saplings);
        let due = self.tick + self.lifetime(GROW, i);
        self.nature.woods.growing.insert(i as u32, Growth { tree, due });
    }

    /// Everything burnt or felled within a realm sprouts at once.
    pub(super) fn plant_the_ash(&mut self, civ: CivId) -> usize {
        let burnt: Vec<u32> = (self.nature.woods.growing.keys().copied())
            .filter(|i| {
                let t = &self.land.tiles[*i as usize];
                t.feature == Feature::Charred && t.owner.is_none_or(|o| o == civ)
            })
            .filter(|i| {
                let p = self.land.pos_of(*i as usize).center();
                self.nearest_town(civ, p)
                    .and_then(|t| self.buildings.get(t.0))
                    .is_some_and(|t| t.center().dist(p) < 30.0)
            })
            .collect();
        for i in &burnt {
            let p = self.land.pos_of(*i as usize);
            self.land.set_feature(p, Feature::Saplings);
            let due = self.tick + self.lifetime(GROW, *i as usize);
            if let Some(g) = self.nature.woods.growing.get_mut(i) {
                g.due = due;
            }
        }
        burnt.len()
    }

    /// A few bushes on burnt ground near a realm.
    pub(super) fn berries_in_the_ash(&mut self, civ: CivId, n: usize) {
        let burnt: Vec<u32> = (self.nature.woods.growing.keys().copied())
            .filter(|i| {
                let t = &self.land.tiles[*i as usize];
                t.feature == Feature::Charred && t.owner == Some(civ)
            })
            .collect();
        for _ in 0..n.min(burnt.len()) {
            let i = burnt[self.nature.rng.below(burnt.len())];
            let p = self.land.pos_of(i as usize);
            self.land.set_feature(p, Feature::Berries);
            self.nature.woods.growing.remove(&i);
            self.refresh_sites(p.center());
        }
    }
}
