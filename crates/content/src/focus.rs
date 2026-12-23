//! What a town makes of itself: a speciality, a finer hall, and works for the common good.

use crate::{Age, BuildCategory, BuildingKind, Cost, Effect, Effect as E, Resource::*};

kinds! {
    /// What a town is known for.
    Focus in "speciality of a town" {
        Farming = "farming", "Farming";
        Crafts = "crafts", "Crafts";
        Trade = "trade", "Trade";
        Learning = "learning", "Learning";
        Fortress = "fortress", "Fortress";
        Arts = "arts", "Arts";
    }
}

pub struct FocusDef {
    pub desc: &'static str,
    /// Which buildings make the name, in words.
    pub wants: &'static str,
    /// For each rank.
    pub effects: &'static [Effect],
    /// Whatever the rank, once there is one.
    pub price: Effect,
}

/// Ranks a town can rise to.
pub const FOCUS_RANKS: usize = 5;
/// Weight of fitting, working buildings a town needs to hold each rank.
pub const FOCUS_WEIGHT: [u32; FOCUS_RANKS] = [1, 3, 5, 8, 11];
/// Renown needed for each rank. A town gains its weight in fitting buildings every minute, up to `FOCUS_PACE`.
pub const FOCUS_RENOWN: [f32; FOCUS_RANKS] = [3.0, 16.0, 55.0, 140.0, 300.0];
pub const FOCUS_PACE: u32 = 8;
/// Changing a town's mind costs this much gold, times one more than its rank.
pub const FOCUS_CHANGE: f32 = 60.0;

impl Focus {
    pub const fn def(self) -> &'static FocusDef {
        const T: &[FocusDef; Focus::COUNT] = &[
            FocusDef {
                desc: "Fields to the horizon, and a scarecrow with a pension.",
                wants: "Farms, pastures, fisheries, foragers and windmills",
                effects: &[E::FoodOutput(0.06), E::PopGrowth(0.04)],
                price: E::IndustryOutput(-0.05),
            },
            FocusDef {
                desc: "Hammers by day, hammers by night, and a very deaf choir.",
                wants: "Workshops of every kind",
                effects: &[E::IndustryOutput(0.06), E::GatherOutput(0.03)],
                price: E::Health(-2.0),
            },
            FocusDef {
                desc: "Everything has a price, and here it is painted on.",
                wants: "Markets, docks, trading posts, mints and storehouses",
                effects: &[E::GoldIncome(0.05), E::TradeIncome(0.06)],
                price: E::Knowledge(-0.05),
            },
            FocusDef {
                desc: "A town where the fishwives quote sources.",
                wants: "Libraries, universities and healers",
                effects: &[E::Knowledge(0.07), E::Health(1.0)],
                price: E::FoodOutput(-0.05),
            },
            FocusDef {
                desc: "Thick walls, short tempers, excellent soup.",
                wants: "Barracks, ranges, stables, siege workshops, watchtowers and gatehouses",
                effects: &[E::BuildingHp(0.07), E::TrainSpeed(0.08), E::UnitAttack(0.02)],
                price: E::Culture(-0.05),
            },
            FocusDef {
                desc: "Every second house has a poet. The others have a lodger who sings.",
                wants: "Shrines, temples, theatres, gardens, monuments, taverns and bathhouses",
                effects: &[E::Culture(0.08), E::Happiness(1.0)],
                price: E::IndustryOutput(-0.05),
            },
        ];
        &T[self as usize]
    }

    /// How much a building of this kind adds to a town's name for this.
    pub fn weight(self, k: BuildingKind) -> u32 {
        use BuildingKind as B;
        match (self, k) {
            (Focus::Farming, B::Windmill) => 2,
            (Focus::Farming, B::Farm | B::Pasture | B::Fishery | B::Forager) => 1,
            (Focus::Trade, B::Market | B::Dock | B::TradingPost | B::Mint | B::Shipyard) => 2,
            (Focus::Trade, B::Storehouse) => 1,
            (Focus::Learning, B::University) => 4,
            (Focus::Learning, B::Library) => 3,
            (Focus::Learning, B::Healer) => 1,
            (Focus::Learning, B::GreatLibrary | B::SkyObservatory) => 5,
            (Focus::Fortress, B::Barracks | B::ArcheryRange | B::Stable | B::SiegeWorkshop) => 2,
            (Focus::Fortress, B::Watchtower | B::Gate) => 1,
            (Focus::Arts, B::Temple | B::Theatre) => 2,
            (Focus::Arts, B::Shrine | B::Garden | B::Monument | B::Tavern | B::Bathhouse) => 1,
            (Focus::Crafts, k) if matches!(k.def().category, BuildCategory::Industry) => 1,
            _ => 0,
        }
    }

    /// What a rank does, the price included.
    pub fn effects(self, rank: u8) -> impl Iterator<Item = Effect> {
        let d = self.def();
        let price = (rank > 0).then_some(d.price);
        (d.effects.iter()).map(move |e| e.scaled(f32::from(rank))).chain(price)
    }
}

