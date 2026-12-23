//! Everything that makes up a world, apart from the tiles.

use crate::mods::{Mods, TempKind};
use crate::objectives::Goals;
use crate::table::Keyed;
use crate::{Controller, ai, naval};
use hm_content::*;
use hm_protocol::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(crate) type Stock = [f32; Resource::COUNT];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Temp {
    pub kind: TempKind,
    pub until: u64,
}

/// Recurring notices that must not repeat too often.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Nag {
    Starving,
    StorageFull,
    Broke,
    UnderAttack,
    UnitLost,
    IdleScholars,
    Unhappy,
    Homeless,
    Fire,
    RaidSighted,
    CaravanLost,
    NoWay,
    Winter,
    Meeting,
    Pilgrims,
    Stranger,
    Wolves,
    Bears,
    Neighbour,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Civ {
    pub id: CivId,
    pub name: String,
    pub culture_kind: Culture,
    pub controller: Controller,
    pub color: u8,
    pub fallen: bool,
    /// When it was founded.
    pub since: u64,

    pub stock: Stock,
    pub rates: Stock,
    /// `rates` without the jitter of workplaces that stop and start, for people to read.
    pub flows: Stock,
    pub storage: f32,
    pub pop: u32,
    /// Fraction of the next citizen, positive or negative.
    pub pop_part: f32,
    pub housing: u32,
    pub employed: u32,
    pub jobs: u32,
    pub builders: u32,
    pub growth: f32,

    pub happiness: f32,
    pub happiness_factors: Vec<Factor>,
    pub health: f32,
    pub health_factors: Vec<Factor>,
    /// Share of citizens living within reach of each service.
    pub coverage: [f32; Service::COUNT],

    pub tech_mask: u64,
    /// Points put into each tech so far.
    pub tech_points: Vec<f32>,
    pub researching: Option<Tech>,
    pub research_queue: Vec<Tech>,
    /// Points earned while nothing was being researched.
    pub spare_points: f32,
    pub knowledge_rate: f32,
    pub age: Age,

    pub policies: Vec<Option<Policy>>,
    pub taxes: TaxRate,
    pub culture: f32,
    pub culture_rate: f32,
    pub festival_ready: u64,
    pub temps: Vec<Temp>,
    pub mods: Mods,
    pub mods_dirty: bool,
    pub upkeep: f32,
    /// Roads ordered and paid for, but not laid yet.
    pub roadworks: VecDeque<TilePos>,

    pub protected_until: u64,
    /// Raiders fight back against a protected realm that attacked them until this tick.
    pub provoked_until: u64,
    /// Raids suffered so far, and the earliest tick of the next one.
    pub raids: u32,
    pub next_raid: u64,
    /// Seconds without food, and without money for upkeep.
    pub hungry: u32,
    pub broke: u32,
    /// Seconds at war, fading in peace.
    pub weariness: u32,

    pub dilemma: Option<(Dilemma, u64)>,
    pub next_dilemma: u64,

    pub opinions: BTreeMap<u16, f32>,
    /// Worth of recent gifts from each realm, fading with time. Each further one impresses less.
    pub gifts: BTreeMap<u16, f32>,
    /// Until when further proposals from each realm arrive without a notice.
    pub heralds: BTreeMap<u16, u64>,
    pub met: BTreeSet<u16>,
    pub nags: BTreeMap<Nag, u64>,
    /// Kinds of building ever completed, as a bit mask.
    pub built: u128,
    pub best_house: u8,

    pub trades: u32,
    pub explored_sites: u32,
    pub camps_cleared: u32,
    pub land: u32,
    pub score: ScoreCard,
    pub goals: Goals,
    pub life: crate::life::Life,
    pub memory: ai::Memory,
    #[serde(with = "crate::save::packed_sight")]
    pub sight: Vec<Sight>,
    pub all_seeing: bool,
}

