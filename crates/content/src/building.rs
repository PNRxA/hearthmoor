use crate::{Amount, Cost, Feature, Resource::*, Tech, UnitKind, book};

kinds! {
    BuildCategory in "category of buildings" {
        Civic = "civic", "Civic";
        Gathering = "gathering", "Gathering";
        Industry = "industry", "Industry";
        Military = "military", "Military";
        Infrastructure = "infrastructure", "Roads & Trade";
        Wonder = "wonder", "Wonders";
    }
}

kinds_with_room! {
    BuildingKind in "building" {
        TownCenter = "town_center", "Town Hall";
        House = "house", "House";
        Storehouse = "storehouse", "Storehouse";
        Well = "well", "Well";
        Cistern = "cistern", "Cistern";
        FireWatch = "fire_watch", "Fire Watch";
        Market = "market", "Market Square";
        Shrine = "shrine", "Shrine";
        Temple = "temple", "Temple";
        Tavern = "tavern", "Tavern";
        Library = "library", "Library";
        University = "university", "University";
        Theatre = "theatre", "Theatre";
        Bathhouse = "bathhouse", "Bathhouse";
        Healer = "healer", "Healer's Lodge";
        Garden = "garden", "Garden";
        Monument = "monument", "Monument";
        Forager = "forager", "Forager's Hut";
        HuntingLodge = "hunting_lodge", "Hunting Lodge";
        Fishery = "fishery", "Fishery";
        Farm = "farm", "Farm";
        Pasture = "pasture", "Pasture";
        LumberCamp = "lumber_camp", "Lumber Camp";
        ForesterLodge = "forester_lodge", "Forester's Lodge";
        Quarry = "quarry", "Quarry";
        ClayPit = "clay_pit", "Clay Pit";
        Mine = "mine", "Mine";
        Windmill = "windmill", "Windmill";
        Sawmill = "sawmill", "Sawmill";
        Brickworks = "brickworks", "Brickworks";
        Smelter = "smelter", "Smelter";
        Toolsmith = "toolsmith", "Toolsmith";
        Weaver = "weaver", "Weaver's Workshop";
        Brewery = "brewery", "Brewery";
        Armory = "armory", "Armoury";
        Mint = "mint", "Mint";
        Barracks = "barracks", "Barracks";
        ArcheryRange = "archery_range", "Archery Range";
        Stable = "stable", "Stables";
        SiegeWorkshop = "siege_workshop", "Siege Workshop";
        Watchtower = "watchtower", "Watchtower";
        Wall = "wall", "Stone Wall";
        Gate = "gate", "Gatehouse";
        Levee = "levee", "Levee";
        Dock = "dock", "Trading Dock";
        TradingPost = "trading_post", "Trading Post";
        Shipyard = "shipyard", "Shipyard";
        GreatLibrary = "great_library", "The Great Archive";
        Colossus = "colossus", "The Bronze Colossus";
        HangingGardens = "hanging_gardens", "The Hanging Gardens";
        GrandCathedral = "grand_cathedral", "The Grand Cathedral";
        SkyObservatory = "sky_observatory", "The Sky Observatory";
        WorldTree = "world_tree", "The Hearth Tree";
    }
    + spare {
        Added1 = "added_building_1";
        Added2 = "added_building_2";
        Added3 = "added_building_3";
        Added4 = "added_building_4";
        Added5 = "added_building_5";
        Added6 = "added_building_6";
        Added7 = "added_building_7";
        Added8 = "added_building_8";
    }
}

kinds! {
    /// Something a building offers to houses within its radius.
    Service in "service" {
        Water = "water", "Clean Water";
        Trade = "trade", "Market Access";
        Faith = "faith", "Faith";
        Leisure = "leisure", "Entertainment";
        Learning = "learning", "Schooling";
        Health = "health", "Healthcare";
        Beauty = "beauty", "Beauty";
    }
}

