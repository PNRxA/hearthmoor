//! Floods, droughts, fires, blizzards, storms, locusts and the odd earthquake.
//!
//! Each realm has a date with fate. When it is due, the season and the lie of the land decide what it can be, and it is
//! announced. During the warning people prepare; then it rages, and it is over; for a while after that neighbours may
//! still send help. Everybody within reach shares it, and it counts as the turn of each.

use super::*;
use crate::land::gap;
use hm_words::{known, mark, say, signed};
use std::collections::BTreeSet;

/// Quiet minutes between two dangers for the same realm.
const REST: (f32, f32) = (13.0, 20.0);
/// How long after the end help is still of use.
const AFTERMATH: u64 = AFTERMATH_SECS as u64 * SECOND;
/// Silt and ash feed the soil for this long.
const SILT: u64 = 26 * MINUTE;
const ASH: u64 = 9 * MINUTE;
/// Dangers that may be under way at once for each so many tiles.
const ROOM: usize = 16_000;
/// Seconds a tile of wood burns.
const BURN: u8 = 9;

/// What rages elsewhere, as those that rage have to know.
struct Other {
    id: u32,
    kind: Hazard,
    at: TilePos,
    radius: f32,
    begins: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Event {
    pub id: u32,
    pub kind: Hazard,
    pub at: TilePos,
    radius: f32,
    /// What it does compared with an ordinary one.
    bite: f32,
    /// Outbreak and end.
    begins: u64,
    ends: u64,
    /// Floods: tiles in the order in which the water takes them. Fires: every tile that has burnt.
    ground: Vec<u32>,
    /// Floods: how many of those are under water.
    wet: u32,
    /// Fires: what burns now, and for how many seconds more.
    front: Vec<(u32, u8)>,
    /// Buildings that have taken their share of harm.
    hit: BTreeSet<u32>,
    pub toll: BTreeMap<u16, Toll>,
    /// Who sent help to whom.
    pub aid: BTreeSet<(u16, u16)>,
    /// The dust has settled and everything has been said.
    over: bool,
}

/// How a realm fared.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(super) struct Toll {
    pub exposed: u16,
    pub ready: u16,
    /// Buildings harmed.
    harmed: u16,
}

impl Toll {
    /// Whether a realm could use a few carts from the neighbours.
    pub fn needs_help(&self) -> bool {
        self.exposed > self.ready || self.harmed > 0
    }
}

impl Event {
    pub fn check(&self, on_map: &impl Fn(&u32) -> bool, known: &impl Fn(u16) -> bool) -> bool {
        self.ground.iter().all(on_map)
            && self.front.iter().all(|f| on_map(&f.0))
            && self.wet as usize <= self.ground.len()
            && self.toll.keys().all(|c| known(*c))
            && self.aid.iter().all(|a| known(a.0) && known(a.1))
    }
    pub fn stage(&self, now: u64) -> HazardStage {
        match () {
            _ if now < self.begins => HazardStage::Omen,
            _ if now < self.ends => HazardStage::Raging,
            _ => HazardStage::Aftermath,
        }
    }
    pub fn begins(&self) -> u64 {
        self.begins
    }
    pub fn raging(&self, now: u64) -> bool {
        self.stage(now) == HazardStage::Raging
    }
    pub fn reaches(&self, p: Pos) -> bool {
        hazard_reaches(self.at, self.radius, p)
    }
}

fn thatched(b: &Building) -> bool {
    use BuildingKind::*;
    match b.kind {
        House => b.tier <= 2,
        Forager | HuntingLodge | Fishery | Farm | Pasture | LumberCamp | ForesterLodge | Sawmill | Windmill
        | Stable | Storehouse | Tavern | Healer | Barracks | ArcheryRange | TradingPost => true,
        _ => false,
    }
}

fn outdoors(k: BuildingKind) -> bool {
    use BuildingKind::*;
    matches!(
        k,
        Farm | Pasture | Forager | HuntingLodge | LumberCamp | ForesterLodge | Quarry | ClayPit | Fishery
    )
}

fn field(k: BuildingKind) -> bool {
    matches!(k, BuildingKind::Farm | BuildingKind::Pasture)
}

fn harbour(k: BuildingKind) -> bool {
    matches!(k, BuildingKind::Fishery | BuildingKind::Dock | BuildingKind::Shipyard)
}

/// Dry woods burn: a drought is no reason for a fire to stay away.
fn kindred(a: Hazard, b: Hazard) -> bool {
    matches!(
        (a, b),
        (Hazard::Drought, Hazard::Wildfire) | (Hazard::Wildfire, Hazard::Drought)
    )
}

/// The weather that belongs to a danger.
fn sky_of(h: Hazard) -> Option<Weather> {
    match h {
        Hazard::Flood => Some(Weather::Rain),
        Hazard::Drought => Some(Weather::Clear),
        Hazard::Blizzard => Some(Weather::Snow),
        Hazard::Gale => Some(Weather::Storm),
        _ => None,
    }
}

const TREES: [Feature; 3] = [Feature::Forest, Feature::Pine, Feature::Palm];

