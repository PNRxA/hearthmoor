//! What a realm is remembered for: the long saga of each, and the great deeds only one can be first to do.

use crate::{Age, Focus, Tech};

kinds! {
    /// Open to all realms, and won by the first.
    Deed {
        RoundTheWorld = "round_the_world", "Round the World";
        FiveHundredHearths = "five_hundred_hearths", "Five Hundred Hearths";
        TenAlliesTrade = "ten_allies_trade", "Ten Allies' Worth of Trade";
        TheLongTable = "the_long_table", "The Long Table";
        QuietRoads = "quiet_roads", "Quiet Roads";
        ThreeWonders = "three_wonders", "Three Wonders, One Banner";
        CrownOfTowns = "crown_of_towns", "A Crown of Towns";
        EveryPageTurned = "every_page_turned", "Every Page Turned";
    }
}

pub struct DeedDef {
    pub desc: &'static str,
    /// Told to the whole world, after the name of the realm.
    pub news: &'static str,
    pub goal: u32,
    /// How much more it takes in each later era. Those with 0 are done once in the history of the world.
    pub again: u32,
}

/// Prestige for being the first.
pub const DEED_PRESTIGE: u32 = 120;
/// Prestige for whoever an era is named after.
pub const ERA_PRESTIGE: u32 = 300;

impl Deed {
    pub const fn def(self) -> &'static DeedDef {
        const T: &[DeedDef; Deed::COUNT] = &[
            DeedDef {
                desc: "Scout the whole edge of the known world, all the way around.",
                news: "has walked the whole edge of the world and come home by the other side.",
                goal: 100,
                again: 0,
            },
            DeedDef {
                desc: "Rule over five hundred citizens.",
                news: "is home to more people than anyone thought could share a pump.",
                goal: 500,
                again: 250,
            },
            DeedDef {
                desc: "Earn 8,000 gold with caravans that call on other realms.",
                news: "has worn grooves in the road with coin.",
                goal: 8000,
                again: 8000,
            },
            DeedDef {
                desc: "Be allied with three realms at once.",
                news: "has sat three allies down at one table, and everyone kept their knives for the meat.",
                goal: 3,
                again: 0,
            },
            DeedDef {
                desc: "Destroy eight raider camps.",
                news: "has made the roads so quiet that travellers complain of boredom.",
                goal: 8,
                again: 8,
            },
            DeedDef {
                desc: "Hold three finished wonders.",
                news: "holds three wonders of the world, and has begun charging for the view.",
                goal: 3,
                again: 0,
            },
            DeedDef {
                desc: "Have four towns of rank 4 or better in whatever they are known for.",
                news: "has four towns known in every land, and one of them is even modest about it.",
                goal: 4,
                again: 1,
            },
            DeedDef {
                desc: "Discover everything there is to discover.",
                news: "has turned the last page, and is asking who wrote it.",
                goal: Tech::COUNT as u32,
                again: 0,
            },
        ];
        &T[self as usize]
    }
    /// What it takes in an era, the first being 1.
    pub const fn goal(self, era: u32) -> u32 {
        self.def().goal + self.def().again * era.saturating_sub(1)
    }
}

/// What a chapter of the saga asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SagaGoal {
    People,
    Culture,
    Sites,
    Reach(Age),
    Towns,
    Governors,
    /// Halls of at least this level.
    Hall(u8),
    /// Towns with at least this rank in their focus.
    Rank(u8),
    Routes,
    Wonders,
    Manors,
    Techs,
}

pub struct SagaStep {
    pub age: Age,
    pub title: &'static str,
    pub desc: &'static str,
    pub goal: SagaGoal,
    pub amount: u32,
    pub prestige: u32,
}

const fn step(
    age: Age,
    title: &'static str,
    desc: &'static str,
    goal: SagaGoal,
    amount: u32,
    prestige: u32,
) -> SagaStep {
    SagaStep {
        age,
        title,
        desc,
        goal,
        amount,
        prestige,
    }
}

