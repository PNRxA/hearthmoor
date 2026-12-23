//! Herds, packs and families, each a single thing with a number of heads, and the few beasts with a name.
//!
//! Everyone moves in straight legs (`Walk`) that are fixed when they begin, so that nothing has to be moved every tick
//! and the client can work out by itself where a herd is.

use super::*;
use std::collections::BTreeSet;

/// Tiles of map for each herd.
const RANGE: usize = 1050;
/// Tracks a legendary beast leaves behind before the wind takes the oldest.
const TRAIL: usize = 14;
/// When each of the legendary beasts first shows itself.
const STIR: [u64; Legend::COUNT] = [14 * MINUTE, 26 * MINUTE, 38 * MINUTE, 20 * MINUTE, 32 * MINUTE];
/// A realm that has just seen one does not count the next glimpse.
const GLIMPSE: u64 = 100 * SECOND;
const STROLL: f32 = 0.5;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Herd {
    id: u32,
    pub kind: Beast,
    heads: f32,
    leg: Walk,
    /// The middle of where they roam.
    home: u32,
    /// Wolves that have run out of patience, until when. Then they rest until the second tick.
    bold: u64,
    calm: u64,
    /// Beavers: where their dam is.
    dam: Option<u32>,
    /// Invited to stay.
    settled: bool,
}

#[cfg(test)]
impl Herd {
    pub fn place(&mut self, at: TilePos, i: u32) {
        (self.leg, self.home, self.heads) = (Walk::resting(at), i, 4.0);
    }
    pub fn dams(&mut self, at: TilePos, i: u32, settled: bool) {
        self.place(at, i);
        (self.dam, self.settled) = (Some(i), settled);
    }
    pub fn embolden(&mut self, until: u64) {
        (self.bold, self.settled) = (until, true);
    }
}

impl Herd {
    pub fn check(&self, on_map: &impl Fn(&u32) -> bool) -> bool {
        on_map(&self.home) && self.dam.iter().all(on_map)
    }
}

/// The story of a legendary beast so far.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Tale {
    pub legend: Legend,
    pub fate: LegendFate,
    pub by: Option<CivId>,
    pub leg: Walk,
    pub home: u32,
    pub stirs: u64,
    /// When it looks for another part of the world.
    pub moves: u64,
    trail: Vec<u32>,
    /// By realm: how often it was seen, when that counts again, and where it was last.
    seen: BTreeMap<u16, (u8, u64, u32)>,
}

impl Tale {
    pub fn check(&self, on_map: &impl Fn(&u32) -> bool, known: &impl Fn(u16) -> bool) -> bool {
        std::iter::once(&self.home).chain(&self.trail).all(on_map)
            && self.by.is_none_or(|c| known(c.0))
            && self.seen.iter().all(|(c, s)| known(*c) && on_map(&s.2))
    }
    fn about(&self) -> bool {
        !matches!(self.fate, LegendFate::Hunted)
    }
}

impl Sim {
    fn rest_at(&self, i: usize) -> Walk {
        Walk::resting(self.land.pos_of(i))
    }

    // -- herds --

    pub(super) fn release_herds(&mut self) {
        let n = self.land.tiles.len() / RANGE;
        for k in 0..n {
            let kind = match k % 8 {
                0 | 3 | 5 => Beast::Deer,
                1 | 6 => Beast::Boar,
                2 => Beast::Wolves,
                4 => Beast::Bears,
                _ => Beast::Beavers,
            };
            let Some(home) = self.find_range(kind) else { continue };
            let heads = f32::from(kind.def().herd) * self.nature.rng.range(0.55, 1.0);
            self.release(kind, home, heads);
        }
    }

    pub(super) fn release(&mut self, kind: Beast, home: usize, heads: f32) {
        self.nature.next_id += 1;
        let herd = Herd {
            id: self.nature.next_id,
            kind,
            heads,
            leg: self.rest_at(home),
            home: home as u32,
            bold: 0,
            calm: 0,
            dam: None,
            settled: false,
        };
        self.nature.herds.push(herd);
    }