impl Sim {
    pub(super) fn hazards_step(&mut self, wild: Wildness) {
        for b in self.buildings.iter_mut().filter(|b| b.trouble.is_some()) {
            b.trouble = None;
            b.strain = 1.0;
        }
        if (self.tick / SECOND).is_multiple_of(5) {
            self.look_for_trouble(wild);
        }
        if self.tick % TICKS_PER_SEASON == 1 {
            self.fish_move();
        }
        if self.nature.hazards.is_empty() {
            return;
        }
        let now = self.tick;
        let mut all = std::mem::take(&mut self.nature.hazards);
        let others: Vec<Other> = (all.iter().filter(|e| e.raging(now)))
            .map(|e| Other {
                id: e.id,
                kind: e.kind,
                at: e.at,
                radius: e.radius,
                begins: e.begins,
            })
            .collect();
        for e in &mut all {
            match e.stage(now) {
                HazardStage::Omen => {
                    if (now / SECOND).is_multiple_of(5) {
                        self.count_toll(e);
                    }
                }
                HazardStage::Raging => {
                    if now < e.begins + SECOND {
                        self.break_out(e, &others);
                    } else if (now / SECOND).is_multiple_of(5) {
                        self.recount(e);
                    }
                    self.rage(e, &others);
                }
                HazardStage::Aftermath => {
                    // Water leaves in its own time, and so does fire.
                    if !e.over {
                        e.over = self.die_down(e);
                        if e.over {
                            self.settle(e);
                        }
                    }
                }
            }
        }
        all.retain(|e| !e.over || now < e.ends + AFTERMATH);
        self.nature.hazards = all;
    }

    // -- when, where and what --

    fn look_for_trouble(&mut self, wild: Wildness) {
        let now = self.tick;
        let room = (self.land.tiles.len() / ROOM).max(2);
        for c in 0..self.civs.len() {
            if self.civs[c].fallen {
                continue;
            }
            if self.fate(c).next > now || self.nature.hazards.iter().filter(|e| !e.over).count() >= room {
                continue;
            }
            // Not everything that could happen does. Look again in a little while if nothing fits.
            let rest = self.nature.rng.range(REST.0, REST.1) * wild.rest();
            let next = if self.portend(c, wild) { rest } else { 0.6 };
            let until = now + (next * MINUTE as f32) as u64;
            let fate = self.fate(c);
            fate.next = fate.next.max(until);
        }
    }

    /// Picks something that suits the season and the place, and lets the first signs show.
    pub(super) fn portend(&mut self, c: usize, wild: Wildness) -> bool {
        let me = CivId(c as u16);
        let towns: Vec<Pos> = (self.buildings.iter())
            .filter(|b| b.owner == me && b.is_town() && b.done)
            .map(Building::center)
            .collect();
        if towns.is_empty() {
            return false;
        }
        let town = towns[self.nature.rng.below(towns.len())];
        let season = self.season();
        // The worst is kept from newcomers.
        let young = self.civs[c].protected_until > self.tick;
        let last = self.fate(c).last;
        let mut open: Vec<(f32, Hazard, TilePos)> = Vec::new();
        for h in Hazard::ALL {
            if !h.def().seasons.contains(&season) || young && matches!(h, Hazard::Quake | Hazard::Wildfire) {
                continue;
            }
            let Some((weight, at)) = self.chance_of(c, *h, town) else {
                continue;
            };
            let weight = weight * if last == Some(*h) { 0.25 } else { 1.0 };
            let taken = (self.nature.hazards.iter())
                .filter(|e| !e.over && !kindred(e.kind, *h))
                .any(|e| e.at.center().dist(at.center()) < e.radius + h.def().radius);
            if !taken {
                open.push((weight, *h, at));
            }
        }
        let sum: f32 = open.iter().map(|o| o.0).sum();
        let mut roll = self.nature.rng.f32() * sum;
        let pick = open.iter().find(|o| {
            roll -= o.0;
            roll <= 0.0
        });
        let Some(&(_, kind, at)) = pick.or(open.last()) else {
            return false;
        };
        self.fate(c).last = Some(kind);
        let luck = self.nature.rng.range(0.75, 1.25);
        self.foretell(kind, at, luck * wild.bite() * self.ripeness(c));
        true
    }

    /// A danger that a story has called for. Nothing happens in a tame world, or where it cannot strike.
    pub(crate) fn danger(&mut self, c: usize, h: Hazard) {
        let (Some(wild), Some(town)) = (self.wildness(), self.capital(CivId(c as u16))) else {
            return;
        };
        let Some((_, at)) = self.chance_of(c, h, town.center()) else {
            return;
        };
        let near = |e: &Event| !e.over && e.at.center().dist(at.center()) < e.radius + h.def().radius;
        if !self.nature.hazards.iter().any(near) {
            self.foretell(h, at, wild.bite() * self.ripeness(c));
        }
    }

    /// Older and richer realms can take a little more.
    fn ripeness(&self, c: usize) -> f32 {
        let civ = &self.civs[c];
        let wealth = (civ.stock_value() / 25_000.0).min(0.15);
        let young = if civ.protected_until > self.tick { 0.55 } else { 1.0 };
        let steward = if civ.controller == Controller::Steward {
            0.7
        } else {
            1.0
        };
        (0.72 + 0.09 * civ.age.index() as f32 + wealth) * young * steward
    }

