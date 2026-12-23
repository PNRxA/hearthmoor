//! Rulers for realms without a human at the helm: rival civilisations, and stewards minding a realm while its player
//! is away.
//!
//! A ruler sees exactly what a human in its place would see, through the public views of [`Sim`], and acts only by
//! returning [`Command`]s. Orders may be refused; the ruler notices next time by looking at the world, and leaves
//! whatever did not work alone for a while.

mod army;
mod belief;
mod heroes;
mod life;
mod plan;
mod realm;
mod sea;
mod sites;
mod wild;

use crate::Sim;
use hm_content::*;
use hm_protocol::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const SECOND: u64 = TICKS_PER_SECOND as u64;
const MINUTE: u64 = 60 * SECOND;
/// Side of the squares in which foreign borders are remembered.
const CLAIM: i32 = 4;

/// What a ruler remembers between two calls to [`think`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    /// How often this ruler has thought so far.
    beats: u64,
    /// Recurring chores that are not due before a given tick.
    rest: BTreeMap<Chore, u64>,
    /// Buildings ordered last time, to check whether they appeared.
    ordered: Vec<(BuildingKind, TilePos)>,
    /// Sites that did not work out, until when.
    bad_sites: Vec<(BuildingKind, TilePos, u64)>,
    /// Goods the plan has been waiting for: which, and since when.
    waiting: Option<(Resource, u64)>,
    /// Foreign borders as last seen: owner + 1 for each square of `CLAIM` tiles, 0 for none.
    claims: Vec<u16>,
    /// Foreign town halls and trading places seen so far.
    places: BTreeMap<BuildingId, Place>,
    /// Where enemies last came close, and when.
    alarm: Option<(TilePos, u64)>,
    /// The strongest force that came close lately, fading slowly.
    menace: f32,
    mission: Option<Mission>,
    /// Settlers on their way: who, where to, since when.
    settling: Option<(UnitId, TilePos, u64)>,
    /// Squads going overseas.
    voyage: Option<sea::Voyage>,
    /// When hostile ships were last seen near ours.
    pirates_seen: u64,
    /// Ground being cleared for a wonder: which, where, since when.
    clearing: Option<(BuildingKind, TilePos, u64)>,
    /// The war being fought: against whom, since when, and the army's strength at the start.
    war: Option<(CivId, u64, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Place {
    owner: CivId,
    kind: BuildingKind,
    at: TilePos,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Mission {
    goal: Goal,
    at: TilePos,
    since: u64,
    /// Strength when setting out.
    force: f32,
    /// Mustered and marching.
    marching: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Goal {
    Camp(PoiId),
    Siege(CivId, BuildingId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Chore {
    Taxes,
    Roads,
    LinkTowns,
    Settle,
    Diplomacy,
    Peace,
    Market,
    Festival,
    Caravan,
    Walls,
    Mission,
    War,
    Muster,
    Disband,
    Defend,
    Scout,
    Policy,
    Life,
    Clear,
    Faith,
    Pilgrims,
    Agents,
    /// Sending an agent out.
    Errand,
    /// Helping a neighbour in need.
    Relief,
    /// Sending one to this realm.
    Bother(CivId),
    Repair(BuildingId),
    /// Joining this building to the road network.
    Road(BuildingId),
    /// Looking for a place for this kind of building.
    Site(BuildingKind),
    /// Opening a trade route between these two.
    Route(BuildingId, BuildingId),
    /// Making proposals to this realm.
    Court(CivId),
    // At sea
    Waters,
    SeaRaid,
    SeaTrade,
    Launch,
    Charts,
    Boarding,
    Ashore,
    /// Looking in on the heroes.
    Heroes,
    /// Sending them somewhere.
    Expedition,
    /// Giving away a relic.
    Present,
}

impl Memory {
    fn due(&self, chore: Chore, now: u64) -> bool {
        self.rest.get(&chore).is_none_or(|t| *t <= now)
    }
    fn pause(&mut self, chore: Chore, until: u64) {
        self.rest.insert(chore, until);
    }
    /// True at most once per `every` ticks.
    fn take(&mut self, chore: Chore, now: u64, every: u64) -> bool {
        let due = self.due(chore, now);
        if due {
            self.pause(chore, now + every);
        }
        due
    }
    fn forget_old(&mut self, now: u64) {
        self.bad_sites.retain(|b| b.2 > now);
        self.rest.retain(|_, t| *t > now);
    }
}

/// Leanings of a ruler; 1 is average.
#[derive(Clone, Copy, Debug)]
struct Persona {
    war: f32,
    trade: f32,
    science: f32,
    /// Fondness for monuments, gardens, walls and wonders.
    build: f32,
    /// Appetite for new towns.
    spread: f32,
}

impl Persona {
    fn new(culture: Culture, civ: CivId, mood: Temperament) -> Self {
        let [war, trade, science, build, spread] = match culture {
            Culture::Aldermoor => [0.8, 0.9, 0.9, 1.4, 1.1],
            Culture::Sunhaven => [0.8, 1.6, 0.9, 1.0, 1.1],
            Culture::Frostvale => [1.5, 0.8, 0.8, 0.8, 1.2],
            Culture::Rivermark => [0.6, 1.1, 1.6, 1.1, 0.9],
            Culture::Ironhold => [1.2, 0.9, 0.9, 1.3, 0.8],
            Culture::Starfall => [0.9, 1.0, 1.2, 1.2, 1.3],
        };
        // Two realms of the same culture still differ.
        let own = |salt: u64| 0.85 + 0.3 * chance(civ, salt);
        Self {
            war: war * own(1) * mood.war(),
            trade: trade * own(2),
            science: science * own(3),
            build: build * own(4),
            spread: spread * own(5),
        }
    }
}

/// A fixed random number in 0..1 for each civ and salt.
fn chance(civ: CivId, salt: u64) -> f32 {
    let mut x = (u64::from(civ.0) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ salt.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((x ^ (x >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

fn size(kind: BuildingKind) -> i32 {
    kind.def().size as i32
}

fn center(kind: BuildingKind, at: TilePos) -> Pos {
    let half = kind.def().size as f32 / 2.0;
    Pos::new(f32::from(at.x) + half, f32::from(at.y) + half)
}

fn done(b: &BuildingView) -> bool {
    !matches!(b.state, BuildingState::Constructing(_))
}

/// One of our town halls.
struct Town {
    id: BuildingId,
    center: Pos,
    /// Centre tile.
    x: i32,
    y: i32,
    /// Streets are laid out along the other axis.
    turned: bool,
    done: bool,
    houses: usize,
}

/// Everything a ruler has in mind during one call.
struct Mind<'a> {
    sim: &'a Sim,
    mem: &'a mut Memory,
    me: CivId,
    steward: bool,
    now: u64,
    persona: Persona,
    own: OwnCiv,
    age: Age,
    season: Season,
    w: i32,
    h: i32,
    mine: Vec<BuildingView>,
    /// Foreign buildings in sight.
    theirs: Vec<BuildingView>,
    towns: Vec<Town>,
    units: Vec<UnitView>,
    foes: Vec<UnitView>,
    civs: Vec<CivPublic>,
    prices: Vec<f32>,
    /// Tiles covered by any building in sight.
    taken: Vec<bool>,
    /// What may still be spent in this call.
    purse: Vec<f32>,
    /// `purse` never goes below this for optional things.
    reserve: Vec<f32>,
    out: Vec<Command>,
}

/// Decides what realm `civ` does now. Meant to be called about every 20 ticks.
///
/// Rival realms play to win. A `steward` only keeps the place in order: food, homes, repairs, defence and studies.
pub fn think(sim: &Sim, civ: CivId, steward: bool, memory: &mut Memory) -> Vec<Command> {
    let Some(mut mind) = Mind::new(sim, civ, steward, memory) else {
        return Vec::new();
    };
    mind.review();
    mind.save_for_town();
    mind.defend();
    mind.guard_waters();
    mind.repair();
    mind.dilemma();
    mind.offers();
    mind.heroes();
    match mind.mem.beats % 4 {
        0 => {
            mind.research();
            mind.taxes();
            if steward {
                mind.life();
            }
            mind.sue_for_peace();
        }
        2 if !steward => {
            mind.policies();
            mind.life();
            mind.beliefs();
            mind.shadows();
            mind.festival();
            mind.scouting();
            mind.sea();
            mind.settle();
            mind.caravans();
            mind.diplomacy();
            mind.relief();
            mind.campaign();
        }
        _ => {
            mind.levees();
            mind.build();
            mind.recruit();
            if !steward {
                mind.roads();
                mind.walls();
            }
            mind.trade();
        }
    }
    mind.out
}

impl<'a> Mind<'a> {
    fn new(sim: &'a Sim, me: CivId, steward: bool, mem: &'a mut Memory) -> Option<Self> {
        let civs = sim.civs_for(me);
        let culture = civs
            .iter()
            .find(|c| c.id == me)
            .map_or(Culture::Aldermoor, |c| c.culture);
        let own = sim.own(me);
        if own.stock.len() < Resource::COUNT {
            return None;
        }
        let (mine, theirs): (Vec<_>, Vec<_>) = sim.buildings_for(me).into_iter().partition(|b| b.owner == me);
        if mine.is_empty() {
            return None;
        }
        let (w, h) = sim.size();
        let (w, h) = (i32::from(w), i32::from(h));
        let mut taken = vec![false; (w * h) as usize];
        for b in mine.iter().chain(&theirs) {
            for (x, y) in square(b.kind, b.at) {
                if x < w && y < h {
                    taken[(y * w + x) as usize] = true;
                }
            }
        }
        let mut towns: Vec<Town> = mine
            .iter()
            .filter(|b| b.kind == BuildingKind::TownCenter)
            .map(|b| Town {
                id: b.id,
                center: center(b.kind, b.at),
                x: i32::from(b.at.x) + 1,
                y: i32::from(b.at.y) + 1,
                turned: (b.at.x ^ b.at.y) & 2 != 0,
                done: done(b),
                houses: 0,
            })
            .collect();
        for b in mine.iter().filter(|b| b.kind == BuildingKind::House) {
            let at = center(b.kind, b.at);
            if let Some(t) = towns
                .iter_mut()
                .min_by(|a, b| a.center.dist(at).total_cmp(&b.center.dist(at)))
            {
                t.houses += 1;
            }
        }
        let at_war = |o: CivId| civs.iter().any(|c| c.id == o && c.relation == Relation::War);
        let (units, others): (Vec<_>, Vec<_>) = sim.units_for(me).into_iter().partition(|u| u.owner == Some(me));
        let foes = others.into_iter().filter(|u| u.owner.is_none_or(at_war)).collect();
        let purse = own.stock.clone();
        // A steward spends only what is plainly spare.
        let reserve = purse
            .iter()
            .map(|s| if steward { (s * 0.4).max(60.0) } else { 0.0 })
            .collect();
        Some(Self {
            now: sim.tick(),
            persona: Persona::new(culture, me, sim.cfg.rules.temperament),
            age: Age::from_index(own.policies.len().max(1) - 1).unwrap_or(Age::Hearth),
            season: sim.world_info().season,
            prices: sim.market().0,
            sim,
            mem,
            me,
            steward,
            own,
            w,
            h,
            mine,
            theirs,
            towns,
            units,
            foes,
            civs,
            taken,
            purse,
            reserve,
            out: Vec::new(),
        })
    }

    /// Learns from what became of the last orders and keeps notes on what is in sight.
    fn review(&mut self) {
        let now = self.now;
        self.mem.beats += 1;
        // Halves in about ten minutes.
        self.mem.menace *= 0.9977;
        self.mem.forget_old(now);
        if self.mem.beats % 4 == 1 {
            self.note_borders();
        }
        for (kind, at) in std::mem::take(&mut self.mem.ordered) {
            if !self.mine.iter().any(|b| b.at == at && b.kind == kind) {
                self.mem.bad_sites.push((kind, at, now + 5 * MINUTE));
                if kind.is_wonder() {
                    // Most likely someone else has built it already.
                    self.mem.pause(Chore::Site(kind), now + 60 * MINUTE);
                }
            }
        }
        let trades = |k| {
            use BuildingKind::*;
            matches!(k, TownCenter | Market | Dock | TradingPost)
        };
        for b in self.theirs.iter().filter(|b| trades(b.kind) && done(b)) {
            let place = Place {
                owner: b.owner,
                kind: b.kind,
                at: b.at,
            };
            self.mem.places.insert(b.id, place);
        }
        // Forget places that are plainly no longer there.
        let (sim, me, theirs) = (self.sim, self.me, &self.theirs);
        self.mem.places.retain(|id, p| {
            let c = center(p.kind, p.at).tile();
            !sim.can_see(me, c) || theirs.iter().any(|b| b.id == *id)
        });
    }

    /// Remembers whose land is where, for when nobody is looking.
    fn note_borders(&mut self) {
        let columns = (self.w + CLAIM - 1) / CLAIM;
        let rows = (self.h + CLAIM - 1) / CLAIM;
        self.mem.claims.resize((columns * rows) as usize, 0);
        let sight = self.sim.sight(self.me);
        // One tile near the middle of each square speaks for all of it.
        for cy in 0..rows {
            for cx in 0..columns {
                let (x, y) = (
                    (cx * CLAIM + CLAIM / 2).min(self.w - 1),
                    (cy * CLAIM + CLAIM / 2).min(self.h - 1),
                );
                if sight[(y * self.w + x) as usize] == Sight::Visible {
                    let owner = self.sim.tile(TilePos::new(x as u16, y as u16)).owner;
                    self.mem.claims[(cy * columns + cx) as usize] =
                        owner.filter(|o| *o != self.me).map_or(0, |o| o.0 + 1);
                }
            }
        }
    }

    // -- small helpers --

    fn stock(&self, r: Resource) -> f32 {
        self.own.stock[r.index()]
    }
    fn rate(&self, r: Resource) -> f32 {
        self.own.rates[r.index()]
    }
    fn knows(&self, t: Tech) -> bool {
        self.own.known.contains(&t)
    }
    /// How many we have, building sites included.
    fn count(&self, kind: BuildingKind) -> usize {
        self.mine.iter().filter(|b| b.kind == kind).count()
    }
    fn count_done(&self, kind: BuildingKind) -> usize {
        self.mine.iter().filter(|b| b.kind == kind && done(b)).count()
    }
    /// On foot and on horseback. Warships are another matter.
    fn soldiers(&self) -> impl Iterator<Item = &UnitView> {
        (self.units.iter()).filter(|u| u.kind.is_military() && !u.kind.is_ship())
    }
    fn civ(&self, id: CivId) -> Option<&CivPublic> {
        self.civs.iter().find(|c| c.id == id)
    }
    /// The first resource we cannot spare for this.
    fn lacks(&self, cost: &[Amount]) -> Option<Resource> {
        cost.iter()
            .find(|(r, a)| self.purse[r.index()] - self.reserve[r.index()] < *a)
            .map(|(r, _)| *r)
    }
    fn affords(&self, cost: &[Amount]) -> bool {
        self.lacks(cost).is_none()
    }
    /// Takes a cost out of this call's budget, whether to spend it now or to save up for it.
    fn set_aside(&mut self, cost: &[Amount]) {
        for (r, a) in cost {
            self.purse[r.index()] -= a;
        }
    }
    /// The tile as this ruler knows it, if it has ever been seen. Out of sight, the lie of the land is remembered,
    /// foreign borders only roughly, and foreign roads not at all.
    fn tile(&self, x: i32, y: i32) -> Option<Tile> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let sight = *self.sim.sight(self.me).get((y * self.w + x) as usize)?;
        let mut t = self.sim.tile(TilePos::new(x as u16, y as u16));
        match sight {
            Sight::Unknown => return None,
            // Rulers always know their own land.
            Sight::Explored if t.owner != Some(self.me) => {
                let columns = (self.w + CLAIM - 1) / CLAIM;
                let claim = self.mem.claims.get((y / CLAIM * columns + x / CLAIM) as usize);
                t.owner = claim.and_then(|c| c.checked_sub(1)).map(CivId);
                t.road &= t.owner.is_none();
            }
            _ => {}
        }
        Some(t)
    }
    fn capital(&self) -> Pos {
        let at = self.sim.capital(self.me).map(TilePos::center);
        let near = |p: Pos| {
            self.towns
                .iter()
                .min_by(|a, b| a.center.dist(p).total_cmp(&b.center.dist(p)))
                .map(|t| t.center)
        };
        at.and_then(near)
            .or_else(|| self.towns.first().map(|t| t.center))
            .unwrap_or_else(|| center(self.mine[0].kind, self.mine[0].at))
    }
    /// Distance to our nearest town hall.
    fn home_dist(&self, p: Pos) -> f32 {
        self.towns.iter().map(|t| t.center.dist(p)).fold(f32::MAX, f32::min)
    }
    fn alarmed(&self) -> bool {
        self.mem.alarm.is_some_and(|(_, t)| self.now < t + 3 * MINUTE)
    }
    fn at_war(&self) -> bool {
        self.civs.iter().any(|c| c.relation == Relation::War)
    }
    /// A repeatable roll that changes every beat.
    fn roll(&self, salt: u64) -> f32 {
        chance(
            self.me,
            salt.wrapping_mul(7919)
                .wrapping_add(self.mem.beats.wrapping_mul(104_729)),
        )
    }
}

/// Tiles of a footprint.
fn square(kind: BuildingKind, at: TilePos) -> impl Iterator<Item = (i32, i32)> {
    let (x, y, s) = (i32::from(at.x), i32::from(at.y), size(kind));
    (0..s).flat_map(move |dy| (0..s).map(move |dx| (x + dx, y + dy)))
}

/// Tiles just outside a footprint, corners excluded.
fn border(kind: BuildingKind, at: TilePos) -> impl Iterator<Item = (i32, i32)> {
    let (x, y, s) = (i32::from(at.x), i32::from(at.y), size(kind));
    (0..s).flat_map(move |i| [(x + i, y - 1), (x + i, y + s), (x - 1, y + i), (x + s, y + i)])
}

#[cfg(test)]
mod tests;
