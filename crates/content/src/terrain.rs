use crate::Resource;

kinds! {
    /// Ground type. Declaration order is also draw order: later terrain overlaps earlier.
    Terrain in "terrain" {
        DeepWater = "deep_water", "Deep Water";
        Water = "water", "Shallows";
        Sand = "sand", "Sand";
        Marsh = "marsh", "Marsh";
        Savanna = "savanna", "Dry Grassland";
        Grass = "grass", "Grassland";
        Meadow = "meadow", "Meadow";
        Tundra = "tundra", "Tundra";
        Snow = "snow", "Snowfield";
        Hills = "hills", "Hills";
        Mountain = "mountain", "Mountain";
    }
}

kinds! {
    /// Something growing on or sitting in a tile.
    Feature in "feature of the land" {
        None = "none", "Open Ground";
        Forest = "forest", "Woodland";
        Pine = "pine", "Pine Forest";
        Palm = "palm", "Palm Grove";
        Berries = "berries", "Berry Bushes";
        Reeds = "reeds", "Wild Flax";
        StoneDeposit = "stone_deposit", "Stone Outcrop";
        OreDeposit = "ore_deposit", "Ore Vein";
        ClayDeposit = "clay_deposit", "Clay Bank";
        GoldDeposit = "gold_deposit", "Gold Vein";
        Fish = "fish", "Fish Shoal";
        Stumps = "stumps", "Felled Woodland";
        Saplings = "saplings", "Young Trees";
        Charred = "charred", "Burnt Woodland";
        BeaverDam = "beaver_dam", "Beaver Dam";
    }
}

impl Terrain {
    pub const fn is_water(self) -> bool {
        matches!(self, Terrain::DeepWater | Terrain::Water)
    }
    /// Can anything other than a wall, road or watchtower be built here?
    pub const fn buildable(self) -> bool {
        !matches!(self, Terrain::DeepWater | Terrain::Water | Terrain::Mountain)
    }
    /// Movement cost multiplier for land units, or `None` if impassable.
    pub const fn move_cost(self) -> Option<f32> {
        match self {
            Terrain::DeepWater | Terrain::Water | Terrain::Mountain => None,
            Terrain::Marsh => Some(2.0),
            Terrain::Hills => Some(1.6),
            Terrain::Snow => Some(1.5),
            Terrain::Sand | Terrain::Tundra => Some(1.2),
            Terrain::Savanna | Terrain::Grass | Terrain::Meadow => Some(1.0),
        }
    }
    /// Yield multiplier for farms and pastures.
    pub const fn fertility(self) -> f32 {
        match self {
            Terrain::Meadow => 1.35,
            Terrain::Grass => 1.0,
            Terrain::Savanna => 0.75,
            Terrain::Marsh => 0.6,
            Terrain::Tundra | Terrain::Hills => 0.45,
            Terrain::Sand => 0.25,
            _ => 0.0,
        }
    }
}

impl Feature {
    /// Slows movement. `Fish` never blocks because it only occurs on water.
    pub const fn move_cost(self) -> f32 {
        match self {
            Feature::Forest | Feature::Pine => 1.5,
            _ => 1.0,
        }
    }
    pub const fn is_tree(self) -> bool {
        matches!(self, Feature::Forest | Feature::Pine | Feature::Palm)
    }
    /// What a gatherer working this feature brings home.
    pub const fn yields(self) -> Option<Resource> {
        match self {
            Feature::Forest | Feature::Pine | Feature::Palm => Some(Resource::Wood),
            Feature::Berries | Feature::Fish => Some(Resource::Food),
            Feature::Reeds => Some(Resource::Fiber),
            Feature::StoneDeposit => Some(Resource::Stone),
            Feature::OreDeposit => Some(Resource::Ore),
            Feature::ClayDeposit => Some(Resource::Clay),
            Feature::GoldDeposit => Some(Resource::Gold),
            Feature::None | Feature::Stumps | Feature::Saplings | Feature::Charred | Feature::BeaverDam => None,
        }
    }
    /// Clearing the tile for a building or a road is allowed (deposits stay put).
    pub const fn clearable(self) -> bool {
        matches!(
            self,
            Feature::None
                | Feature::Forest
                | Feature::Pine
                | Feature::Palm
                | Feature::Berries
                | Feature::Reeds
                | Feature::Stumps
                | Feature::Saplings
                | Feature::Charred
                | Feature::BeaverDam
        )
    }
    /// Woodland that will be woodland again if nobody builds on it.
    pub const fn is_regrowing(self) -> bool {
        matches!(self, Feature::Stumps | Feature::Saplings | Feature::Charred)
    }
}

kinds! {
    Season in "season" {
        Spring = "spring", "Spring";
        Summer = "summer", "Summer";
        Autumn = "autumn", "Autumn";
        Winter = "winter", "Winter";
    }
}

impl Season {
    pub const fn farm_mult(self) -> f32 {
        match self {
            Season::Spring => 1.0,
            Season::Summer => 1.25,
            Season::Autumn => 1.5,
            Season::Winter => 0.35,
        }
    }
}

kinds! {
    Weather in "weather" {
        Clear = "clear", "Clear Skies";
        Cloudy = "cloudy", "Overcast";
        Rain = "rain", "Rain";
        Storm = "storm", "Storm";
        Snow = "snowfall", "Snowfall";
        Fog = "fog", "Morning Mist";
    }
}

kinds! {
    /// Places worth sending a scout to.
    PoiKind in "place" {
        Ruins = "ruins", "Forgotten Ruins";
        RaiderCamp = "raider_camp", "Raider Camp";
        AncientShrine = "ancient_shrine", "Ancient Shrine";
        HermitHut = "hermit_hut", "Hermit's Hut";
        SunkenHoard = "sunken_hoard", "Buried Hoard";
        PirateCove = "pirate_cove", "Pirate Cove";
    }
}