    /// How likely a danger is around a town, and where it would strike.
    pub(super) fn chance_of(&mut self, c: usize, h: Hazard, town: Pos) -> Option<(f32, TilePos)> {
        let me = CivId(c as u16);
        let trees = |s: &Self, p: Pos, r: f32| s.land.count(p, r, &TREES);
        match h {
            Hazard::Flood => {
                let near = (self.nature.fresh.iter())
                    .map(|i| self.land.pos_of(*i as usize))
                    .filter(|p| {
                        self.tile(*p).terrain == Terrain::Water && !self.land.open_water(*p) || self.near_stream(*p)
                    })
                    .map(|p| (p.center().dist(town), p))
                    .min_by(|a, b| a.0.total_cmp(&b.0))?;
                (near.0 < 16.0).then_some((1.6, near.1))
            }
            Hazard::Drought => {
                let farms = self.fields_near(me, town, 18.0);
                (farms > 0).then_some((0.7, town.tile()))
            }
            Hazard::Wildfire => {
                let mut best: Option<(usize, TilePos)> = None;
                for _ in 0..14 {
                    let (a, r) = (
                        self.nature.rng.range(0.0, std::f32::consts::TAU),
                        self.nature.rng.range(9.0, 19.0),
                    );
                    let Some(p) = self.on_map(Pos::new(town.x + r * a.cos(), town.y + r * a.sin())) else {
                        continue;
                    };
                    let n = trees(self, p, 5.0);
                    if self.tile(p.tile()).feature.is_tree() && best.is_none_or(|b| n > b.0) {
                        best = Some((n, p.tile()));
                    }
                }
                best.filter(|b| b.0 >= 20).map(|b| (1.1, b.1))
            }
            Hazard::Blizzard => Some((1.5, town.tile())),
            Hazard::Gale => {
                let sea = (self.land.disc(town, 14.0))
                    .filter(|p| self.land.open_water(*p) && !self.near_stream(*p))
                    .min_by(|a, b| a.center().dist(town).total_cmp(&b.center().dist(town)))?;
                let ours = |b: &Building| b.owner == me && harbour(b.kind) && b.center().dist(town) < 24.0;
                Some((if self.buildings.iter().any(ours) { 1.2 } else { 0.25 }, sea))
            }
            Hazard::Locusts => {
                let farms = self.fields_near(me, town, 14.0);
                (farms >= 3).then_some((0.8, town.tile()))
            }
            Hazard::Quake => {
                if self.civs[c].age < Age::Iron {
                    return None;
                }
                let high = |p: &TilePos| {
                    self.tile(*p).terrain == Terrain::Hills
                        && self.land.edge(*p, 1).any(|q| self.tile(q).terrain == Terrain::Mountain)
                };
                let spot = (self.land.disc(town, 17.0))
                    .filter(high)
                    .min_by(|a, b| a.center().dist(town).total_cmp(&b.center().dist(town)))?;
                Some((0.22, spot))
            }
        }
    }

    /// Fresh water, whether or not it has reached the sea.
    fn near_stream(&self, p: TilePos) -> bool {
        self.nature.fresh.binary_search(&(self.land.idx(p) as u32)).is_ok()
    }

    fn fields_near(&self, me: CivId, p: Pos, r: f32) -> usize {
        (self.buildings.iter())
            .filter(|b| b.owner == me && b.done && field(b.kind) && b.center().dist(p) < r)
            .count()
    }

    /// The first signs of something. Everyone within reach hears of it.
    pub(super) fn foretell(&mut self, kind: Hazard, at: TilePos, bite: f32) -> u32 {
        let d = kind.def();
        let n = &mut self.nature;
        n.next_id += 1;
        let begins = self.tick + u64::from(d.warning) * SECOND;
        let dam = kind == Hazard::Flood && self.dammed(at.center(), 24.0);
        let mut e = Event {
            id: self.nature.next_id,
            kind,
            at,
            radius: d.radius,
            bite: bite.clamp(0.3, 2.0) * if dam { 0.7 } else { 1.0 },
            begins,
            ends: begins + u64::from(d.lasts) * SECOND,
            ground: Vec::new(),
            wet: 0,
            front: Vec::new(),
            hit: BTreeSet::new(),
            toll: BTreeMap::new(),
            aid: BTreeSet::new(),
            over: false,
        };
        if kind == Hazard::Flood {
            self.plan_flood(&mut e);
        }
        self.count_toll(&mut e);
        let struck: Vec<(u16, Toll)> = e.toll.iter().map(|(c, t)| (*c, *t)).collect();
        for (c, t) in struck {
            let omen = known(d.omen, &[]);
            let text = match (t.exposed, t.ready) {
                (0, _) => omen,
                (n, r) if r >= n => say!("{omen} You are ready for it.", omen),
                (n, 0) if kind == Hazard::Gale => {
                    say!(n => "{omen} One ship out in it.", "{omen} {n} ships out in it.", omen)
                }
                (n, ready) if kind == Hazard::Gale => {
                    // translators: {n} is all ships and never 1 here, {ready} those that are safe.
                    say!(n => "{omen} {n} ship in its path, {ready} of them in port.", "{omen} {n} ships in its path, {ready} of them in port.", omen, ready)
                }
                (n, 0) => say!(n => "{omen} One building in its path.", "{omen} {n} buildings in its path.", omen),
                (n, ready) => {
                    // translators: {n} is all buildings and never 1 here, {ready} those that are safe.
                    say!(n => "{omen} {n} building in its path, {ready} of them protected.", "{omen} {n} buildings in its path, {ready} of them protected.", omen, ready)
                }
            };
            self.tell(CivId(c), NoticeKind::Warning, text, Some(at));
            // One trouble at a time.
            let rest = self.nature.rng.range(REST.0, REST.1) * 0.7;
            let until = self.tick + (rest * self.wildness().map_or(1.0, Wildness::rest) * MINUTE as f32) as u64;
            let fate = self.fate(usize::from(c));
            fate.next = fate.next.max(until);
        }
        let id = e.id;
        self.nature.hazards.push(e);
        id
    }