/// A finer town hall. Index 0 is the plain one every town starts with.
pub struct HallDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub cost: Cost,
    pub secs: f32,
    pub age: Age,
}

pub const HALLS: &[HallDef] = &[
    HallDef {
        name: "Town Hall",
        desc: "Four walls, a hearth and a rota for the hearth.",
        cost: &[],
        secs: 0.0,
        age: Age::Hearth,
    },
    HallDef {
        name: "Timbered Hall",
        desc: "A second floor, so that the council can look down on people.",
        cost: &[(Wood, 180.0), (Gold, 90.0)],
        secs: 60.0,
        age: Age::Hearth,
    },
    HallDef {
        name: "Great Hall",
        desc: "Long enough that the far end of the table has its own weather.",
        cost: &[(Planks, 90.0), (Stone, 160.0), (Gold, 220.0)],
        secs: 110.0,
        age: Age::Iron,
    },
    HallDef {
        name: "Hall of Banners",
        desc: "People lower their voices at the door, and then complain about the draught.",
        cost: &[(Bricks, 220.0), (Metal, 80.0), (Gold, 600.0)],
        secs: 180.0,
        age: Age::Crown,
    },
];
/// Beds, storage and culture per minute gained with each better hall.
pub const HALL_BEDS: f32 = 5.0;
pub const HALL_STORAGE: f32 = 150.0;
pub const HALL_CULTURE: f32 = 1.5;

kinds! {
    /// Something a town does for itself, once.
    Project in "work of a town" {
        VillageGreen = "village_green", "Village Green";
        CommonOvens = "common_ovens", "Common Ovens";
        TimberYard = "timber_yard", "Timber Yard";
        NoticeBoard = "notice_board", "Notice Board";
        RootCellar = "root_cellar", "Root Cellar";
        Palisade = "palisade", "Wooden Palisade";
        PavedSquare = "paved_square", "Paved Square";
        Boardwalk = "boardwalk", "Boardwalk";
        NewBallad = "new_ballad", "New Ballad";
        CommonWoodpile = "common_woodpile", "Common Woodpile";
        PublicWorks = "public_works", "Public Works";
        GuestHouse = "guest_house", "Guest House";
        WeighHouse = "weigh_house", "Weigh House";
        WatchBell = "watch_bell", "Watch Bell";
        Bandstand = "bandstand", "Bandstand";
        Almshouse = "almshouse", "Almshouse";
        DrainedStreets = "drained_streets", "Drained Streets";
        Causeway = "causeway", "Causeway";
        CoveredArcade = "covered_arcade", "Covered Arcade";
        GuildRow = "guild_row", "Guild Row";
        MusterField = "muster_field", "Muster Field";
        GrandGames = "grand_games", "Grand Games";
        TownClock = "town_clock", "Town Clock";
        StreetLamps = "street_lamps", "Street Lamps";
        PrintingHouse = "printing_house", "Printing House";
        GrandFountain = "grand_fountain", "Grand Fountain";
    }
}