    /// Somewhere wild that suits a kind of beast.
    fn find_range(&mut self, kind: Beast) -> Option<usize> {
        for _ in 0..90 {
            let i = match kind {
                Beast::Beavers if self.nature.fresh.is_empty() => return None,
                Beast::Beavers => {
                    // The bank beside a random stretch of fresh water.
                    let k = self.nature.rng.below(self.nature.fresh.len());
                    let p = self.land.pos_of(self.nature.fresh[k] as usize);
                    let bank = self.land.edge(p, 1).find(|q| !self.tile(*q).terrain.is_water());
                    match bank {
                        Some(q) => self.land.idx(q),
                        None => continue,
                    }
                }
                _ => self.nature.rng.below(self.land.tiles.len()),
            };
            let p = self.land.pos_of(i);
            let trees = || {
                self.land
                    .count(p.center(), 4.0, &[Feature::Forest, Feature::Pine, Feature::Palm])
            };
            let near = |r: f32| self.buildings.iter().any(|b| b.center().dist(p.center()) < r);
            let fits = self.roams(kind, p, false)
                && match kind {
                    Beast::Deer => !near(7.0),
                    Beast::Boar => trees() >= 8 && !near(9.0),
                    Beast::Wolves => !near(20.0),
                    Beast::Bears => trees() >= 18 && !near(12.0),
                    Beast::Beavers => trees() >= 5 && !near(6.0) && !self.has_beavers(p.center(), 26.0),
                };
            if fits {
                return Some(i);
            }
        }
        None
    }

    fn has_beavers(&self, p: Pos, r: f32) -> bool {
        (self.nature.herds.iter())
            .any(|h| h.kind == Beast::Beavers && self.land.pos_of(h.home as usize).center().dist(p) < r)
    }

    /// Whether a kind of beast would set foot on a tile, and if `there`, stay on it.
    fn roams(&self, kind: Beast, p: TilePos, there: bool) -> bool {
        let Some(t) = self.land.get(p) else { return false };
        if t.terrain.move_cost().is_none()
            || self.land.building_at(p).is_some()
            || matches!(t.cover, Cover::Flood | Cover::Fire)
        {
            return false;
        }
        if !there {
            return true;
        }
        let tree = t.feature.is_tree();
        match kind {
            Beast::Deer if self.season() == Season::Winter => tree,
            Beast::Deer => !tree && !t.road && t.terrain != Terrain::Sand,
            Beast::Boar | Beast::Bears => tree,
            Beast::Wolves => tree || matches!(t.terrain, Terrain::Hills | Terrain::Tundra | Terrain::Snow),
            Beast::Beavers => self.land.edge(p, 1).any(|q| self.tile(q).terrain.is_water()),
        }
    }