    /// Which ground a river would take, nearest to the bank first. Hills and mountains stay dry.
    fn plan_flood(&mut self, e: &mut Event) {
        let depth = 1.3 + 1.9 * e.bite;
        let salt = e.id;
        let mut cost: BTreeMap<u32, f32> = BTreeMap::new();
        let mut open: std::collections::VecDeque<(u32, f32)> = (self.nature.fresh.iter())
            .filter(|i| e.reaches(self.land.pos_of(**i as usize).center()))
            .map(|i| (*i, 0.0))
            .collect();
        while let Some((i, d)) = open.pop_front() {
            for q in self.land.edge(self.land.pos_of(i as usize), 1) {
                let j = self.land.idx(q);
                let rise = match self.land.tiles[j].terrain {
                    Terrain::DeepWater | Terrain::Water | Terrain::Mountain | Terrain::Hills => continue,
                    Terrain::Marsh => 0.5,
                    Terrain::Sand => 0.8,
                    _ => 1.0,
                };
                let next = d + rise * (0.7 + 0.6 * Self::grain(j / 3, salt));
                if next > depth || !e.reaches(q.center()) || cost.get(&(j as u32)).is_some_and(|c| *c <= next) {
                    continue;
                }
                cost.insert(j as u32, next);
                open.push_back((j as u32, next));
            }
        }
        let mut order: Vec<(u32, f32)> = cost.into_iter().collect();
        order.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        e.ground = order.into_iter().map(|o| o.0).collect();
    }

    // -- who is in the way, and who is ready --

    fn levees(&self) -> Vec<Pos> {
        self.standing(BuildingKind::Levee).map(Building::center).collect()
    }

    /// Whether a building has something to lose, and whether it is protected.
    fn stake(&self, e: &Event, wet: &BTreeSet<u32>, levees: &[Pos], b: &Building) -> Option<bool> {
        use BuildingKind::*;
        let p = b.center();
        if !b.done || !e.reaches(p) {
            return None;
        }
        let watched =
            |k: BuildingKind, r: f32| (self.standing(k)).any(|w| w.owner == b.owner && w.center().dist(p) <= r);
        match e.kind {
            Hazard::Flood => {
                if matches!(b.kind, Levee | Wall | Gate) {
                    return None;
                }
                let mut below = self
                    .land
                    .square(b.at, b.size())
                    .filter(|q| wet.contains(&(self.land.idx(*q) as u32)));
                let first = below.next()?;
                let dry = |q: TilePos| levees.iter().any(|l| l.dist(q.center()) <= LEVEE_REACH);
                Some(dry(first) && below.all(dry))
            }
            Hazard::Drought => field(b.kind).then(|| watched(Cistern, CISTERN_REACH)),
            Hazard::Wildfire => {
                let woods = || self.land.count(p, b.size() as f32 / 2.0 + 2.5, &TREES) >= 2;
                (thatched(b) && woods()).then(|| watched(FireWatch, WATCH_REACH))
            }
            Hazard::Blizzard => {
                let c = &self.civs[usize::from(b.owner.0)];
                // What is still to come, and never quite nothing.
                let left = (e.ends.saturating_sub(self.tick.max(e.begins)) / SECOND).max(15);
                let need = c.pop as f32 * HEARTH_WOOD * left as f32 / 60.0;
                (b.kind == House).then(|| c.has(Resource::Wood) >= need)
            }
            // Harbours shut, and there is nothing to be done about it. Ships are what can be brought to safety.
            Hazard::Gale => None,
            Hazard::Locusts => {
                let birds = || self.land.count(p, 5.0, &TREES) >= 6;
                field(b.kind).then(birds)
            }
            Hazard::Quake => (!matches!(b.kind, Wall | Gate | Levee)).then_some(b.hp >= 0.95),
        }
    }

    fn count_toll(&mut self, e: &mut Event) {
        let wet: BTreeSet<u32> = e.ground.iter().copied().collect();
        let levees = self.levees();
        for t in e.toll.values_mut() {
            (t.exposed, t.ready) = (0, 0);
        }
        for b in self.buildings.iter() {
            // Everybody with a town or a harbour in reach takes notice, whether or not they have anything to lose.
            let concerned = b.is_town() || e.kind == Hazard::Gale && harbour(b.kind);
            if concerned && b.done && e.kind != Hazard::Flood && e.reaches(b.center()) {
                e.toll.entry(b.owner.0).or_default();
            }
            if let Some(ready) = self.stake(e, &wet, &levees, b) {
                let t = e.toll.entry(b.owner.0).or_default();
                t.exposed += 1;
                t.ready += u16::from(ready);
            }
        }
        for u in self.units.iter().filter(|u| e.kind == Hazard::Gale && u.kind.is_ship()) {
            if let Some(o) = u.owner.filter(|_| e.reaches(u.pos)) {
                let t = e.toll.entry(o.0).or_default();
                t.exposed += 1;
                t.ready += u16::from(self.in_port(u));
            }
        }
    }

    /// What has been built, sailed home or used up since it began counts as well.
    fn recount(&mut self, e: &mut Event) {
        match e.kind {
            // Over in a moment, and it cracks what it is measured by.
            Hazard::Quake => {}
            // Where the woods have burnt there is nothing left to be ready for, but there was.
            Hazard::Wildfire => {
                let before = e.toll.clone();
                self.count_toll(e);
                for (c, was) in before {
                    if let Some(t) = e.toll.get_mut(&c).filter(|t| t.exposed < was.exposed) {
                        (t.exposed, t.ready) = (was.exposed, was.ready.max(t.ready));
                    }
                }
            }
            _ => self.count_toll(e),
        }
    }

    fn in_port(&self, u: &Unit) -> bool {
        let friend = |o: CivId| {
            u.owner
                .is_some_and(|m| m == o || self.relation(m, o) == Relation::Allied)
        };
        (self.buildings.iter()).any(|b| {
            matches!(b.kind, BuildingKind::Dock | BuildingKind::Shipyard)
                && b.done
                && friend(b.owner)
                && gap(u.pos, b.at, b.size()) <= 5.0
        })
    }

    /// How little a realm lets such things get to it. 1 for no preparation at all, never quite 0.
    fn softened(&self, civ: CivId) -> f32 {
        let c = &self.civs[usize::from(civ.0)];
        let young = if c.protected_until > self.tick { 0.6 } else { 1.0 };
        (1.0 - c.mods.prepared).clamp(0.35, 1.0) * young
    }