pub struct ProjectDef {
    pub desc: &'static str,
    /// The hall it takes to run it, 1 being the plain one.
    pub hall: u8,
    pub cost: Cost,
    pub secs: f32,
    pub effects: &'static [Effect],
    /// Culture and prestige for doing it. Those that have this may be done again and again.
    pub again: Option<(f32, u32)>,
}

impl Project {
    pub const fn def(self) -> &'static ProjectDef {
        const T: &[ProjectDef; Project::COUNT] = &[
            ProjectDef {
                desc: "Grass, a bench and somewhere to disagree outdoors.",
                hall: 1,
                cost: &[(Wood, 60.0), (Gold, 30.0)],
                secs: 35.0,
                effects: &[E::Happiness(2.0)],
                again: None,
            },
            ProjectDef {
                desc: "One fire for forty loaves, and forty opinions on whose is whose.",
                hall: 1,
                cost: &[(Wood, 80.0), (Gold, 25.0)],
                secs: 40.0,
                effects: &[E::FoodOutput(0.06)],
                again: None,
            },
            ProjectDef {
                desc: "Logs in rows, by size. Somebody finds this very soothing.",
                hall: 1,
                cost: &[(Wood, 110.0)],
                secs: 45.0,
                effects: &[E::GatherOutput(0.08)],
                again: None,
            },
            ProjectDef {
                desc: "Lost: one goat. Found: one goat. Wanted: calm.",
                hall: 1,
                cost: &[(Wood, 50.0), (Gold, 45.0)],
                secs: 35.0,
                effects: &[E::Knowledge(0.08)],
                again: None,
            },
            ProjectDef {
                desc: "Dark, cool and full of cabbages. Children dare each other.",
                hall: 1,
                cost: &[(Wood, 100.0), (Stone, 20.0)],
                secs: 45.0,
                effects: &[E::Storage(0.10)],
                again: None,
            },
            ProjectDef {
                desc: "Sharp at the top and full of knotholes, for conversation.",
                hall: 1,
                cost: &[(Wood, 130.0)],
                secs: 50.0,
                effects: &[E::BuildingHp(0.10)],
                again: None,
            },
            ProjectDef {
                desc: "Mud, but on the other side of some stones.",
                hall: 1,
                cost: &[(Stone, 80.0), (Gold, 40.0)],
                secs: 45.0,
                effects: &[E::GoldIncome(0.05)],
                again: None,
            },
            ProjectDef {
                desc: "Planks over the worst of it. The best of it is also quite bad.",
                hall: 1,
                cost: &[(Planks, 60.0)],
                secs: 45.0,
                effects: &[E::BuildSpeed(0.08)],
                again: None,
            },
            ProjectDef {
                desc: "Forty verses about you. The second half is mostly rhymes for your name.",
                hall: 1,
                cost: &[(Gold, 90.0)],
                secs: 60.0,
                effects: &[],
                again: Some((16.0, 1)),
            },
            ProjectDef {
                desc: "Take a log, leave a log. In practice, take a log.",
                hall: 1,
                cost: &[(Wood, 65.0)],
                secs: 45.0,
                effects: &[],
                again: Some((10.0, 1)),
            },
            ProjectDef {
                desc: "Steps, railings, a horse trough with a motto. There is always something.",
                hall: 1,
                cost: &[(Stone, 65.0), (Planks, 35.0)],
                secs: 75.0,
                effects: &[],
                again: Some((22.0, 1)),
            },
            ProjectDef {
                desc: "Clean sheets on most days. Some guests never leave.",
                hall: 2,
                cost: &[(Wood, 140.0), (Gold, 80.0)],
                secs: 55.0,
                effects: &[E::PopGrowth(0.10)],
                again: None,
            },
            ProjectDef {
                desc: "An honest pound, kept under glass where all can see it.",
                hall: 2,
                cost: &[(Wood, 80.0), (Gold, 140.0)],
                secs: 55.0,
                effects: &[E::GoldIncome(0.06)],
                again: None,
            },
            ProjectDef {
                desc: "One ring for fire, two for raiders, three for lunch.",
                hall: 2,
                cost: &[(Wood, 90.0), (Stone, 60.0), (Gold, 60.0)],
                secs: 50.0,
                effects: &[E::Vision(1.0), E::BuildingHp(0.05)],
                again: None,
            },
            ProjectDef {
                desc: "Three fiddles, a drum and a man with a triangle who waits.",
                hall: 2,
                cost: &[(Wood, 110.0), (Gold, 100.0)],
                secs: 50.0,
                effects: &[E::Culture(0.10)],
                again: None,
            },
            ProjectDef {
                desc: "Soup, a dry bed and no questions until the second bowl.",
                hall: 2,
                cost: &[(Wood, 120.0), (Gold, 120.0)],
                secs: 60.0,
                effects: &[E::Health(3.0), E::Happiness(1.0)],
                again: None,
            },
            ProjectDef {
                desc: "Nobody thanks you for a drain. Everybody would mention the lack of one.",
                hall: 2,
                cost: &[(Stone, 130.0), (Gold, 110.0)],
                secs: 60.0,
                effects: &[E::Health(5.0)],
                again: None,
            },
            ProjectDef {
                desc: "A dry road through a wet place, and a frog on every milestone.",
                hall: 2,
                cost: &[(Stone, 140.0), (Planks, 60.0)],
                secs: 60.0,
                effects: &[E::TradeIncome(0.08), E::UnitSpeed(0.03)],
                again: None,
            },
            ProjectDef {
                desc: "Shopping, but dry. Civilisation has peaked.",
                hall: 3,
                cost: &[(Planks, 60.0), (Stone, 120.0), (Gold, 200.0)],
                secs: 80.0,
                effects: &[E::TradeIncome(0.12)],
                again: None,
            },
            ProjectDef {
                desc: "Every trade in one street. The smell has its own address.",
                hall: 3,
                cost: &[(Bricks, 80.0), (Gold, 220.0)],
                secs: 80.0,
                effects: &[E::IndustryOutput(0.08)],
                again: None,
            },
            ProjectDef {
                desc: "Left, right, left, and mind the molehills.",
                hall: 3,
                cost: &[(Wood, 180.0), (Gold, 180.0)],
                secs: 70.0,
                effects: &[E::TrainSpeed(0.15), E::UnitHp(0.04)],
                again: None,
            },
            ProjectDef {
                desc: "Wrestling, poetry, and wrestling about poetry.",
                hall: 3,
                cost: &[(Gold, 450.0), (Food, 250.0)],
                secs: 140.0,
                effects: &[],
                again: Some((140.0, 9)),
            },
            ProjectDef {
                desc: "Now everybody knows exactly how late they are.",
                hall: 3,
                cost: &[(Bricks, 60.0), (Metal, 40.0), (Gold, 280.0)],
                secs: 90.0,
                effects: &[E::BuildSpeed(0.08), E::IndustryOutput(0.03)],
                again: None,
            },
            ProjectDef {
                desc: "The night has been postponed.",
                hall: 4,
                cost: &[(Metal, 70.0), (Gold, 400.0)],
                secs: 100.0,
                effects: &[E::Happiness(3.0)],
                again: None,
            },
            ProjectDef {
                desc: "Four hundred copies of the same mistake, by noon.",
                hall: 4,
                cost: &[(Planks, 100.0), (Metal, 60.0), (Gold, 500.0)],
                secs: 120.0,
                effects: &[E::Knowledge(0.10)],
                again: None,
            },
            ProjectDef {
                desc: "Six stone fish and a hero, all of them spitting.",
                hall: 4,
                cost: &[(Stone, 300.0), (Gold, 450.0)],
                secs: 120.0,
                effects: &[E::Culture(0.10), E::Health(3.0), E::Happiness(1.0)],
                again: None,
            },
        ];
        &T[self as usize]
    }
}