/// Repeating production. Inputs are consumed when a cycle starts.
#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub inputs: Cost,
    pub outputs: Cost,
    /// Cycle length at full staffing, before bonuses.
    pub secs: f32,
}

/// How surroundings affect a gatherer.
#[derive(Clone, Copy, Debug)]
pub enum Site {
    /// Works anywhere.
    Any,
    /// Efficiency is (matching tiles within `radius`) / `ideal`, capped at 1. At least one is needed to build.
    Near {
        features: &'static [Feature],
        radius: u32,
        ideal: u32,
    },
    /// Efficiency is the average fertility under the footprint, times the season.
    Fertile,
    /// At least one footprint edge must touch water.
    Shore,
}

#[derive(Clone, Copy, Debug)]
pub struct BuildingDef {
    pub category: BuildCategory,
    pub desc: &'static str,
    /// Side of the square footprint, in tiles.
    pub size: u32,
    pub cost: Cost,
    /// With one builder. More builders help with diminishing returns.
    pub build_secs: f32,
    pub hp: f32,
    pub workers: u32,
    pub recipe: Option<Recipe>,
    pub site: Site,
    pub services: &'static [Service],
    /// Service, territory or attack radius in tiles, depending on the building.
    pub radius: f32,
    /// Gold per minute.
    pub upkeep: f32,
    /// Points per minute at full staffing.
    pub knowledge: f32,
    pub culture: f32,
    /// Added to the storage cap of every resource.
    pub storage: f32,
    pub trains: &'static [UnitKind],
    pub tech: Option<Tech>,
    /// At most this many per civilisation (0 = unlimited). Wonders are unique in the whole world.
    pub limit: u32,
}

/// What a house needs before it can grow, and what it gives. Index 0 is tier 1.
#[derive(Clone, Copy, Debug)]
pub struct HouseTier {
    pub name: &'static str,
    pub capacity: u32,
    /// Gold per citizen per minute at the normal tax rate.
    pub tax: f32,
    /// Services needed in range to reach (and keep) this tier.
    pub needs: &'static [Service],
    /// Goods used per citizen per minute, beyond food.
    pub consumes: &'static [Amount],
    pub upgrade_cost: Cost,
}

pub const HOUSE_TIERS: &[HouseTier] = &[
    HouseTier {
        name: "Hut",
        capacity: 5,
        tax: 0.4,
        needs: &[],
        consumes: &[],
        upgrade_cost: &[],
    },
    HouseTier {
        name: "Cottage",
        capacity: 9,
        tax: 0.5,
        needs: &[Service::Water, Service::Faith],
        consumes: &[],
        upgrade_cost: &[(Planks, 12.0)],
    },
    HouseTier {
        name: "Townhouse",
        capacity: 14,
        tax: 0.65,
        needs: &[Service::Water, Service::Faith, Service::Trade, Service::Leisure],
        consumes: &[(Cloth, 0.03)],
        upgrade_cost: &[(Planks, 20.0), (Bricks, 20.0)],
    },
    HouseTier {
        name: "Manor",
        capacity: 20,
        tax: 0.85,
        needs: &[
            Service::Water,
            Service::Faith,
            Service::Trade,
            Service::Leisure,
            Service::Learning,
            Service::Health,
        ],
        consumes: &[(Cloth, 0.05), (Ale, 0.05)],
        upgrade_cost: &[(Bricks, 60.0), (Cloth, 30.0), (Tools, 15.0)],
    },
];

/// Road cost per tile, and the movement speed multiplier on roads.
pub const ROAD_COST: Cost = &[(Stone, 1.0)];
/// Roads can cross shallow water as bridges.
pub const BRIDGE_COST: Cost = &[(Planks, 4.0), (Stone, 2.0)];
pub const ROAD_SPEED: f32 = 1.7;

/// Also what a mod starts from, and what stands in a spare place nobody uses.
pub const BASE: BuildingDef = BuildingDef {
    category: BuildCategory::Civic,
    desc: "",
    size: 2,
    cost: &[],
    build_secs: 20.0,
    hp: 200.0,
    workers: 0,
    recipe: None,
    site: Site::Any,
    services: &[],
    radius: 0.0,
    upkeep: 0.0,
    knowledge: 0.0,
    culture: 0.0,
    storage: 0.0,
    trains: &[],
    tech: None,
    limit: 0,
};