    // -- while it lasts --

    fn break_out(&mut self, e: &mut Event, others: &[Other]) {
        self.count_toll(e);
        let d = e.kind.def();
        for (c, t) in e.toll.clone() {
            let shut = e.kind == Hazard::Gale
                && (self.buildings.iter())
                    .any(|b| b.owner.0 == c && b.done && harbour(b.kind) && e.reaches(b.center()));
            let news = known(d.news, &[]);
            let text = match (e.kind, t.exposed, t.ready) {
                (_, 0, _) if shut => news,
                (_, n, r) if n > 0 && r >= n => say!("{news} You saw it coming, and it shows.", news),
                (_, 0, _) => say!("{news} You have little to lose here.", news),
                _ => news,
            };
            let kind = if t.exposed > t.ready {
                NoticeKind::Danger
            } else {
                NoticeKind::Warning
            };
            self.tell(CivId(c), kind, text, Some(e.at));
        }
        self.neighbours_hear(e);
        // The sky plays along, unless it is already busy with something else.
        let busy = (others.iter()).any(|o| sky_of(o.kind).is_some() && (o.begins, o.id) < (e.begins, e.id));
        if let Some(w) = sky_of(e.kind).filter(|_| !busy && !self.endless_winter()) {
            self.weather = w;
            self.weather_until = self.weather_until.max(self.tick + 45 * SECOND);
        }
        match e.kind {
            Hazard::Wildfire => {
                let mut near: Vec<TilePos> = (self.land.disc(e.at.center(), 4.0))
                    .filter(|p| self.tile(*p).feature.is_tree())
                    .collect();
                near.sort_by(|a, b| {
                    let d = |p: &TilePos| p.center().dist(e.at.center());
                    d(a).total_cmp(&d(b))
                });
                for p in near.into_iter().take(3) {
                    self.kindle(e, p);
                }
            }
            Hazard::Blizzard => {
                for c in e.toll.keys().copied().collect::<Vec<_>>() {
                    if self.nature.rng.chance(0.55) && self.civs[usize::from(c)].pop >= 16 {
                        self.ask(usize::from(c), Dilemma::ColdHearths);
                    }
                }
            }
            Hazard::Quake => self.shake(e),
            _ => {}
        }
    }

    fn rage(&mut self, e: &mut Event, others: &[Other]) {
        match e.kind {
            Hazard::Flood => {
                let age = (self.tick - e.begins) as f32 / (e.ends - e.begins) as f32;
                self.water_to(e, (age / 0.45).min(1.0));
                self.soak(e);
            }
            Hazard::Drought => {
                self.wither(e, Trouble::Parched, 0.5, 0.92);
                if (self.tick / SECOND).is_multiple_of(10) {
                    for c in e.toll.keys().copied().collect::<Vec<_>>() {
                        if !self.has_cistern(CivId(c)) {
                            self.feel(usize::from(c), TempKind::DryWells, 12 * SECOND);
                        }
                    }
                }
            }
            Hazard::Wildfire => self.spread(e, others),
            Hazard::Blizzard => self.freeze(e),
            Hazard::Gale => self.blow(e),
            Hazard::Locusts => self.wither(e, Trouble::Swarmed, 0.55, 0.85),
            Hazard::Quake => {}
        }
    }

    fn has_cistern(&self, civ: CivId) -> bool {
        self.standing(BuildingKind::Cistern).any(|b| b.owner == civ)
    }

    fn strain(&mut self, i: usize, why: Trouble, left: f32) {
        let b = &mut self.buildings[i];
        if left < b.strain {
            b.strain = left;
            b.trouble = Some(why);
        }
    }

    /// The little that a protected building loses. Nothing is wrong with it.
    fn brush(&mut self, i: usize, left: f32) {
        let b = &mut self.buildings[i];
        b.strain = b.strain.min(left);
    }

    /// Farms and pastures that get little done. `loss` is what an unprotected one gives up, `safe` what a protected one
    /// still makes.
    fn wither(&mut self, e: &mut Event, why: Trouble, loss: f32, safe: f32) {
        for i in 0..self.buildings.len() {
            let b = &self.buildings[i];
            let Some(ready) = self.stake(e, &BTreeSet::new(), &[], b).filter(|_| field(b.kind)) else {
                continue;
            };
            if ready {
                self.brush(i, safe);
                continue;
            }
            let left = (1.0 - loss * e.bite * self.softened(b.owner)).max(0.3);
            self.harm(e, i, 0.0);
            self.strain(i, why, left);
        }
        // What a swarm can reach on the shelf it eats as well, once.
        if e.kind == Hazard::Locusts && self.tick / SECOND == e.begins / SECOND + 20 {
            for (c, t) in e.toll.clone() {
                let safe = (self.standing(BuildingKind::Storehouse))
                    .any(|b| b.owner.0 == c && b.center().dist(e.at.center()) < e.radius);
                if t.exposed > t.ready && !safe {
                    let eaten = self.civs[usize::from(c)].has(Resource::Food) * 0.05 * e.bite;
                    self.civs[usize::from(c)].take(Resource::Food, eaten.min(120.0));
                }
            }
        }
    }

    /// Damages a building once in the course of an event, and never to the ground.
    fn harm(&mut self, e: &mut Event, i: usize, share: f32) {
        let b = &self.buildings[i];
        if !e.hit.insert(b.id.0) {
            return;
        }
        let loss = share * e.bite * self.softened(b.owner);
        e.toll.entry(b.owner.0).or_default().harmed += 1;
        let b = &mut self.buildings[i];
        b.hp = (b.hp - loss).max(b.hp.min(0.35));
    }