impl Civ {
    pub fn knows(&self, t: Tech) -> bool {
        self.tech_mask >> t.index() & 1 == 1
    }
    pub fn known(&self) -> impl Iterator<Item = Tech> + '_ {
        Tech::ALL.iter().copied().filter(|t| self.knows(*t))
    }
    pub fn tech_count(&self) -> u32 {
        self.tech_mask.count_ones()
    }
    pub fn has(&self, r: Resource) -> f32 {
        self.stock[r.index()]
    }
    /// Adds goods up to the storage cap. Existing excess is kept but does not grow.
    pub fn gain(&mut self, r: Resource, amount: f32) {
        let s = &mut self.stock[r.index()];
        if r == Resource::Gold {
            *s = (*s + amount).max(0.0);
        } else {
            *s = (*s + amount).min(s.max(self.storage)).max(0.0);
        }
    }
    /// How much more of something fits in the stores. There is no limit to gold.
    pub fn room(&self, r: Resource) -> f32 {
        if r == Resource::Gold {
            f32::INFINITY
        } else {
            (self.storage - self.has(r)).max(0.0)
        }
    }
    /// Takes up to `amount`, returning what was actually there.
    pub fn take(&mut self, r: Resource, amount: f32) -> f32 {
        let s = &mut self.stock[r.index()];
        let got = amount.min(*s).max(0.0);
        *s -= got;
        got
    }
    pub fn lacks(&self, cost: &[Amount]) -> Option<Resource> {
        cost.iter().find(|(r, a)| self.has(*r) + 0.001 < *a).map(|(r, _)| *r)
    }
    pub fn pay(&mut self, cost: &[Amount]) -> Result<(), CommandError> {
        if let Some(r) = self.lacks(cost) {
            return Err(CommandError::NotEnough(r));
        }
        for (r, a) in cost {
            self.take(*r, *a);
        }
        Ok(())
    }
    /// Refunds ignore the storage cap so cancelling never destroys goods.
    pub fn refund(&mut self, cost: &[Amount], share: f32) {
        for (r, a) in cost {
            self.stock[r.index()] += a * share;
        }
    }
    pub fn temp(&self, kind: TempKind) -> Option<u64> {
        self.temps.iter().find(|t| t.kind == kind).map(|t| t.until)
    }
    pub fn set_temp(&mut self, kind: TempKind, until: u64) {
        self.temps.retain(|t| t.kind != kind);
        self.temps.push(Temp { kind, until });
        self.mods_dirty = true;
    }
    pub fn clear_temp(&mut self, kind: TempKind) {
        self.temps.retain(|t| t.kind != kind);
        self.mods_dirty = true;
    }
    pub fn stock_value(&self) -> f32 {
        Resource::ALL.iter().map(|r| self.has(*r) * r.base_price()).sum()
    }
}

/// Why a workplace stands still.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Stall {
    Input(Resource),
    Full(Resource),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Building {
    pub id: BuildingId,
    pub kind: BuildingKind,
    pub owner: CivId,
    pub at: TilePos,
    /// The town hall this belongs to (itself, for town halls).
    pub town: BuildingId,
    pub name: Option<String>,
    /// Fraction of full strength.
    pub hp: f32,
    pub done: bool,
    /// Construction progress, 0..1.
    pub built: f32,
    pub builders: u8,

    pub tier: u8,
    /// Seconds towards the next tier (positive) or losing this one (negative).
    pub tier_secs: i32,
    pub residents: u32,
    pub capacity: u32,
    /// Bit mask of services reaching this house.
    pub services: u8,

    pub workers: u8,
    pub wanted: Option<u8>,
    pub priority: u8,
    pub paused: bool,
    pub stall: Option<Stall>,
    pub progress: f32,
    /// Inputs for the current cycle have been taken.
    pub started: bool,
    pub site: f32,
    pub side: f32,
    pub connected: bool,
    pub milled: bool,
    pub efficiency: f32,

    pub queue: Vec<UnitKind>,
    pub train: f32,
    pub rally: Option<Pos>,

    /// What the wild is doing to it this second, and the share of its work that still gets done.
    pub trouble: Option<Trouble>,
    pub strain: f32,
    /// Seconds of fire left.
    pub burning: u16,
    pub repairing: bool,
    pub last_hit: u64,
    pub cooldown: u16,

    /// Town halls: culture gathered by this town and the border radius it earns.
    pub culture: f32,
    pub reach: f32,
}

impl Keyed for Building {
    fn key(&self) -> u32 {
        self.id.0
    }
}

