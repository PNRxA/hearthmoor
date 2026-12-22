//! What the client is allowed to see. The simulation produces these; the server diffs and sends them.

use crate::*;
use hm_content::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tile {
    pub terrain: Terrain,
    pub feature: Feature,
    pub road: bool,
    /// Whose borders this lies in.
    pub owner: Option<CivId>,
    /// Water, silt, fire or ash on top of it all.
    pub cover: Cover,
}

impl Tile {
    /// Yield multiplier for farms and pastures, whatever lies on top included.
    pub fn fertility(&self) -> f32 {
        self.terrain.fertility() * self.cover.fertility()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[repr(u8)]
pub enum Sight {
    #[default]
    Unknown = 0,
    /// Seen before; shown dimmed and possibly out of date.
    Explored = 1,
    Visible = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum BuildingState {
    /// 0..1
    Constructing(f32),
    Working,
    /// Houses, wells, walls: nothing to do, nothing wrong.
    Passive,
    Paused,
    NoWorkers,
    MissingInput(Resource),
    StorageFull(Resource),
    Burning,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BuildingView {
    pub id: BuildingId,
    pub kind: BuildingKind,
    pub owner: CivId,
    /// North-west tile of the footprint.
    pub at: TilePos,
    /// Of houses and town halls, 1..=4; 1 for everything else.
    pub tier: u8,
    pub hp: f32,
    pub max_hp: f32,
    pub state: BuildingState,
    /// Town name, for town halls.
    pub name: Option<String>,
    /// What the town is known for, and its rank in that, for town halls.
    pub focus: Option<(Focus, u8)>,
    /// The faith the town keeps, for town halls.
    pub faith: Option<Faith>,
    /// Only sent to the owner.
    pub detail: Option<BuildingDetail>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BuildingDetail {
    pub workers: u8,
    /// `None` = automatic.
    pub workers_wanted: Option<u8>,
    pub priority: u8,
    /// 0..; site quality times bonuses. 1.0 is nominal.
    pub efficiency: f32,
    /// Fraction of the current production cycle.
    pub progress: f32,
    /// Net flows per minute; negative values are consumption.
    pub flows: Vec<(Resource, f32)>,
    pub residents: u8,
    pub capacity: u8,
    /// Services this house currently receives.
    pub services: Vec<Service>,
    /// What a house lacks for its next tier.
    pub missing: Vec<Service>,
    pub queue: Vec<UnitKind>,
    /// Progress of `queue[0]`, 0..1.
    pub train_progress: f32,
    pub rally: Option<Pos>,
    /// What the wild is doing to it.
    pub trouble: Option<Trouble>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitActivity {
    Idle,
    Moving,
    Fighting,
    Trading,
    Exploring,
    Fishing,
}

/// A squad below deck.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Passenger {
    pub id: UnitId,
    pub kind: UnitKind,
    /// 0..1
    pub hp: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitView {
    pub id: UnitId,
    pub kind: UnitKind,
    /// `None` for raiders.
    pub owner: Option<CivId>,
    pub pos: Pos,
    pub hp: f32,
    pub max_hp: f32,
    pub activity: UnitActivity,
    /// Who it is hitting, so the client can draw arrows and swings.
    pub target: Option<Pos>,
    pub stance: Stance,
    /// 0..=3, from combat experience.
    pub rank: u8,
    /// Who is aboard. Only sent to the owner.
    pub cargo: Vec<Passenger>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PoiView {
    pub id: PoiId,
    pub kind: PoiKind,
    pub at: TilePos,
    /// Explored ruins stay on the map, emptied.
    pub spent: bool,
}

/// A line in a breakdown tooltip: ("Taxes", -9.0).
pub type Factor = (String, f32);

/// The full private state of one civilisation, for its rulers' eyes only.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct OwnCiv {
    /// Indexed by `Resource::index()`.
    pub stock: Vec<f32>,
    /// Net change per minute.
    pub rates: Vec<f32>,
    /// Storage cap for each resource except gold, which is uncapped.
    pub storage: f32,
    pub population: u32,
    pub housing: u32,
    pub employed: u32,
    pub jobs: u32,
    pub builders: u32,
    /// 0..100
    pub happiness: f32,
    pub happiness_factors: Vec<Factor>,
    /// 0..100
    pub health: f32,
    pub health_factors: Vec<Factor>,
    /// Citizens per minute; negative when shrinking.
    pub growth: f32,
    /// Points per minute.
    pub knowledge_rate: f32,
    pub culture: f32,
    pub culture_rate: f32,
    pub researching: Option<Tech>,
    /// Points invested in the current tech.
    pub research_points: f32,
    pub research_queue: Vec<Tech>,
    pub known: Vec<Tech>,
    /// One slot per age reached.
    pub policies: Vec<Option<Policy>>,
    pub taxes: Option<TaxRate>,
    pub festival_ticks: u32,
    pub festival_cooldown: u32,
    pub upkeep: f32,
    pub score: ScoreCard,
    pub routes: Vec<RouteView>,
    pub offers: Vec<OfferView>,
    pub dilemma: Option<DilemmaView>,
    pub objectives: Vec<ObjectiveView>,
    /// Ticks of newcomer protection left.
    pub protected_ticks: u32,
    /// Active temporary effects: (label, ticks left).
    pub modifiers: Vec<(String, u32)>,
    pub life: LifeView,
    pub faith: FaithView,
    pub agents: AgentsView,
    /// The scenario being played, if any.
    pub trial: Option<TrialView>,
}

#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct ScoreCard {
    pub people: u32,
    pub land: u32,
    pub knowledge: u32,
    pub culture: u32,
    pub wealth: u32,
    pub might: u32,
    pub wonders: u32,
    /// From deeds, festivals and the saga of the realm.
    pub prestige: u32,
}

impl ScoreCard {
    pub fn total(&self) -> u32 {
        self.people
            + self.land
            + self.knowledge
            + self.culture
            + self.wealth
            + self.might
            + self.wonders
            + self.prestige
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RouteView {
    pub id: RouteId,
    pub caravan: UnitId,
    pub from: BuildingId,
    pub to: BuildingId,
    /// "Oakhearth to Isgard"
    pub label: String,
    pub gold_per_minute: f32,
    /// Sailed by a trade ship.
    pub by_sea: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OfferView {
    pub id: OfferId,
    pub from: CivId,
    pub to: CivId,
    pub deal: Deal,
    pub ticks_left: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DilemmaView {
    pub dilemma: Dilemma,
    pub ticks_left: u32,
}

/// A guiding goal. New players get a tutorial chain; veterans get ambitions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObjectiveView {
    /// Stable id such as "first_farm", so the UI can attach hints.
    pub id: String,
    pub title: String,
    pub hint: String,
    pub progress: u32,
    pub goal: u32,
    /// "+50 wood"
    pub reward: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Relation {
    War,
    Neutral,
    NonAggression,
    Allied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ruler {
    Human,
    /// Left by its player and kept running until they return.
    Steward,
    Ai,
    Fallen,
}

/// What everyone knows about a civilisation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CivPublic {
    pub id: CivId,
    pub name: String,
    pub culture: Culture,
    /// Index into the banner palette (0..16). Unique among living civs.
    pub color: u8,
    pub ruler: Ruler,
    /// Names of the humans ruling it right now.
    pub rulers: Vec<String>,
    pub age: Age,
    pub score: u32,
    pub population: u32,
    pub capital: Option<TilePos>,
    /// From the receiving civ's point of view.
    pub relation: Relation,
    pub trade_pact: bool,
    /// AI attitude to the receiver, -100..100. 0 for humans.
    pub opinion: i8,
    /// Whether the receiver has met them. Unmet civs hide everything but their name and wonders.
    pub met: bool,
    /// Finished wonders they hold. Known to all, met or not: word of a wonder travels.
    pub wonders: Vec<BuildingKind>,
    /// Eras named after them. Known to all.
    pub laurels: u8,
    /// The festival their streets are decorated for.
    pub feast: Option<Season>,
    /// What most of their people believe, and how they treat others.
    pub faith: Option<Faith>,
    pub stance: FaithStance,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldInfo {
    pub tick: u64,
    pub season: Season,
    pub year: u32,
    /// 0..1 through the day; 0.25 is sunrise, 0.75 sunset.
    pub time_of_day: f32,
    pub weather: Weather,
    /// 0 while paused (solo games only), 1 to 3, or [`HALF_SPEED`]. See [`WorldInfo::pace`].
    pub speed: u8,
}

/// The speed for those who like to take their time: half of the usual one. Comes after the others only as a number.
pub const HALF_SPEED: u8 = 4;

/// How many seconds of the world pass in one of ours at a speed.
pub fn pace_of(speed: u8) -> f32 {
    if speed == HALF_SPEED { 0.5 } else { f32::from(speed) }
}

impl WorldInfo {
    pub fn pace(&self) -> f32 {
        pace_of(self.speed)
    }
}

impl Default for WorldInfo {
    fn default() -> Self {
        Self {
            tick: 0,
            season: Season::Spring,
            year: 1,
            time_of_day: 0.3,
            weather: Weather::Clear,
            speed: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoticeKind {
    Info,
    Good,
    Warning,
    Danger,
    /// World-scale events, shown as a banner to everyone.
    Epic,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Notice {
    pub kind: NoticeKind,
    pub text: String,
    /// Where to fly the camera when clicked.
    pub at: Option<TilePos>,
}

/// One-shot visuals and sounds, sent only to civs that can see the spot.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Fx {
    Built { at: TilePos, kind: BuildingKind },
    Destroyed { at: TilePos, kind: BuildingKind },
    UnitDied { at: Pos, kind: UnitKind },
    Shot { from: Pos, to: Pos, siege: bool },
    HouseUpgraded { at: TilePos },
    TownFounded { at: TilePos },
    Coins { at: Pos, amount: u32 },
}