    // Floods

    /// Raises or lowers the water until a share of the threatened ground is under it.
    fn water_to(&mut self, e: &mut Event, share: f32) {
        let goal = (e.ground.len() as f32 * share).round() as u32;
        let levees = if goal > e.wet { self.levees() } else { Vec::new() };
        while e.wet < goal {
            let p = self.land.pos_of(e.ground[e.wet as usize] as usize);
            e.wet += 1;
            if !levees.iter().any(|l| l.dist(p.center()) <= LEVEE_REACH) {
                self.land.set_cover(p, Cover::Flood);
            }
        }
        while e.wet > goal {
            e.wet -= 1;
            let p = self.land.pos_of(e.ground[e.wet as usize] as usize);
            if self.tile(p).cover != Cover::Flood {
                continue;
            }
            // The best mud lies where things grow.
            if self.tile(p).terrain.fertility() > 0.3 && !self.tile(p).road {
                self.strew(p, Cover::Silt, SILT);
            } else {
                self.land.set_cover(p, Cover::None);
            }
        }
    }

    fn soak(&mut self, e: &mut Event) {
        for i in 0..self.buildings.len() {
            let b = &self.buildings[i];
            if !b.done || b.kind == BuildingKind::Levee || !e.reaches(b.center()) {
                continue;
            }
            if !(self.land.square(b.at, b.size())).any(|p| self.tile(p).cover == Cover::Flood) {
                continue;
            }
            let (owner, cellar) = (usize::from(b.owner.0), b.def().storage > 0.0);
            let new = !e.hit.contains(&b.id.0);
            self.harm(e, i, 0.16);
            self.strain(i, Trouble::Flooded, 0.15);
            if cellar && new {
                let wet = self.civs[owner].has(Resource::Food) * 0.06 * e.bite;
                self.civs[owner].take(Resource::Food, wet.min(90.0));
            }
        }
    }

    // Fires

    fn kindle(&mut self, e: &mut Event, p: TilePos) {
        let i = self.land.idx(p) as u32;
        self.land.set_cover(p, Cover::Fire);
        e.front.push((i, BURN + (Self::grain(i as usize, e.id) * 5.0) as u8));
        e.ground.push(i);
    }