impl Building {
    pub fn new(id: BuildingId, kind: BuildingKind, owner: CivId, at: TilePos) -> Self {
        Self {
            id,
            kind,
            owner,
            at,
            town: id,
            name: None,
            hp: 0.1,
            done: false,
            built: 0.0,
            builders: 0,
            tier: 1,
            tier_secs: 0,
            residents: 0,
            capacity: 0,
            services: 0,
            workers: 0,
            wanted: None,
            priority: 1,
            paused: false,
            stall: None,
            progress: 0.0,
            started: false,
            site: 1.0,
            side: 0.0,
            connected: false,
            milled: false,
            efficiency: 1.0,
            queue: Vec::new(),
            train: 0.0,
            rally: None,
            trouble: None,
            strain: 1.0,
            burning: 0,
            repairing: false,
            last_hit: 0,
            cooldown: 0,
            culture: 0.0,
            reach: 0.0,
        }
    }
    pub fn def(&self) -> &'static BuildingDef {
        self.kind.def()
    }
    pub fn size(&self) -> u32 {
        self.def().size
    }
    pub fn center(&self) -> Pos {
        crate::land::center(self.at, self.size())
    }
    /// Finished, allowed to run and not on fire.
    pub fn active(&self) -> bool {
        self.done && !self.paused && self.burning == 0
    }
    /// Active and staffed, if it needs staff.
    pub fn operating(&self) -> bool {
        self.active() && (self.def().workers == 0 || self.workers > 0)
    }
    pub fn staffing(&self) -> f32 {
        match self.def().workers {
            0 => 1.0,
            n => f32::from(self.workers) / n as f32,
        }
    }
    pub fn is_town(&self) -> bool {
        self.kind == BuildingKind::TownCenter
    }
    pub fn full_hp(&self, walls: f32) -> f32 {
        let tier = 1.0 + 0.4 * (f32::from(self.tier) - 1.0);
        self.def().hp * tier * crate::mods::mult(walls)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Target {
    Unit(UnitId),
    Building(BuildingId),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Order {
    Idle,
    Move {
        to: Pos,
        attack: bool,
    },
    Attack(Target),
    /// Going aboard this ship.
    Board(UnitId),
    /// Putting passengers ashore as close to `at` as the coast allows: all of them, or one.
    Land {
        at: Pos,
        only: Option<UnitId>,
    },
    /// Walking back to the guarded spot after a chase.
    Return,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum RaidPhase {
    Guard,
    Raid { on: CivId, until: u64 },
    Home,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Raider {
    pub camp: PoiId,
    pub phase: RaidPhase,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Unit {
    pub id: UnitId,
    pub kind: UnitKind,
    pub owner: Option<CivId>,
    pub pos: Pos,
    /// Fraction of full strength.
    pub hp: f32,
    pub xp: f32,
    pub stance: Stance,
    pub order: Order,
    /// Where it stands when idle.
    pub post: Pos,
    pub target: Option<Target>,
    pub path: Vec<Pos>,
    /// Waiting for a path to here since this tick.
    pub want: Option<(Pos, u64)>,
    pub heading: Pos,
    pub stuck: u8,
    pub cooldown: u16,
    /// Ticks of uninterrupted movement, for cavalry charges.
    pub run: u16,
    pub last_fight: u64,
    /// Not looking for new targets until this tick.
    pub calm_until: u64,
    /// After a chase that got no closer: no further search for a way to the target until this tick.
    pub balked_until: u64,
    pub explore: bool,
    pub route: Option<RouteId>,
    pub raider: Option<Raider>,
    pub shown_target: Option<Pos>,
    pub moving: bool,
    /// Squads below deck. They are nowhere else in the world.
    pub cargo: Vec<Unit>,
    /// What a fishing boat is up to.
    pub trip: Option<naval::Trip>,
}

impl Keyed for Unit {
    fn key(&self) -> u32 {
        self.id.0
    }
}

impl Unit {
    pub fn def(&self) -> &'static UnitDef {
        self.kind.def()
    }
    /// 0..=3
    pub fn rank(&self) -> u8 {
        match self.xp {
            x if x >= 900.0 => 3,
            x if x >= 400.0 => 2,
            x if x >= 140.0 => 1,
            _ => 0,
        }
    }
    pub fn full_hp(&self, hp_mod: f32) -> f32 {
        self.def().hp * crate::mods::mult(hp_mod) * (1.0 + 0.08 * f32::from(self.rank()))
    }
}

/// The part of a raider camp that grows and plots.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Camp {
    pub born: u64,
    pub next_recruit: u64,
    pub next_raid: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Poi {
    pub id: PoiId,
    pub kind: PoiKind,
    pub at: TilePos,
    /// Tick it was emptied.
    pub spent: Option<u64>,
    pub camp: Option<Camp>,
}

impl Keyed for Poi {
    fn key(&self) -> u32 {
        self.id.0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Route {
    pub id: RouteId,
    pub civ: CivId,
    /// A caravan or a trade ship.
    pub caravan: UnitId,
    pub from: BuildingId,
    pub to: BuildingId,
    /// Walking towards `to`.
    pub outbound: bool,
    pub wait_until: u64,
    pub leg_start: u64,
    pub failures: u8,
    /// Gold per minute, measured over recent legs.
    pub income: f32,
}

impl Keyed for Route {
    fn key(&self) -> u32 {
        self.id.0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Offer {
    pub id: OfferId,
    pub from: CivId,
    pub to: CivId,
    pub deal: Deal,
    pub until: u64,
}

impl Keyed for Offer {
    fn key(&self) -> u32 {
        self.id.0
    }
}

/// Standing between two civs. Stored once, with the lower id first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Pact {
    pub relation: Relation,
    pub trade: bool,
    /// No war may be declared before this tick.
    pub truce_until: u64,
    /// Tiles where their borders touch.
    pub friction: u32,
}

impl Default for Pact {
    fn default() -> Self {
        Self {
            relation: Relation::Neutral,
            trade: false,
            truce_until: 0,
            friction: 0,
        }
    }
}

/// World prices drift around their base value; `pressure` is the logarithm of the deviation.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Market {
    pub pressure: Stock,
    /// Where each price is currently drifting to.
    pub trend: Stock,
    pub history: Vec<Vec<f32>>,
}

/// `Civ::built` has a bit for every kind.
const _: () = assert!(BuildingKind::COUNT <= u128::BITS as usize);
