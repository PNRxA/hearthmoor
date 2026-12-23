use crate::*;
use hm_content::*;
use hm_words::say;
use serde::{Deserialize, Serialize};

/// Everything a ruler (human, steward or AI) can order. The simulation validates all of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Command {
    Build {
        kind: BuildingKind,
        at: TilePos,
    },
    /// Lay road (or bridges over shallows) on each tile, skipping those already done.
    BuildRoad {
        tiles: Vec<TilePos>,
    },
    RemoveRoad {
        tiles: Vec<TilePos>,
    },
    /// A line or loop of walls, skipping blocked tiles.
    BuildWall {
        tiles: Vec<TilePos>,
    },
    Demolish {
        building: BuildingId,
    },
    SetPaused {
        building: BuildingId,
        paused: bool,
    },
    /// `None` returns the building to automatic staffing.
    SetWorkers {
        building: BuildingId,
        workers: Option<u8>,
    },
    /// Higher is staffed first. Default is 1; range 0..=2.
    SetPriority {
        building: BuildingId,
        priority: u8,
    },
    Repair {
        building: BuildingId,
    },
    Train {
        building: BuildingId,
        unit: UnitKind,
    },
    /// Cancel the queue entry at `index`, refunding it.
    CancelTrain {
        building: BuildingId,
        index: u8,
    },
    SetRally {
        building: BuildingId,
        at: Option<Pos>,
    },

    Move {
        units: Vec<UnitId>,
        to: Pos,
        attack: bool,
    },
    AttackUnit {
        units: Vec<UnitId>,
        target: UnitId,
    },
    AttackBuilding {
        units: Vec<UnitId>,
        target: BuildingId,
    },
    Stop {
        units: Vec<UnitId>,
    },
    SetStance {
        units: Vec<UnitId>,
        stance: Stance,
    },
    /// Scouts only.
    AutoExplore {
        units: Vec<UnitId>,
        on: bool,
    },
    /// Settlers only: found a town on the spot.
    FoundTown {
        unit: UnitId,
    },
    Disband {
        units: Vec<UnitId>,
    },
    /// Go aboard a transport, which comes to the nearest shore if it is at rest.
    Embark {
        units: Vec<UnitId>,
        ship: UnitId,
    },
    /// Sail to the shore nearest to `at` and land there: everyone, or `only` one squad. They then walk on to `at`.
    Disembark {
        ships: Vec<UnitId>,
        at: Pos,
        only: Option<UnitId>,
    },

    Research {
        tech: Tech,
    },
    /// Replaces the research queue after the current tech.
    QueueResearch {
        techs: Vec<Tech>,
    },
    SetPolicy {
        slot: u8,
        policy: Option<Policy>,
    },
    SetTaxes {
        rate: TaxRate,
    },
    /// Costs gold and ale or food; lifts happiness for a day.
    HoldFestival,
    AnswerDilemma {
        dilemma: Dilemma,
        option: u8,
    },
    RenameTown {
        town: BuildingId,
        name: String,
    },
    /// Takes one of those offering their service, by their place in the list.
    HireGovernor {
        choice: u8,
    },
    /// Sends a governor to run a town, or back to the capital to wait. Whoever was there makes room.
    AssignGovernor {
        governor: u32,
        town: Option<BuildingId>,
    },
    DismissGovernor {
        governor: u32,
    },
    AnswerPlea {
        governor: u32,
        grant: bool,
    },
    /// Settles what a town is to be known for. The first choice is free.
    SetFocus {
        town: BuildingId,
        focus: Focus,
    },
    UpgradeHall {
        town: BuildingId,
    },
    StartProject {
        town: BuildingId,
        project: Project,
    },
    /// Gives up what the hall is busy with, for a full refund.
    CancelProject {
        town: BuildingId,
    },

    /// World market. Positive `amount` buys, negative sells.
    MarketTrade {
        resource: Resource,
        amount: i32,
    },
    /// Assign a caravan to run between two towns, markets, docks or trading posts, or a trade ship between two docks.
    CreateRoute {
        caravan: UnitId,
        from: BuildingId,
        to: BuildingId,
    },
    CancelRoute {
        route: RouteId,
    },

    Propose {
        to: CivId,
        deal: Deal,
    },
    Respond {
        offer: OfferId,
        accept: bool,
    },
    DeclareWar {
        on: CivId,
    },
    BreakPact {
        with: CivId,
    },
    SendGift {
        to: CivId,
        resource: Resource,
        amount: u32,
    },

    /// Takes an operating shrine, culture and a fee. Every faith can be founded only once.
    FoundFaith {
        faith: Faith,
        tenets: [Tenet; TENETS],
    },
    SetFaithStance {
        stance: FaithStance,
    },
    /// Wins somebody over to discreet work.
    HireAgent,
    /// Sends an agent to a town: one of another realm, or one of ours to stand guard.
    SendAgent {
        agent: u32,
        town: BuildingId,
        mission: Mission,
    },
    RecallAgent {
        agent: u32,
    },
    /// Pays whoever holds one of our agents.
    RansomAgent {
        agent: u32,
    },
    /// Lets somebody else's agent go for nothing.
    FreeCaptive {
        agent: u32,
    },
    /// Has the realm told what happens to one of its people, or no longer.
    Follow {
        person: PersonId,
        on: bool,
    },
    /// Sends carts to a neighbour struck by a flood, a fire or the like.
    SendAid {
        hazard: u32,
        to: CivId,
    },

    /// Takes whoever is asking into service as a hero, for a fee.
    HireHero,
    TurnAwayHero,
    /// Lets a hero go home for good.
    RetireHero {
        hero: PersonId,
    },
    /// Settles what a hero learns: the first or the second of the two on offer.
    LearnKnack {
        hero: PersonId,
        second: bool,
    },
    /// Gives a relic to a hero to carry, or puts it into the store room.
    CarryRelic {
        relic: Relic,
        hero: Option<PersonId>,
    },
    ShowRelic {
        relic: Relic,
        building: BuildingId,
    },
    /// Makes another realm a present of a relic.
    GiveRelic {
        relic: Relic,
        to: CivId,
    },
    /// Puts a hero at the head of a squad, or calls them home.
    LeadSquad {
        hero: PersonId,
        unit: Option<UnitId>,
    },
    /// `site` for places on the map. With `open`, allies have a while to join before the party leaves.
    SendExpedition {
        quest: Quest,
        site: Option<u32>,
        heroes: Vec<PersonId>,
        kit: Vec<Kit>,
        open: bool,
    },
    JoinExpedition {
        trip: u32,
        heroes: Vec<PersonId>,
    },
    /// Answers scene number `step`. From an ally who came along it is advice.
    DecideExpedition {
        trip: u32,
        step: u8,
        choice: u8,
    },
    RecallExpedition {
        trip: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Deal {
    Peace,
    /// Neither side may declare war without first breaking the pact.
    NonAggression,
    /// Trade routes between the two earn 50% more.
    TradePact,
    /// Shared vision, open gates and mutual defence.
    Alliance,
    /// A one-off swap.
    Exchange {
        give: Vec<(Resource, u32)>,
        take: Vec<(Resource, u32)>,
    },
    /// A relic for gold.
    Relic {
        relic: Relic,
        gold: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Stance {
    /// Chase anything hostile in sight.
    Aggressive,
    /// Fight what comes close, then return.
    #[default]
    Defensive,
    /// Never leave position.
    HoldGround,
}

/// Why an order was refused.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CommandError {
    NotEnough(Resource),
    NeedsTech(Tech),
    Blocked,
    OutsideTerritory,
    BadSite,
    TooCloseToTown,
    LimitReached,
    WonderTaken,
    NotEnoughPeople,
    NotYours,
    Gone,
    Protected,
    PactInForce,
    NotNow,
    Invalid,
    Truce(u32),
    NoRoom,
    TooClose,
    HallBusy,
    NeedsHall(u8),
    NeedsAge(Age),
    NoChair,
    NoSeaWay,
    Sworn,
    ShipFull,
    NeedsBuilding(BuildingKind),
    NeedsCulture(u32),
    FaithTaken,
    NoFaithLeft,
    CradleTaken,
    HasFaith,
    RulerAway,
    Allies,
    Sheltered,
    OnGuard(u32),
    AgentBusy,
    UnseenTown,
    HeroBusy,
    HeroHurt,
    HeroesFull,
    TripUnderWay,
    PartyFull(u8),
    LeadAtHome,
    ShelfFull,
}

impl CommandError {
    /// For players to read, without a full stop.
    pub fn word(&self) -> String {
        match *self {
            Self::NotEnough(r) => say!("Not enough of this: {goods}", goods = r.word()),
            Self::NeedsTech(t) => say!("Requires a discovery: {technology}", technology = t.word()),
            Self::Blocked => say!("Something is in the way"),
            Self::OutsideTerritory => say!("Outside your borders"),
            Self::BadSite => say!("The land here is unsuitable"),
            Self::TooCloseToTown => say!("Too close to another town"),
            Self::LimitReached => say!("You have as many of these as you can"),
            Self::WonderTaken => say!("Another realm already completed this wonder"),
            Self::NotEnoughPeople => say!("Not enough citizens"),
            Self::NotYours => say!("You cannot order that"),
            Self::Gone => say!("That is no longer there"),
            Self::Protected => say!("This realm is protected from war for now"),
            Self::PactInForce => say!("A pact stands in the way"),
            Self::NotNow => say!("Not possible right now"),
            Self::Invalid => say!("That order makes no sense"),
            Self::Truce(n) => {
                say!(n => "They must have fair warning. War can begin in {n} second", "They must have fair warning. War can begin in {n} seconds")
            }
            Self::NoRoom => say!("There is no room in the stores for that"),
            Self::TooClose => say!("Those places are too close together to trade between"),
            Self::HallBusy => say!("The town hall is busy with something else"),
            Self::NeedsHall(n) => say!(
                "Needs a better hall: {hall}",
                hall = HALLS[usize::from(n).clamp(1, HALLS.len()) - 1].word()
            ),
            Self::NeedsAge(a) => say!("Too early. It takes an age: {age}", age = a.word()),
            Self::NoChair => say!("Every governor's chair is taken. Another town would mean another chair"),
            Self::NoSeaWay => say!("No ship can get there"),
            Self::Sworn => say!("You have sworn never to build one"),
            Self::ShipFull => say!("There is no room left aboard"),
            Self::NeedsBuilding(k) => say!("Needs a working building: {building}", building = k.word()),
            Self::NeedsCulture(n) => say!("Needs {n} culture", n),
            Self::FaithTaken => say!("Another realm has founded that one"),
            Self::NoFaithLeft => say!("Every faith there is has been founded"),
            Self::CradleTaken => say!("Your shrines stand where another faith began. Build one in another town"),
            Self::HasFaith => say!("You have founded a faith already"),
            Self::RulerAway => say!("Their ruler is away. It would not be sporting"),
            Self::Allies => say!("One does not do that to an ally"),
            Self::Sheltered => say!("You are protected yourself for now. Leave others in peace as well"),
            Self::OnGuard(n) => {
                say!(n => "Everyone there is on their guard. Try again in {n} second", "Everyone there is on their guard. Try again in {n} seconds")
            }
            Self::AgentBusy => say!("That agent is busy"),
            Self::UnseenTown => say!("You have never seen that town"),
            Self::HeroBusy => say!("That hero is busy"),
            Self::HeroHurt => say!("That hero is hurt and needs rest"),
            Self::HeroesFull => {
                say!("You have as many heroes as people can keep apart. Another age brings another place")
            }
            Self::TripUnderWay => say!("Somebody is on the way there already"),
            Self::PartyFull(n) => say!("A party has room for {n}", n),
            Self::LeadAtHome => say!("Heroes take over a squad on your own land"),
            Self::ShelfFull => say!("There is no room to show another relic there"),
        }
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&hm_words::english(&self.word()))
    }
}

impl std::error::Error for CommandError {}