const fn recipe(inputs: Cost, outputs: Cost, secs: f32) -> Option<Recipe> {
    Some(Recipe { inputs, outputs, secs })
}
const fn near(features: &'static [Feature], radius: u32, ideal: u32) -> Site {
    Site::Near {
        features,
        radius,
        ideal,
    }
}

const GATHER: BuildingDef = BuildingDef {
    category: BuildCategory::Gathering,
    ..BASE
};
const INDUSTRY: BuildingDef = BuildingDef {
    category: BuildCategory::Industry,
    upkeep: 1.5,
    build_secs: 35.0,
    hp: 260.0,
    ..BASE
};
const MILITARY: BuildingDef = BuildingDef {
    category: BuildCategory::Military,
    size: 3,
    upkeep: 2.0,
    build_secs: 45.0,
    hp: 500.0,
    ..BASE
};
const WONDER: BuildingDef = BuildingDef {
    category: BuildCategory::Wonder,
    size: 4,
    upkeep: 0.0,
    build_secs: 4500.0,
    hp: 1500.0,
    limit: 1,
    ..BASE
};

impl BuildingKind {
    /// As this world has it: the open book first, and the table below if there is none.
    pub fn def(self) -> &'static BuildingDef {
        match book::open() {
            Some(b) => &b.buildings[self.index()].1,
            None => self.usual(),
        }
    }
    pub fn name(self) -> &'static str {
        match book::open() {
            Some(b) => b.buildings[self.index()].0,
            None => self.usual_name(),
        }
    }
    /// As it is in the game as it comes.
    pub const fn usual(self) -> &'static BuildingDef {
        // One entry per variant, in declaration order (checked by tests::defs_line_up).
        const T: &[BuildingDef; BuildingKind::ALL.len()] = &[
            BuildingDef {
                desc: "The heart of a town. Claims land, stores goods, shelters its first families and trains scouts and settlers.",
                size: 3,
                cost: &[(Wood, 200.0), (Stone, 80.0)],
                build_secs: 40.0,
                hp: 1200.0,
                radius: 11.0,
                storage: 400.0,
                culture: 2.0,
                knowledge: 5.0,
                trains: &[UnitKind::Scout, UnitKind::Militia, UnitKind::Settler, UnitKind::Caravan],
                ..BASE
            },
            BuildingDef {
                desc: "Homes for your citizens. Grows from hut to manor by itself as nearby services improve.",
                size: 2,
                cost: &[(Wood, 25.0)],
                build_secs: 12.0,
                hp: 120.0,
                ..BASE
            },
            BuildingDef {
                desc: "Raises how much of everything you can stockpile.",
                cost: &[(Wood, 60.0)],
                build_secs: 20.0,
                storage: 300.0,
                ..BASE
            },
            BuildingDef {
                desc: "Clean water for nearby houses. The first thing a hut needs to become a cottage.",
                size: 1,
                cost: &[(Stone, 20.0)],
                build_secs: 10.0,
                hp: 80.0,
                services: &[Service::Water],
                radius: 8.0,
                ..BASE
            },
            BuildingDef {
                desc: "Rain, saved for later. Gives clean water, and keeps every farm and pasture within twelve tiles green in a drought.",
                cost: &[(Stone, 70.0), (Wood, 20.0)],
                build_secs: 25.0,
                hp: 260.0,
                services: &[Service::Water],
                radius: 12.0,
                upkeep: 0.3,
                tech: Some(Tech::Masonry),
                ..BASE
            },
            BuildingDef {
                desc: "A bell, a ladder and forty buckets. Everything within twelve tiles is watched over: wildfires stall and roofs do not catch.",
                size: 1,
                cost: &[(Wood, 35.0), (Stone, 10.0)],
                build_secs: 15.0,
                hp: 160.0,
                radius: 12.0,
                upkeep: 0.4,
                ..BASE
            },
            BuildingDef {
                desc: "Stalls and barter. Lets you buy and sell on the world market and earns gold.",
                size: 3,
                cost: &[(Wood, 80.0), (Stone, 40.0)],
                build_secs: 35.0,
                workers: 3,
                recipe: recipe(&[], &[(Gold, 5.0)], 20.0),
                services: &[Service::Trade],
                radius: 12.0,
                trains: &[UnitKind::Caravan],
                tech: Some(Tech::Trade),
                ..BASE
            },
            BuildingDef {
                desc: "A quiet place to give thanks. Brings faith to nearby houses.",
                cost: &[(Wood, 30.0), (Stone, 20.0)],
                build_secs: 20.0,
                services: &[Service::Faith],
                radius: 9.0,
                culture: 1.0,
                upkeep: 0.5,
                ..BASE
            },
            BuildingDef {
                desc: "A grand house of worship with a far wider reach than a shrine. Sends out pilgrims.",
                size: 3,
                cost: &[(Stone, 120.0), (Planks, 60.0), (Gold, 60.0)],
                build_secs: 70.0,
                hp: 500.0,
                workers: 2,
                services: &[Service::Faith, Service::Beauty],
                radius: 16.0,
                culture: 4.0,
                upkeep: 3.0,
                trains: &[UnitKind::Pilgrim],
                tech: Some(Tech::Theology),
                ..BASE
            },
            BuildingDef {
                desc: "Ale, song and gossip. Entertains nearby houses and is merrier still with ale in stock.",
                cost: &[(Wood, 50.0), (Planks, 15.0)],
                build_secs: 30.0,
                workers: 2,
                services: &[Service::Leisure],
                radius: 10.0,
                culture: 0.5,
                upkeep: 1.0,
                tech: Some(Tech::Brewing),
                ..BASE
            },
            BuildingDef {
                desc: "Scribes and scrolls. Generates knowledge and schools nearby houses.",
                cost: &[(Planks, 40.0), (Stone, 30.0)],
                build_secs: 40.0,
                workers: 3,
                services: &[Service::Learning],
                radius: 11.0,
                knowledge: 6.0,
                upkeep: 2.0,
                tech: Some(Tech::Writing),
                ..BASE
            },
            BuildingDef {
                desc: "The finest minds of the realm under one roof. A great leap in knowledge.",
                size: 3,
                cost: &[(Bricks, 120.0), (Planks, 80.0), (Gold, 150.0)],
                build_secs: 90.0,
                hp: 500.0,
                workers: 6,
                services: &[Service::Learning],
                radius: 18.0,
                knowledge: 18.0,
                culture: 2.0,
                upkeep: 6.0,
                tech: Some(Tech::Education),
                ..BASE
            },
            BuildingDef {
                desc: "Tragedies, comedies and the occasional tomato. Entertainment and culture for a whole district.",
                size: 3,
                cost: &[(Bricks, 80.0), (Planks, 60.0), (Gold, 80.0)],
                build_secs: 70.0,
                workers: 3,
                services: &[Service::Leisure, Service::Beauty],
                radius: 15.0,
                culture: 7.0,
                upkeep: 4.0,
                tech: Some(Tech::Drama),
                ..BASE
            },
            BuildingDef {
                desc: "Hot water and good company. Improves health and spirits nearby.",
                cost: &[(Bricks, 50.0), (Stone, 40.0)],
                build_secs: 45.0,
                workers: 1,
                services: &[Service::Health, Service::Water],
                radius: 10.0,
                upkeep: 2.5,
                tech: Some(Tech::Aqueducts),
                ..BASE
            },
            BuildingDef {
                desc: "Herbs and poultices. Keeps nearby houses healthy and softens plague.",
                cost: &[(Wood, 40.0), (Stone, 20.0)],
                build_secs: 30.0,
                workers: 1,
                services: &[Service::Health],
                radius: 10.0,
                upkeep: 1.0,
                tech: Some(Tech::Herbalism),
                ..BASE
            },
            BuildingDef {
                desc: "Flowers, hedges and a bench in the shade.",
                size: 1,
                cost: &[(Wood, 10.0), (Gold, 10.0)],
                build_secs: 8.0,
                hp: 40.0,
                services: &[Service::Beauty],
                radius: 6.0,
                culture: 0.3,
                upkeep: 0.2,
                ..BASE
            },
            BuildingDef {
                desc: "Remember where you came from. A steady source of culture, which pushes out your borders.",
                size: 1,
                cost: &[(Stone, 60.0), (Gold, 20.0)],
                build_secs: 30.0,
                services: &[Service::Beauty],
                radius: 9.0,
                culture: 2.5,
                upkeep: 0.5,
                tech: Some(Tech::Masonry),
                ..BASE
            },
            // Gathering
            BuildingDef {
                desc: "Gathers berries, mushrooms and game from nearby woods and bushes. Works in every season.",
                cost: &[(Wood, 25.0)],
                build_secs: 12.0,
                workers: 2,
                recipe: recipe(&[], &[(Food, 5.0)], 12.0),
                site: near(
                    &[Feature::Berries, Feature::Forest, Feature::Pine, Feature::Palm],
                    5,
                    14,
                ),
                ..GATHER
            },
            BuildingDef {
                desc: "Lives off deer and boar in nearby woods, and brings home hides as well. Follow the herds. Keeps wolves and bears at a distance.",
                cost: &[(Wood, 45.0)],
                build_secs: 16.0,
                workers: 2,
                recipe: recipe(&[], &[(Food, 9.0), (Fiber, 1.0)], 14.0),
                site: near(&[Feature::Forest, Feature::Pine, Feature::Palm], 8, 24),
                radius: 16.0,
                tech: Some(Tech::Archery),
                ..GATHER
            },
            BuildingDef {
                desc: "Hauls in fish. Best placed beside a shoal.",
                cost: &[(Wood, 40.0)],
                build_secs: 18.0,
                workers: 3,
                recipe: recipe(&[], &[(Food, 10.0)], 14.0),
                site: Site::Shore,
                radius: 6.0,
                ..GATHER
            },
            BuildingDef {
                desc: "Feeds a town. Loves meadows and autumn, sleeps through winter.",
                size: 3,
                cost: &[(Wood, 45.0)],
                build_secs: 22.0,
                workers: 4,
                recipe: recipe(&[], &[(Food, 17.0)], 15.0),
                site: Site::Fertile,
                tech: Some(Tech::Agriculture),
                ..GATHER
            },
            BuildingDef {
                desc: "Sheep for wool and a little meat.",
                size: 3,
                cost: &[(Wood, 50.0)],
                build_secs: 22.0,
                workers: 2,
                recipe: recipe(&[], &[(Fiber, 5.0), (Food, 4.0)], 18.0),
                site: Site::Fertile,
                tech: Some(Tech::AnimalHusbandry),
                ..GATHER
            },
            BuildingDef {
                desc: "Fells trees within reach. The denser the woods, the better. They grow back, in their own time.",
                cost: &[(Wood, 20.0)],
                build_secs: 12.0,
                workers: 3,
                recipe: recipe(&[], &[(Wood, 8.0)], 12.0),
                site: near(&[Feature::Forest, Feature::Pine, Feature::Palm], 5, 14),
                ..GATHER
            },
            BuildingDef {
                desc: "Plants two trees for each one felled. Woods within eight tiles grow back three times as fast, and new ones take root.",
                cost: &[(Wood, 40.0), (Stone, 10.0)],
                build_secs: 16.0,
                workers: 1,
                recipe: recipe(&[], &[(Wood, 3.0)], 18.0),
                radius: 8.0,
                tech: Some(Tech::Carpentry),
                ..GATHER
            },
            BuildingDef {
                desc: "Cuts stone from a nearby outcrop.",
                cost: &[(Wood, 45.0)],
                build_secs: 20.0,
                workers: 3,
                recipe: recipe(&[], &[(Stone, 6.0)], 13.0),
                site: near(&[Feature::StoneDeposit], 3, 3),
                ..GATHER
            },
            BuildingDef {
                desc: "Digs clay from a nearby bank.",
                cost: &[(Wood, 40.0)],
                build_secs: 18.0,
                workers: 2,
                recipe: recipe(&[], &[(Clay, 6.0)], 13.0),
                site: near(&[Feature::ClayDeposit], 3, 3),
                tech: Some(Tech::Pottery),
                ..GATHER
            },
            BuildingDef {
                desc: "Follows veins of ore, or gold, deep into the hills.",
                cost: &[(Wood, 70.0), (Stone, 20.0)],
                build_secs: 30.0,
                workers: 4,
                recipe: recipe(&[], &[(Ore, 6.0)], 15.0),
                site: near(&[Feature::OreDeposit, Feature::GoldDeposit], 3, 3),
                upkeep: 1.0,
                tech: Some(Tech::Mining),
                ..GATHER
            },
            BuildingDef {
                desc: "Grinds grain. Every farm in range yields a third more.",
                cost: &[(Planks, 40.0), (Stone, 30.0)],
                build_secs: 35.0,
                workers: 1,
                radius: 9.0,
                upkeep: 1.0,
                tech: Some(Tech::Milling),
                ..GATHER
            },
            // Industry
            BuildingDef {
                desc: "Saws wood into planks.",
                cost: &[(Wood, 60.0), (Stone, 15.0)],
                workers: 2,
                recipe: recipe(&[(Wood, 8.0)], &[(Planks, 5.0)], 14.0),
                tech: Some(Tech::Carpentry),
                ..INDUSTRY
            },
            BuildingDef {
                desc: "Fires clay into bricks.",
                cost: &[(Wood, 50.0), (Stone, 40.0)],
                workers: 3,
                recipe: recipe(&[(Clay, 6.0), (Wood, 2.0)], &[(Bricks, 5.0)], 16.0),
                tech: Some(Tech::Kilns),
                ..INDUSTRY
            },
            BuildingDef {
                desc: "Smelts ore into metal.",
                cost: &[(Stone, 70.0), (Planks, 30.0)],
                workers: 3,
                recipe: recipe(&[(Ore, 6.0), (Wood, 3.0)], &[(Metal, 4.0)], 18.0),
                upkeep: 2.0,
                tech: Some(Tech::BronzeWorking),
                ..INDUSTRY
            },
            BuildingDef {
                desc: "Forges tools. While you have tools, every workplace is faster.",
                cost: &[(Planks, 50.0), (Stone, 40.0)],
                workers: 2,
                recipe: recipe(&[(Metal, 3.0), (Planks, 1.0)], &[(Tools, 2.0)], 20.0),
                tech: Some(Tech::BronzeWorking),
                ..INDUSTRY
            },
            BuildingDef {
                desc: "Spins and weaves fiber into cloth.",
                cost: &[(Planks, 40.0)],
                workers: 2,
                recipe: recipe(&[(Fiber, 5.0)], &[(Cloth, 3.0)], 18.0),
                tech: Some(Tech::Weaving),
                ..INDUSTRY
            },
            BuildingDef {
                desc: "Turns food into ale. Nobody complains.",
                cost: &[(Wood, 50.0), (Stone, 20.0)],
                workers: 2,
                recipe: recipe(&[(Food, 8.0)], &[(Ale, 4.0)], 18.0),
                tech: Some(Tech::Brewing),
                ..INDUSTRY
            },
            BuildingDef {
                desc: "Beats metal into swords, bolts and barding.",
                cost: &[(Bricks, 50.0), (Planks, 40.0)],
                workers: 3,
                recipe: recipe(&[(Metal, 4.0), (Wood, 2.0)], &[(Weapons, 3.0)], 20.0),
                upkeep: 2.0,
                tech: Some(Tech::IronWorking),
                ..INDUSTRY
            },
            BuildingDef {
                desc: "Strikes coin from metal. A powerful, thirsty source of gold.",
                cost: &[(Bricks, 80.0), (Metal, 30.0)],
                workers: 3,
                recipe: recipe(&[(Metal, 3.0)], &[(Gold, 22.0)], 18.0),
                upkeep: 0.0,
                tech: Some(Tech::Coinage),
                limit: 3,
                ..INDUSTRY
            },
            // Military
            BuildingDef {
                desc: "Drills infantry.",
                cost: &[(Wood, 100.0), (Stone, 50.0)],
                trains: &[UnitKind::Militia, UnitKind::Spearman, UnitKind::Swordsman],
                tech: Some(Tech::BronzeWorking),
                ..MILITARY
            },
            BuildingDef {
                desc: "Trains archers and crossbowmen.",
                cost: &[(Wood, 120.0), (Stone, 20.0)],
                trains: &[UnitKind::Archer, UnitKind::Crossbowman],
                tech: Some(Tech::Archery),
                ..MILITARY
            },
            BuildingDef {
                desc: "Breeds and trains warhorses.",
                cost: &[(Planks, 80.0), (Food, 60.0)],
                trains: &[UnitKind::Horseman, UnitKind::Knight],
                tech: Some(Tech::HorsebackRiding),
                ..MILITARY
            },
            BuildingDef {
                desc: "Engineers with grand and terrible ideas.",
                cost: &[(Planks, 100.0), (Metal, 40.0)],
                trains: &[UnitKind::Catapult, UnitKind::Cannon],
                tech: Some(Tech::Engineering),
                ..MILITARY
            },
            BuildingDef {
                desc: "Sees far and shoots at enemies.",
                size: 1,
                cost: &[(Wood, 30.0), (Stone, 40.0)],
                build_secs: 25.0,
                hp: 400.0,
                radius: 7.0,
                upkeep: 1.0,
                ..MILITARY
            },
            BuildingDef {
                desc: "Keeps the outside outside.",
                size: 1,
                cost: &[(Stone, 8.0)],
                build_secs: 6.0,
                hp: 600.0,
                upkeep: 0.0,
                tech: Some(Tech::Masonry),
                ..MILITARY
            },
            BuildingDef {
                desc: "Opens for you and your allies. Closed to everyone else.",
                size: 1,
                cost: &[(Stone, 20.0), (Planks, 10.0)],
                build_secs: 12.0,
                hp: 500.0,
                upkeep: 0.0,
                tech: Some(Tech::Masonry),
                ..MILITARY
            },
            // Infrastructure
            BuildingDef {
                category: BuildCategory::Infrastructure,
                desc: "Packed earth and stubbornness. Keeps a flood off everything within four tiles. A few along the bank do the job.",
                size: 1,
                cost: &[(Wood, 10.0), (Stone, 12.0)],
                build_secs: 10.0,
                hp: 300.0,
                radius: 4.0,
                ..BASE
            },
            BuildingDef {
                category: BuildCategory::Infrastructure,
                desc: "Ships from over the horizon. Steady gold, better market prices, and a berth for your own trade ships.",
                size: 3,
                cost: &[(Planks, 80.0), (Stone, 40.0)],
                build_secs: 45.0,
                hp: 300.0,
                workers: 4,
                recipe: recipe(&[], &[(Gold, 14.0)], 24.0),
                site: Site::Shore,
                upkeep: 1.0,
                tech: Some(Tech::Sailing),
                limit: 4,
                ..BASE
            },
            BuildingDef {
                category: BuildCategory::Infrastructure,
                desc: "A waystation for caravans. Every trade route ending here earns a quarter more.",
                cost: &[(Wood, 60.0), (Gold, 30.0)],
                build_secs: 25.0,
                workers: 1,
                trains: &[UnitKind::Caravan],
                tech: Some(Tech::Trade),
                ..BASE
            },
            BuildingDef {
                category: BuildCategory::Infrastructure,
                desc: "Launches and mends ships. Needs a shore on the open sea.",
                size: 3,
                cost: &[(Wood, 120.0), (Planks, 60.0), (Stone, 40.0)],
                build_secs: 45.0,
                hp: 350.0,
                site: Site::Shore,
                upkeep: 1.0,
                trains: &[
                    UnitKind::FishingBoat,
                    UnitKind::TransportCog,
                    UnitKind::TradeShip,
                    UnitKind::Galley,
                    UnitKind::Frigate,
                ],
                tech: Some(Tech::Sailing),
                limit: 4,
                ..BASE
            },
            // Wonders
            BuildingDef {
                desc: "Every book ever copied. All knowledge gained is increased by 15%.",
                cost: &[(Planks, 2350.0), (Stone, 2350.0), (Gold, 3250.0)],
                knowledge: 10.0,
                culture: 8.0,
                tech: Some(Tech::Philosophy),
                ..WONDER
            },
            BuildingDef {
                desc: "It watches the horizon. All gold income is increased by 20%.",
                cost: &[(Metal, 2100.0), (Stone, 2350.0), (Gold, 3250.0)],
                culture: 10.0,
                tech: Some(Tech::Currency),
                ..WONDER
            },
            BuildingDef {
                desc: "A mountain of flowers. Food output +20% and every citizen is happier.",
                cost: &[(Bricks, 2350.0), (Planks, 1850.0), (Food, 2950.0)],
                culture: 12.0,
                services: &[Service::Beauty],
                radius: 25.0,
                tech: Some(Tech::Aqueducts),
                ..WONDER
            },
            BuildingDef {
                desc: "Generations to build. Brings faith to the whole realm and +50% culture.",
                cost: &[(Bricks, 2650.0), (Stone, 2650.0), (Gold, 4750.0)],
                culture: 20.0,
                services: &[Service::Faith],
                radius: 999.0,
                tech: Some(Tech::Architecture),
                ..WONDER
            },
            BuildingDef {
                desc: "Maps the heavens and the realm below. Reveals the whole map.",
                cost: &[(Bricks, 2200.0), (Metal, 1750.0), (Gold, 6350.0)],
                knowledge: 24.0,
                culture: 10.0,
                tech: Some(Tech::Astronomy),
                ..WONDER
            },
            BuildingDef {
                desc: "The oldest dream of the first settlers, grown at last. Completing it wins the age for its people.",
                cost: &[
                    (Bricks, 3600.0),
                    (Planks, 3600.0),
                    (Metal, 2200.0),
                    (Cloth, 1400.0),
                    (Gold, 11900.0),
                ],
                build_secs: 7000.0,
                culture: 50.0,
                services: &[Service::Beauty, Service::Faith, Service::Health],
                radius: 40.0,
                tech: Some(Tech::Enlightenment),
                ..WONDER
            },
        ];
        if self.is_spare() {
            return &BASE;
        }
        &T[self as usize]
    }
    /// Only of use in worlds with a will of their own, and only offered there.
    pub const fn is_wild(self) -> bool {
        matches!(
            self,
            BuildingKind::Cistern
                | BuildingKind::FireWatch
                | BuildingKind::HuntingLodge
                | BuildingKind::ForesterLodge
                | BuildingKind::Levee
        )
    }
    /// "granary", but "the Great Archive".
    pub fn within_text(self) -> String {
        if self.is_wonder() {
            crate::texts::title_inside(self.name())
        } else {
            self.name().to_lowercase()
        }
    }
    /// Its name within a sentence, for players to read. Unlike [`Self::inside`], this knows about wonders.
    pub fn mentioned(self) -> String {
        hm_words::known_in(Self::CONTEXT_INSIDE, &self.within_text(), &[])
    }
    pub const fn is_wonder(self) -> bool {
        matches!(self.usual().category, BuildCategory::Wonder)
    }
}
