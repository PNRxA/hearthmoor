use crate::*;
use hm_content::*;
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

    /// World market. Positive `amount` buys, negative sells.
    MarketTrade {
        resource: Resource,
        amount: i32,
    },
    /// Assign an idle caravan to run between two towns, markets, docks or trading posts.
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

/// Why an order was refused. The `Display` text is shown to the player as is.
#[derive(Clone, Debug, PartialEq, thiserror::Error, Serialize, Deserialize)]
pub enum CommandError {
    #[error("Not enough {}", .0.name())]
    NotEnough(Resource),
    #[error("Requires {}", .0.name())]
    NeedsTech(Tech),
    #[error("Something is in the way")]
    Blocked,
    #[error("Outside your borders")]
    OutsideTerritory,
    #[error("The land here is unsuitable")]
    BadSite,
    #[error("Too close to another town")]
    TooCloseToTown,
    #[error("You have as many of these as you can")]
    LimitReached,
    #[error("Another realm already completed this wonder")]
    WonderTaken,
    #[error("Not enough citizens")]
    NotEnoughPeople,
    #[error("You cannot order that")]
    NotYours,
    #[error("That is no longer there")]
    Gone,
    #[error("This realm is protected from war for now")]
    Protected,
    #[error("A pact stands in the way")]
    PactInForce,
    #[error("Not possible right now")]
    NotNow,
    #[error("That order makes no sense")]
    Invalid,
    #[error("They must have fair warning. War can begin in {0} seconds")]
    Truce(u32),
    #[error("There is no room in the stores for that")]
    NoRoom,
    #[error("Those places are too close together to trade between")]
    TooClose,
}