    /// Sends a herd on its way if nothing blocks the line. Straight lines are all they know.
    fn herd_leg(&self, kind: Beast, from: Pos, to: Pos, speed: f32) -> Option<Walk> {
        let steps = from.dist(to).ceil().max(1.0) as usize;
        let clear = (1..=steps).all(|k| {
            let t = k as f32 / steps as f32;
            let p = Pos::new(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
            self.roams(kind, p.tile(), false)
        });
        clear.then(|| Walk {
            from: from.tile(),
            to: to.tile(),
            since: self.tick,
            speed,
        })
    }

    pub(super) fn herds_step(&mut self, wild: Wildness) {
        // Troubles that beasts cause are worked out anew every second, like those of the weather.
        let mut herds = std::mem::take(&mut self.nature.herds);
        let beat = self.tick / SECOND;
        for (k, h) in herds.iter_mut().enumerate() {
            let turn = beat + k as u64;
            if turn.is_multiple_of(60) {
                self.herd_minute(h, wild);
            }
            if h.kind == Beast::Wolves {
                self.prowl(h, wild, turn);
            } else if turn.is_multiple_of(3) {
                self.graze(h);
            }
            if h.kind == Beast::Bears {
                self.growl(h);
            }
        }
        self.nature.herds = herds;
    }

    fn graze(&mut self, h: &mut Herd) {
        if h.leg.part(self.tick as f64) < 1.0 || !self.nature.rng.chance(0.16) {
            return;
        }
        let here = h.leg.pos(self.tick as f64);
        let home = self.land.pos_of(h.home as usize).center();
        let r = if h.kind == Beast::Beavers { 4.0 } else { 7.0 };
        let (dx, dy) = (self.nature.rng.range(-r, r), self.nature.rng.range(-r, r));
        let Some(to) = self.on_map(Pos::new(home.x + dx, home.y + dy)) else {
            return;
        };
        if self.roams(h.kind, to.tile(), true)
            && let Some(leg) = self.herd_leg(h.kind, here, to, h.kind.def().speed)
        {
            h.leg = leg;
        }
    }

    /// Births, moves, and beavers at work.
    fn herd_minute(&mut self, h: &mut Herd, wild: Wildness) {
        let most = f32::from(h.kind.def().herd);
        h.heads += 0.09 * h.heads.max(1.0) * (1.0 - h.heads / most);
        let home = self.land.pos_of(h.home as usize);
        let built = (self.buildings.iter()).any(|b| b.center().dist(home.center()) < 5.0);
        // Hunted out or built over, they look for quieter parts.
        if h.heads < 1.2 || built && !h.settled {
            if let Some(d) = h.dam.take() {
                self.land.set_feature(self.land.pos_of(d as usize), Feature::None);
            }
            if let Some(i) = self.find_range(h.kind) {
                h.home = i as u32;
                h.leg = self.rest_at(i);
                h.heads = h.heads.max(0.35 * most);
            }
            return;
        }
        if h.kind == Beast::Beavers {
            self.gnaw(h);
        } else if self.nature.rng.chance(0.12) {
            // They shift a little all the time.
            let (dx, dy) = (self.nature.rng.range(-9.0, 9.0), self.nature.rng.range(-9.0, 9.0));
            let c = home.center();
            if let Some(p) = self.on_map(Pos::new(c.x + dx, c.y + dy)).map(Pos::tile)
                && self.roams(h.kind, p, true)
                && !(self.buildings.iter()).any(|b| b.center().dist(p.center()) < 8.0)
            {
                h.home = self.land.idx(p) as u32;
            }
        }
        if h.kind == Beast::Wolves && self.season() == Season::Winter && h.calm <= self.tick {
            let hunger = 0.22 * wild.bite();
            if self.tick > FIRST_DANGER && self.nature.rng.chance(hunger) {
                h.bold = self.tick + 90 * SECOND;
            }
        }
    }

    fn gnaw(&mut self, h: &mut Herd) {
        if h.dam.is_some() || self.season() == Season::Winter || !self.nature.rng.chance(0.3) {
            return;
        }
        let home = self.land.pos_of(h.home as usize).center();
        let spot = (self.land.disc(home, 6.0))
            .filter(|p| {
                let t = self.tile(*p);
                t.terrain == Terrain::Water && t.feature == Feature::None && !t.road
            })
            .filter(|p| self.nature.fresh.binary_search(&(self.land.idx(*p) as u32)).is_ok())
            // Where the stream is narrow: the most land around.
            .max_by_key(|p| {
                let dry = self.land.disc(p.center(), 1.6);
                let dry = dry.filter(|q| !self.tile(*q).terrain.is_water()).count();
                (dry, std::cmp::Reverse(self.land.idx(*p)))
            });
        let Some(p) = spot else { return };
        self.land.set_feature(p, Feature::BeaverDam);
        h.dam = Some(self.land.idx(p) as u32);
        let near = (self.land.disc(p.center(), 5.0))
            .filter(|q| self.tile(*q).feature.is_tree())
            .min_by(|a, b| a.center().dist(p.center()).total_cmp(&b.center().dist(p.center())));
        if let Some(q) = near {
            self.clear_trees(q, Feature::Stumps);
            self.refresh_sites(q.center());
        }
        // Those who were asked to stay may mend what is theirs.
        if let Some(o) = self.dam_owner(p.center()).filter(|_| !h.settled) {
            self.ask(usize::from(o.0), Dilemma::DamAcrossTheStream);
        }
    }

    /// A dam near a place, which takes the edge off floods.
    pub(super) fn dammed(&self, p: Pos, r: f32) -> bool {
        (self.nature.herds.iter())
            .filter_map(|h| h.dam)
            .any(|d| self.land.pos_of(d as usize).center().dist(p) < r)
    }

    /// The realm whose town a dam is nearest to.
    fn dam_owner(&self, dam: Pos) -> Option<CivId> {
        (self.buildings.iter())
            .filter(|b| b.is_town() && b.done && b.center().dist(dam) < 24.0)
            .min_by(|a, b| a.center().dist(dam).total_cmp(&b.center().dist(dam)))
            .map(|b| b.owner)
    }

    /// The herd with a dam near a realm's towns that nobody has decided about.
    pub(super) fn dam_in_question(&self, civ: CivId) -> Option<usize> {
        let open = |h: &Herd| {
            let dam = h.dam.filter(|_| !h.settled);
            dam.is_some_and(|d| self.dam_owner(self.land.pos_of(d as usize).center()) == Some(civ))
        };
        self.nature.herds.iter().position(open)
    }

    /// The beavers whose dam was on this tile have to begin again.
    pub(crate) fn dam_breaks(&mut self, at: TilePos) {
        let i = self.land.idx(at) as u32;
        for h in self.nature.herds.iter_mut().filter(|h| h.dam == Some(i)) {
            h.dam = None;
        }
    }

    /// What becomes of the beavers a realm was asked about. False if they are gone.
    pub(super) fn beavers_of(&mut self, civ: CivId, stay: bool) -> bool {
        let Some(k) = self.dam_in_question(civ) else {
            return false;
        };
        let h = &mut self.nature.herds[k];
        if stay {
            h.settled = true;
        } else {
            let dam = h.dam.take();
            // They will turn up elsewhere.
            h.heads = 1.0;
            if let Some(d) = dam {
                self.land.set_feature(self.land.pos_of(d as usize), Feature::None);
            }
        }
        // One question at a time. The next family's dam is the next one.
        if self.dam_in_question(civ).is_some() {
            self.ask(usize::from(civ.0), Dilemma::DamAcrossTheStream);
        }
        true
    }

    /// Whether anyone near `p` would see wolves off on behalf of a realm.
    fn guarded(&self, civ: CivId, p: Pos) -> bool {
        let posts = |k| {
            use BuildingKind::*;
            matches!(k, Watchtower | HuntingLodge | Barracks | ArcheryRange | Stable)
        };
        let post = |b: &Building| b.owner == civ && b.done && posts(b.kind) && b.center().dist(p) < 10.0;
        self.buildings.iter().any(post)
            || (self.cells.near(p, 7.0))
                .filter_map(|i| self.units[..].get(i))
                .any(|u| u.owner == Some(civ) && u.kind.is_military() && !u.kind.is_ship() && u.pos.dist(p) < 7.0)
    }

    fn wolf_friend(&self, civ: CivId) -> bool {
        let tale = |t: &Tale| t.legend == Legend::PaleWinter && t.by == Some(civ) && t.fate != LegendFate::Hunted;
        self.nature.tales.iter().any(tale)
    }

    /// Hungry wolves look for sheep, and for carts with cheese in them.
    fn prowl(&mut self, h: &mut Herd, wild: Wildness, turn: u64) {
        let now = self.tick;
        if h.bold <= now {
            if turn.is_multiple_of(3) {
                self.graze(h);
            }
            return;
        }
        let here = h.leg.pos(now as f64);
        let fair = |s: &Self, c: CivId| {
            let civ = &s.civs[usize::from(c.0)];
            civ.protected_until <= now && !civ.fallen && !s.wolf_friend(c)
        };
        // Somebody with a spear has noticed.
        let near: BTreeSet<CivId> = (self.buildings.iter())
            .filter(|b| b.done && b.center().dist(here) < 10.0)
            .map(|b| b.owner)
            .collect();
        // Sheep, and whoever looks after them.
        let flock = (0..self.buildings.len())
            .filter(|&i| {
                let b = &self.buildings[i];
                b.kind == BuildingKind::Pasture && b.done && b.center().dist(here) < 5.5 && fair(self, b.owner)
            })
            .min_by(|&a, &b| {
                let d = |i: usize| self.buildings[i].center().dist(here);
                d(a).total_cmp(&d(b))
            });
        let shepherd = flock
            .map(|i| &self.buildings[i])
            .filter(|b| self.guarded(b.owner, b.center()))
            .map(|b| b.owner);
        if let Some(c) = near.into_iter().find(|c| self.guarded(*c, here)).or(shepherd) {
            h.bold = 0;
            h.calm = now + 4 * MINUTE;
            h.heads = (h.heads - 0.5).max(2.0);
            let home = self.land.pos_of(h.home as usize).center();
            if let Some(leg) = self.herd_leg(h.kind, here, home, 1.3) {
                h.leg = leg;
            }
            let text = "Wolves came down from the hills, met your people, and reconsidered.";
            self.nag(c, Nag::Wolves, 240, NoticeKind::Good, text.into(), Some(here.tile()));
            return;
        }
        if let Some(i) = flock {
            let b = &mut self.buildings[i];
            b.trouble = Some(Trouble::Wolves);
            b.strain = b.strain.min(1.0 - 0.5 * wild.bite().min(1.4));
            let (owner, at) = (b.owner, b.at);
            let text = "Wolves are among your sheep. Send soldiers, or build a watchtower or a hunting lodge nearby.";
            self.nag(owner, Nag::Wolves, 240, NoticeKind::Warning, text.into(), Some(at));
            return;
        }
        // A caravan passing by drops something and runs.
        let cart = (self.units.iter())
            .filter(|u| u.route.is_some() && !u.kind.is_ship() && u.pos.dist(here) < 4.0)
            .find_map(|u| u.owner.filter(|o| fair(self, *o)).map(|o| (o, u.pos)));
        if let Some((o, at)) = cart {
            let civ = &mut self.civs[usize::from(o.0)];
            let toll = (8.0 + civ.pop as f32 * 0.1).min(civ.has(Resource::Gold) * 0.05) * wild.bite();
            let toll = civ.take(Resource::Gold, toll.round());
            h.bold = 0;
            h.calm = now + 5 * MINUTE;
            let text = format!("Wolves followed a caravan until it threw them the cheese: -{toll:.0} gold.");
            self.nag(o, Nag::Wolves, 240, NoticeKind::Warning, text, Some(at.tile()));
            return;
        }
        if h.leg.part(now as f64) < 1.0 {
            return;
        }
        // Down to the nearest sheep, or up and down the edge of the woods.
        let goal = (self.buildings.iter())
            .filter(|b| b.kind == BuildingKind::Pasture && b.done && b.center().dist(here) < 34.0)
            .filter(|b| fair(self, b.owner) && !self.guarded(b.owner, b.center()))
            .min_by(|a, b| a.center().dist(here).total_cmp(&b.center().dist(here)))
            .map(Building::center);
        let (dx, dy) = (self.nature.rng.range(-4.5, 4.5), self.nature.rng.range(-4.5, 4.5));
        let goal = goal.unwrap_or(here);
        // Around whatever is in the way, a leg at a time.
        let d = goal.dist(here).max(0.1);
        let k = (9.0 / d).min(1.0);
        let step = Pos::new(here.x + (goal.x - here.x) * k + dx, here.y + (goal.y - here.y) * k + dy);
        if let Some(to) = self.on_map(step)
            && let Some(leg) = self.herd_leg(h.kind, here, to, 1.1)
        {
            h.leg = leg;
        }
    }

    /// People who fell trees beside a bear keep looking over their shoulders.
    fn growl(&mut self, h: &Herd) {
        let here = h.leg.pos(self.tick as f64);
        let work = |k| {
            use BuildingKind::*;
            matches!(k, LumberCamp | Forager | ForesterLodge)
        };
        for i in 0..self.buildings.len() {
            let b = &self.buildings[i];
            if !work(b.kind) || !b.done || b.center().dist(here) > 5.0 {
                continue;
            }
            let (owner, at) = (b.owner, b.at);
            let sheltered = self.civs[usize::from(owner.0)].protected_until > self.tick;
            if sheltered || self.guarded(owner, b.center()) {
                continue;
            }
            let b = &mut self.buildings[i];
            b.trouble = Some(Trouble::Bears);
            b.strain = b.strain.min(0.85);
            let text = "There is a bear near one of your camps. A hunting lodge or a few soldiers would settle it.";
            self.nag(owner, Nag::Bears, 900, NoticeKind::Info, text.into(), Some(at));
        }
    }

    /// How much there is to hunt around a lodge: 0.35 with nothing about, up to 1.3.
    pub(crate) fn game_near(&self, at: Pos) -> f32 {
        if self.wildness().is_none() {
            return 1.0;
        }
        let r = BuildingKind::HuntingLodge.def().radius;
        let game: f32 = (self.nature.herds.iter())
            .filter(|h| h.kind.def().game > 0.0)
            .filter(|h| h.leg.pos(self.tick as f64).dist(at) <= r)
            .map(|h| h.heads * h.kind.def().game)
            .sum();
        (0.35 + game / 10.0).min(1.3)
    }

    /// Hunters bring something down.
    pub(super) fn bag(&mut self, at: Pos) {
        let r = BuildingKind::HuntingLodge.def().radius;
        let now = self.tick;
        let prey = (self.nature.herds.iter_mut())
            .filter(|h| h.kind.def().game > 0.0 && h.heads > 2.0)
            .filter(|h| h.leg.pos(now as f64).dist(at) <= r)
            .max_by(|a, b| a.heads.total_cmp(&b.heads));
        if let Some(h) = prey {
            h.heads -= 0.07;
        }
    }

    pub(super) fn herd_views(&self, civ: CivId) -> Vec<HerdView> {
        (self.nature.herds.iter())
            .filter(|h| self.can_see(civ, h.leg.pos(self.tick as f64).tile()))
            .map(|h| HerdView {
                id: h.id,
                kind: h.kind,
                heads: h.heads.round().max(1.0) as u8,
                walk: h.leg,
                bold: h.bold > self.tick,
            })
            .collect()
    }

    /// Shoals follow the seasons: some of them swim a little way.
    pub(super) fn fish_move(&mut self) {
        let shoals: Vec<TilePos> = (0..self.land.tiles.len())
            .filter(|i| self.land.tiles[*i].feature == Feature::Fish)
            .map(|i| self.land.pos_of(i))
            .collect();
        let mut moved: Vec<Pos> = Vec::new();
        for p in shoals {
            if !self.nature.rng.chance(0.35) {
                continue;
            }
            let near: Vec<TilePos> = (self.land.disc(p.center(), 2.9))
                .filter(|q| {
                    let t = self.tile(*q);
                    t.terrain == Terrain::Water && t.feature == Feature::None && !t.road && self.land.sea_joined(p, *q)
                })
                .collect();
            if near.is_empty() {
                continue;
            }
            let q = near[self.nature.rng.below(near.len())];
            self.land.set_feature(p, Feature::None);
            self.land.set_feature(q, Feature::Fish);
            if !moved.iter().any(|m| m.dist(p.center()) < 6.0) {
                moved.push(p.center());
            }
        }
        for b in self.buildings.iter_mut().filter(|b| b.kind == BuildingKind::Fishery) {
            if moved.iter().any(|m| m.dist(b.center()) < 16.0) {
                b.site = self.land.site_quality(b.kind, b.at).unwrap_or(0.5);
            }
        }
    }

    // -- beasts with names --

    pub(super) fn write_tales(&mut self) {
        for l in Legend::ALL {
            let Some(i) = self.haunt(*l, None) else { continue };
            let late = self.nature.rng.range(0.0, 5.0) * MINUTE as f32;
            self.nature.tales.push(Tale {
                legend: *l,
                fate: LegendFate::Wild,
                by: None,
                leg: self.rest_at(i),
                home: i as u32,
                stirs: STIR[l.index()] + late as u64,
                moves: 0,
                trail: Vec::new(),
                seen: BTreeMap::new(),
            });
        }
    }

    fn haunts(&self, l: Legend, p: TilePos) -> bool {
        let Some(t) = self.land.get(p) else { return false };
        if l == Legend::AuntieFathom {
            return t.terrain.is_water() && !t.road && self.land.open_water(p) && !self.land.surf(p);
        }
        t.terrain.move_cost().is_some()
            && self.land.building_at(p).is_none()
            && !matches!(t.cover, Cover::Flood | Cover::Fire)
    }

    /// A place for a legendary beast to be: anywhere wild, or some way outside a town.
    pub(super) fn haunt(&mut self, l: Legend, near: Option<Pos>) -> Option<usize> {
        for _ in 0..80 {
            let p = match near {
                Some(c) => {
                    let (a, r) = (
                        self.nature.rng.range(0.0, std::f32::consts::TAU),
                        self.nature.rng.range(13.0, 24.0),
                    );
                    match self.on_map(Pos::new(c.x + r * a.cos(), c.y + r * a.sin())) {
                        Some(p) => p.tile(),
                        None => continue,
                    }
                }
                None => self.land.pos_of(self.nature.rng.below(self.land.tiles.len())),
            };
            let quiet = |s: &Self| !s.buildings.iter().any(|b| b.center().dist(p.center()) < 5.0);
            let shade = |s: &Self| {
                let trees = [Feature::Forest, Feature::Pine, Feature::Palm];
                l == Legend::AuntieFathom || s.land.count(p.center(), 3.0, &trees) >= 4
            };
            if self.haunts(l, p) && quiet(self) && shade(self) {
                return Some(self.land.idx(p));
            }
        }
        None
    }

    pub(super) fn tales_step(&mut self) {
        let mut tales = std::mem::take(&mut self.nature.tales);
        let now = self.tick;
        for t in &mut tales {
            if now < t.stirs || !t.about() {
                continue;
            }
            self.wander_on(t);
            if t.fate == LegendFate::Wild && (now / SECOND).is_multiple_of(2) {
                self.glimpse(t);
            }
        }
        self.nature.tales = tales;
    }

    fn wander_on(&mut self, t: &mut Tale) {
        let now = self.tick;
        if t.moves <= now {
            t.moves = now + (self.nature.rng.range(2.5, 4.5) * MINUTE as f32) as u64;
            // Those who were won over stay near their people. The others look in on everybody in turn.
            let town = match (t.fate, t.by) {
                (LegendFate::Tamed, Some(c)) => self.capital(c),
                _ => {
                    let all: Vec<&Civ> = self.civs.iter().filter(|c| !c.fallen).collect();
                    let known = |c: &&Civ| t.seen.get(&c.id.0).map_or(0, |s| s.0);
                    let least = all.iter().map(known).min().unwrap_or(0);
                    let next: Vec<CivId> = all.iter().filter(|c| known(c) <= least + 1).map(|c| c.id).collect();
                    let k = self.nature.rng.below(next.len());
                    next.get(k).and_then(|c| self.capital(*c))
                }
            };
            if let Some(i) = town.and_then(|c| self.haunt(t.legend, Some(c.center()))) {
                t.home = i as u32;
                let there = self.land.pos_of(i).center();
                // Nobody has ever seen how it crosses the country.
                if t.leg.pos(now as f64).dist(there) > 30.0 {
                    t.leg = self.rest_at(i);
                    t.trail.clear();
                }
            }
        }
        if t.leg.part(now as f64) < 1.0 || !self.nature.rng.chance(0.3) {
            return;
        }
        let end = self.land.idx(t.leg.to) as u32;
        if t.trail.last() != Some(&end) {
            t.trail.push(end);
            if t.trail.len() > TRAIL {
                t.trail.remove(0);
            }
        }
        let here = t.leg.to.center();
        let home = self.land.pos_of(t.home as usize).center();
        let far = home.dist(here);
        let k = if far > 8.0 { 7.0 / far } else { 0.0 };
        let (dx, dy) = (self.nature.rng.range(-4.0, 4.0), self.nature.rng.range(-4.0, 4.0));
        let to = Pos::new(here.x + (home.x - here.x) * k + dx, here.y + (home.y - here.y) * k + dy);
        let Some(to) = self.on_map(to) else { return };
        let steps = here.dist(to).ceil().max(1.0) as usize;
        let clear = (1..=steps).all(|k| {
            let f = k as f32 / steps as f32;
            let p = Pos::new(here.x + (to.x - here.x) * f, here.y + (to.y - here.y) * f);
            self.haunts(t.legend, p.tile())
        });
        if clear {
            t.leg = Walk {
                from: t.leg.to,
                to: to.tile(),
                since: now,
                speed: STROLL,
            };
        } else if far > 8.0 && self.nature.rng.chance(0.2) {
            // The long way round, unseen.
            t.leg = self.rest_at(t.home as usize);
        }
    }

    /// Who sees it now, and what they make of it.
    fn glimpse(&mut self, t: &mut Tale) {
        let story = Dilemma::ALL.iter().find(|d| d.legend() == Some(t.legend));
        // Nobody would ever be asked what to do about it, so nobody hears of it either.
        let Some(story) = story.filter(|d| !d.is_untold()) else {
            return;
        };
        let now = self.tick;
        let at = t.leg.pos(now as f64).tile();
        let i = self.land.idx(at) as u32;
        for c in 0..self.civs.len() {
            // Nobody makes up their mind about such things while the ruler is away.
            if self.civs[c].fallen || self.civs[c].controller == Controller::Steward {
                continue;
            }
            if !self.can_see(CivId(c as u16), at) {
                continue;
            }
            // One story of this kind is enough for a realm without a player.
            if self.civs[c].controller != Controller::Human && self.civs[c].life.legends >= 1 {
                continue;
            }
            let s = t.seen.entry(c as u16).or_insert((0, 0, i));
            s.2 = i;
            if s.1 > now {
                continue;
            }
            let new = s.0 < SIGHTINGS;
            s.0 += u8::from(new);
            s.1 = now + GLIMPSE;
            let n = s.0;
            self.fate(c).sightings += u32::from(new);
            let me = CivId(c as u16);
            if n < SIGHTINGS {
                let left = SIGHTINGS - n;
                let more = if left == 1 {
                    "One more sighting"
                } else {
                    "Two more sightings"
                };
                let text = format!(
                    "{}. {more}, and it could be found.",
                    t.legend.def().sightings[usize::from(n) - 1]
                );
                self.tell(me, NoticeKind::Info, text, Some(at));
            } else {
                self.ask(c, *story);
            }
        }
    }

    /// Whether any beast with a name is still out there to be seen.
    pub(crate) fn beasts_at_large(&self) -> bool {
        self.nature.tales.iter().any(|t| t.fate == LegendFate::Wild)
    }

    /// Nobody went to meet a beast in time. It can be tracked down again.
    pub(crate) fn legend_slips(&mut self, c: usize, l: Legend) {
        let now = self.tick;
        let life = &mut self.civs[c].life;
        life.about = Default::default();
        life.last_story = now;
        if !self.legend_free(l) {
            return;
        }
        for t in self.nature.tales.iter_mut().filter(|t| t.legend == l) {
            if let Some(s) = t.seen.get_mut(&(c as u16)) {
                (s.0, s.1) = (1, now + GLIMPSE);
            }
        }
        let text = format!(
            "Nobody went to meet {} in time. The tracks are cold, but they can be found again.",
            inner(l.name())
        );
        self.tell(CivId(c as u16), NoticeKind::Info, text, None);
    }

    pub(super) fn legend_free(&self, l: Legend) -> bool {
        (self.nature.tales.iter()).any(|t| t.legend == l && t.fate == LegendFate::Wild)
    }

    /// Settles what becomes of a beast. False if somebody else was there first.
    pub(super) fn settle_legend(&mut self, c: usize, l: Legend, fate: LegendFate) -> bool {
        if !self.legend_free(l) {
            return false;
        }
        let me = CivId(c as u16);
        let Some(t) = self.nature.tales.iter_mut().find(|t| t.legend == l) else {
            return false;
        };
        t.fate = fate;
        t.by = Some(me);
        t.moves = 0;
        let others: Vec<u16> = t
            .seen
            .iter()
            .filter(|(o, s)| **o != me.0 && s.0 > 0)
            .map(|(o, _)| *o)
            .collect();
        let life = &mut self.civs[c].life;
        life.legends = life.legends.saturating_add(1);
        life.prestige += 25;
        self.civs[c].mods_dirty = true;
        let name = self.civs[c].name.clone();
        let deed = match fate {
            LegendFate::Hunted => "has hunted down",
            LegendFate::Tamed => "has befriended",
            _ => "has made its peace with",
        };
        self.chronicle(
            Some(me),
            ChronicleKind::Wild,
            format!("{name} {deed} {}.", inner(l.name())),
        );
        for o in others {
            let text = format!("{name} {deed} {}. You had only seen the tracks.", inner(l.name()));
            self.tell(CivId(o), NoticeKind::Info, text, None);
        }
        true
    }

    pub(super) fn legend_views(&self, c: usize) -> Vec<LegendView> {
        let me = CivId(c as u16);
        (self.nature.tales.iter())
            .filter_map(|t| {
                let seen = t.seen.get(&me.0);
                let mine = t.by == Some(me);
                if seen.is_none_or(|s| s.0 == 0) && !mine && (t.fate == LegendFate::Wild || !self.met_or_me(me, t.by)) {
                    return None;
                }
                let here = t.leg.pos(self.tick as f64).tile();
                let there = t.about() && self.tick >= t.stirs && self.can_see(me, here);
                Some(LegendView {
                    legend: t.legend,
                    fate: t.fate,
                    by: t.by,
                    seen: seen.map_or(0, |s| s.0),
                    last: seen.map(|s| self.land.pos_of(s.2 as usize)),
                    walk: there.then_some(t.leg),
                    trail: if t.about() && t.legend != Legend::AuntieFathom {
                        (t.trail.iter().map(|i| self.land.pos_of(*i as usize)))
                            .filter(|p| self.explored(c, *p))
                            .collect()
                    } else {
                        Vec::new()
                    },
                })
            })
            .collect()
    }

    fn met_or_me(&self, me: CivId, o: Option<CivId>) -> bool {
        o.is_some_and(|o| o == me || self.civs[usize::from(me.0)].met.contains(&o.0))
    }
}

/// A name in the middle of a sentence.
pub(super) fn inner(name: &str) -> String {
    match name.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => name.into(),
    }
}