/// The saga of a realm, one chapter after another.
pub const SAGA: &[SagaStep] = &[
    step(
        Age::Hearth,
        "Smoke From the Chimneys",
        "Reach 20 citizens.",
        SagaGoal::People,
        20,
        5,
    ),
    step(
        Age::Hearth,
        "Something to Show Visitors",
        "Gather 40 culture. Shrines, monuments and the town hall make it.",
        SagaGoal::Culture,
        40,
        5,
    ),
    step(
        Age::Hearth,
        "Past the Last Fence",
        "Search three places in the wild.",
        SagaGoal::Sites,
        3,
        5,
    ),
    step(
        Age::Bronze,
        "A Proper Council",
        "Enter the Bronze Age.",
        SagaGoal::Reach(Age::Bronze),
        1,
        10,
    ),
    step(
        Age::Bronze,
        "Somebody to Blame",
        "Take a governor into your service.",
        SagaGoal::Governors,
        1,
        10,
    ),
    step(
        Age::Bronze,
        "The Hall Gets a Second Floor",
        "Raise a Timbered Hall.",
        SagaGoal::Hall(2),
        1,
        10,
    ),
    step(
        Age::Bronze,
        "Two Fires on the Horizon",
        "Rule two towns.",
        SagaGoal::Towns,
        2,
        10,
    ),
    step(
        Age::Bronze,
        "Known for Something",
        "Bring a town to rank 2 in its focus.",
        SagaGoal::Rank(2),
        1,
        10,
    ),
    step(
        Age::Iron,
        "Iron in the Blood",
        "Enter the Iron Age.",
        SagaGoal::Reach(Age::Iron),
        1,
        20,
    ),
    step(
        Age::Iron,
        "A Hundred Names in the Book",
        "Reach 100 citizens.",
        SagaGoal::People,
        100,
        20,
    ),
    step(
        Age::Iron,
        "The Road Pays for Itself",
        "Keep three trade routes running.",
        SagaGoal::Routes,
        3,
        20,
    ),
    step(
        Age::Iron,
        "Stone That Outlives Us",
        "Hold a wonder of the world.",
        SagaGoal::Wonders,
        1,
        30,
    ),
    step(
        Age::Crown,
        "Heavy Is the Head",
        "Enter the Age of Crowns.",
        SagaGoal::Reach(Age::Crown),
        1,
        30,
    ),
    step(
        Age::Crown,
        "Three Chairs at the Table",
        "Have three governors in office.",
        SagaGoal::Governors,
        3,
        30,
    ),
    step(
        Age::Crown,
        "Manor Folk",
        "Bring ten homes up to manors.",
        SagaGoal::Manors,
        10,
        30,
    ),
    step(
        Age::Crown,
        "The City on Every Map",
        "Reach 250 citizens.",
        SagaGoal::People,
        250,
        40,
    ),
    step(
        Age::Reason,
        "A Light in Every Window",
        "Enter the Age of Reason.",
        SagaGoal::Reach(Age::Reason),
        1,
        40,
    ),
    step(
        Age::Reason,
        "Banners in the Rafters",
        "Raise a Hall of Banners.",
        SagaGoal::Hall(4),
        1,
        40,
    ),
    step(
        Age::Reason,
        "Masters of the Craft",
        "Bring a town to rank 5 in its focus.",
        SagaGoal::Rank(5),
        1,
        50,
    ),
    step(
        Age::Reason,
        "The Last Page",
        "Discover every technology.",
        SagaGoal::Techs,
        Tech::COUNT as u32,
        60,
    ),
    step(
        Age::Reason,
        "Our Own Legend",
        "Gather 9,000 culture.",
        SagaGoal::Culture,
        9000,
        80,
    ),
];

/// Towns count towards the crown of towns from this rank in their [`Focus`] on.
pub const CROWN_RANK: u8 = 4;
const _: () = assert!(Focus::COUNT == 6 && SAGA.len() < 32);