    fn spread(&mut self, e: &mut Event, others: &[Other]) {
        let wet = matches!(self.weather, Weather::Rain | Weather::Storm | Weather::Snow);
        let dry = (others.iter()).any(|o| o.kind == Hazard::Drought && hazard_reaches(o.at, o.radius, e.at.center()));
        let most = (45.0 + 60.0 * e.bite) as usize;
        let watches: Vec<Pos> = self.standing(BuildingKind::FireWatch).map(Building::center).collect();
        let watched = |p: Pos| watches.iter().any(|w| w.dist(p) <= WATCH_REACH);
        let wind = (self.nature.wind.cos(), self.nature.wind.sin());
        let base = 0.05 * (0.75 + 0.35 * e.bite) * if wet { 0.35 } else { 1.0 } * if dry { 1.35 } else { 1.0 };
        let (w, h) = (i32::from(self.land.w), i32::from(self.land.h));
        let mut caught: Vec<TilePos> = Vec::new();
        let mut roofs: Vec<BuildingId> = Vec::new();
        for &(i, _) in &e.front {
            let p = self.land.pos_of(i as usize);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
                let (x, y) = (i32::from(p.x) + dx, i32::from(p.y) + dy);
                if x < 0 || y < 0 || x >= w || y >= h {
                    continue;
                }
                let q = TilePos::new(x as u16, y as u16);
                let along = (dx as f32 * wind.0 + dy as f32 * wind.1) / (dx as f32).hypot(dy as f32);
                let odds = base * (1.0 + 0.9 * along) * if watched(q.center()) { 0.18 } else { 1.0 };
                if let Some(id) = self.land.building_at(q) {
                    if self.nature.rng.chance(odds * 0.6) && !roofs.contains(&id) {
                        roofs.push(id);
                    }
                    continue;
                }
                let t = self.tile(q);
                let fuel = match t.feature {
                    Feature::Pine => 1.15,
                    f if f.is_tree() => 1.0,
                    Feature::Saplings | Feature::Berries => 0.5,
                    _ => 0.0,
                };
                if t.cover == Cover::None && fuel > 0.0 && self.nature.rng.chance(odds * fuel) && !caught.contains(&q) {
                    caught.push(q);
                }
            }
        }
        for q in caught {
            if e.ground.len() < most {
                self.kindle(e, q);
            }
        }
        for id in roofs {
            self.singe(
                e,
                id,
                watched(self.buildings.get(id.0).map_or(Pos::default(), Building::center)),
            );
        }
        self.burn_out(e, 1);
    }

    fn singe(&mut self, e: &mut Event, id: BuildingId, watched: bool) {
        let Some(i) = self.buildings.index(id.0) else { return };
        let b = &self.buildings[i];
        if !b.done || watched || !thatched(b) || e.hit.contains(&id.0) {
            return;
        }
        if self.civs[usize::from(b.owner.0)].protected_until > self.tick {
            return;
        }
        let secs = (16.0 * e.bite * self.softened(b.owner)).clamp(6.0, 26.0) as u16;
        self.harm(e, i, 0.0);
        self.ignite(id, secs, mark!("The wildfire has reached a roof"));
    }

    /// Burning tiles lose some seconds. What has burnt is ash.
    fn burn_out(&mut self, e: &mut Event, secs: u8) {
        let mut camps: Vec<Pos> = Vec::new();
        let mut left = Vec::with_capacity(e.front.len());
        for (i, t) in std::mem::take(&mut e.front) {
            if t > secs {
                left.push((i, t - secs));
                continue;
            }
            let p = self.land.pos_of(i as usize);
            self.strew(p, Cover::Ash, ASH);
            match self.tile(p).feature {
                Feature::Berries => self.land.set_feature(p, Feature::None),
                f if f.is_tree() || f.is_regrowing() => self.clear_trees(p, Feature::Charred),
                _ => {}
            }
            if !camps.iter().any(|c| c.dist(p.center()) < 4.0) {
                camps.push(p.center());
            }
        }
        e.front = left;
        for p in camps {
            self.refresh_sites(p);
        }
    }

    // Snow, wind and shaking

    fn freeze(&mut self, e: &mut Event) {
        for i in 0..self.buildings.len() {
            let b = &self.buildings[i];
            if b.done && outdoors(b.kind) && e.reaches(b.center()) {
                let left = (1.0 - 0.25 * e.bite * self.softened(b.owner)).max(0.5);
                self.strain(i, Trouble::SnowedIn, left);
            }
        }
        for c in e.toll.keys().copied().collect::<Vec<_>>() {
            let c = usize::from(c);
            // Only the towns that lie in the snow burn more.
            let me = CivId(c as u16);
            let (mut cold, mut all) = (0u32, 0u32);
            for b in self.buildings.iter().filter(|b| b.owner == me && b.residents > 0) {
                all += b.residents;
                cold += if e.reaches(b.center()) { b.residents } else { 0 };
            }
            let share = cold as f32 / all.max(1) as f32;
            let need = self.civs[c].pop as f32 * share * HEARTH_WOOD / 60.0;
            let got = self.civs[c].take(Resource::Wood, need);
            if got < need * 0.95 && self.civs[c].protected_until <= self.tick {
                self.feel(c, TempKind::ColdHearths, 15 * SECOND);
            }
        }
    }

    fn blow(&mut self, e: &mut Event) {
        for i in 0..self.buildings.len() {
            let b = &self.buildings[i];
            if b.done && harbour(b.kind) && e.reaches(b.center()) {
                self.harm(e, i, 0.08);
                self.strain(i, Trouble::StormTossed, 0.25);
            }
        }
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if !u.kind.is_ship() || !e.reaches(u.pos) || self.in_port(u) {
                continue;
            }
            let soft = u.owner.map_or(1.0, |o| self.softened(o));
            let u = &mut self.units[i];
            // Battered, never sunk.
            u.hp = (u.hp - 0.006 * e.bite * soft).max(u.hp.min(0.35));
        }
    }

    fn shake(&mut self, e: &mut Event) {
        for i in 0..self.buildings.len() {
            let b = &self.buildings[i];
            let Some(firm) = self.stake(e, &BTreeSet::new(), &[], b) else {
                continue;
            };
            let near = 1.0 - 0.6 * b.center().dist(e.at.center()) / e.radius;
            let held = self.land.count(b.center(), 4.5, &TREES) >= 8;
            let share = 0.3 * near * if firm { 0.45 } else { 1.0 } * if held { 0.6 } else { 1.0 };
            self.harm(e, i, share);
        }
        // Down comes the slope, and up comes something shiny.
        let slope: Vec<TilePos> = (self.land.disc(e.at.center(), 2.7))
            .filter(|p| {
                let t = self.tile(*p);
                self.land.building_at(*p).is_none() && !t.road && t.feature.clearable() && t.terrain.buildable()
            })
            .collect();
        let vein = match self.nature.rng.below(5) {
            0 => Feature::GoldDeposit,
            1 | 2 => Feature::StoneDeposit,
            _ => Feature::OreDeposit,
        };
        let mut left = 4;
        for p in slope {
            if self.tile(p).feature.is_tree() {
                self.clear_trees(p, Feature::Stumps);
            }
            // Never a wall of rock: every other tile stays open.
            if left > 0 && (p.x + p.y) % 2 == 0 {
                self.land.set_feature(p, vein);
                left -= 1;
            }
        }
        self.refresh_sites(e.at.center());
    }

    /// Slower going through snow and mud, for those on land. Roads are no use under a drift.
    pub(crate) fn going(&self, p: Pos, afloat: bool) -> f32 {
        if afloat || self.nature.hazards.is_empty() {
            return 1.0;
        }
        let snow =
            (self.nature.hazards.iter()).any(|e| e.kind == Hazard::Blizzard && e.raging(self.tick) && e.reaches(p));
        let drag = self.tile(p.tile()).cover.drag();
        (if snow { 0.6 } else { 1.0 }) / drag
    }

    // -- afterwards --

    /// True once nothing of it is left on the map.
    fn die_down(&mut self, e: &mut Event) -> bool {
        match e.kind {
            Hazard::Flood => {
                let gone = (self.tick - e.ends) as f32 / (25.0 * SECOND as f32);
                self.water_to(e, (1.0 - gone).max(0.0));
                if e.wet > 0 {
                    self.soak(e);
                }
                e.wet == 0
            }
            Hazard::Wildfire => {
                self.burn_out(e, 2);
                e.front.is_empty()
            }
            _ => true,
        }
    }

    /// Tells everyone how it went, and leaves something behind.
    fn settle(&mut self, e: &mut Event) {
        let d = e.kind.def();
        let now = self.tick;
        self.refresh_fields(e.at.center(), e.radius);
        for (c, t) in e.toll.clone() {
            let id = CivId(c);
            let ci = usize::from(c);
            if self.civs[ci].fallen {
                continue;
            }
            self.fate(ci).weathered += 1;
            let mut gain = None;
            match e.kind {
                Hazard::Drought => {
                    let gold = 35.0 + 15.0 * self.civs[ci].age.index() as f32;
                    self.civs[ci].gain(Resource::Gold, gold);
                    gain = Some(Resource::Gold.change(gold));
                }
                Hazard::Blizzard => {
                    let art = 15.0 + 10.0 * self.civs[ci].age.index() as f32;
                    self.add_culture(ci, art);
                    gain = Some(say!("{n} culture", n = signed(art, 0)));
                }
                Hazard::Gale => {
                    self.civs[ci].gain(Resource::Wood, 50.0);
                    gain = Some(Resource::Wood.change(50.0));
                }
                Hazard::Locusts => {
                    self.civs[ci].set_temp(TempKind::FatGeese, now + 3 * TICKS_PER_DAY);
                }
                Hazard::Flood if t.harmed >= 2 && self.nature.rng.chance(0.6) => self.ask(ci, Dilemma::MudBill),
                Hazard::Wildfire if e.ground.len() > 25 && self.nature.rng.chance(0.7) => {
                    self.ask(ci, Dilemma::GreenShoots);
                }
                _ => {}
            }
            let well = t.exposed >= 2 && t.ready * 10 >= t.exposed * 7;
            if well {
                self.civs[ci].set_temp(TempKind::WellPrepared, now + 2 * TICKS_PER_DAY);
                self.civs[ci].life.prestige += 3;
            }
            let mut text = known(d.after, &[]);
            if let Some(gain) = gain {
                // translators: how a danger ended, and what it brought: "The rain is back. (+50 gold)"
                text = say!("{news} ({gain})", news = text, gain);
            }
            text = match t.harmed {
                _ if well => say!("{news} You were ready, and people have noticed.", news = text),
                0 => text,
                n => say!(n => "{news} One building took harm.", "{news} {n} buildings took harm.", news = text),
            };
            self.tell(id, NoticeKind::Good, text, Some(e.at));
            if t.harmed >= 3 || well {
                let name = &self.civs[ci].name;
                let danger = e.kind.word();
                let text = if well {
                    say!("{name} came through and hardly noticed: {danger}.", name, danger)
                } else {
                    say!("{name} came through and mended the roof: {danger}.", name, danger)
                };
                self.chronicle(Some(id), ChronicleKind::Wild, text);
            }
        }
        if e.kind == Hazard::Gale {
            self.wash_up(e);
        }
    }

    /// Somebody's cargo, on a beach that people can walk to.
    fn wash_up(&mut self, e: &Event) {
        let spot = (self.land.disc(e.at.center(), 13.0))
            .filter(|p| {
                let t = self.tile(*p);
                t.terrain.buildable()
                    && t.feature == Feature::None
                    && !t.road
                    && self.land.building_at(*p).is_none()
                    && self.land.edge(*p, 1).any(|q| self.land.open_water(q))
                    && !self.pois.iter().any(|o| o.at.center().dist(p.center()) < 8.0)
            })
            .max_by(|a, b| {
                let g = |p: &TilePos| Self::grain(self.land.idx(*p), e.id);
                g(a).total_cmp(&g(b))
            });
        if let Some(p) = spot {
            self.add_poi(PoiKind::SunkenHoard, p);
        }
    }

    // -- what people get to see --

    pub(super) fn hazard_views(&self, c: usize) -> Vec<HazardView> {
        let me = CivId(c as u16);
        (self.nature.hazards.iter())
            .filter_map(|e| {
                let stage = e.stage(self.tick);
                let ours = e.toll.get(&me.0);
                let aid = self.aid_views(c, e);
                if ours.is_none() && aid.is_empty() && !self.can_see(me, e.at) {
                    return None;
                }
                let until = match stage {
                    HazardStage::Omen => e.begins,
                    HazardStage::Raging => e.ends,
                    HazardStage::Aftermath => e.ends + AFTERMATH,
                };
                let t = ours.copied().unwrap_or_default();
                Some(HazardView {
                    id: e.id,
                    kind: e.kind,
                    at: e.at,
                    radius: e.radius,
                    stage,
                    ticks_left: until.saturating_sub(self.tick) as u32,
                    force: match e.bite {
                        b if b < 0.7 => 1,
                        b if b < 1.15 => 2,
                        _ => 3,
                    },
                    exposed: t.exposed,
                    ready: t.ready,
                    ours: ours.is_some(),
                    aid,
                })
            })
            .collect()
    }

    /// Where another levee would keep the most of the coming water off a realm's buildings, and off how many of them.
    pub(crate) fn levee_spot(&self, civ: CivId) -> Option<(TilePos, usize)> {
        let e = (self.nature.hazards.iter())
            .find(|e| e.kind == Hazard::Flood && self.tick < e.begins && e.toll.contains_key(&civ.0))?;
        let wet: BTreeSet<u32> = e.ground.iter().copied().collect();
        let levees: Vec<Pos> = (self.buildings.iter())
            .filter(|b| b.kind == BuildingKind::Levee)
            .map(Building::center)
            .collect();
        let at_risk: Vec<&Building> = (self.buildings.iter())
            .filter(|b| b.owner == civ && self.stake(e, &wet, &levees, b) == Some(false))
            .collect();
        let mut best: Option<(TilePos, usize)> = None;
        for b in &at_risk {
            for p in self.land.disc(b.center(), 4.0) {
                if self
                    .check_ground(BuildingKind::Levee, p, |o| o == Some(civ), Some(civ))
                    .is_err()
                {
                    continue;
                }
                let saved = (at_risk.iter())
                    .filter(|b| (self.land.square(b.at, b.size())).all(|q| p.center().dist(q.center()) <= LEVEE_REACH))
                    .count();
                if saved > best.map_or(0, |b| b.1) {
                    best = Some((p, saved));
                }
            }
        }
        best
    }
}
