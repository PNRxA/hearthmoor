kinds! {
    /// Something a civilisation can stockpile.
    Resource in "goods" {
        Gold = "gold", "Gold";
        Food = "food", "Food";
        Wood = "wood", "Wood";
        Stone = "stone", "Stone";
        Clay = "clay", "Clay";
        Ore = "ore", "Ore";
        Fiber = "fiber", "Fiber";
        Planks = "planks", "Planks";
        Bricks = "bricks", "Bricks";
        Metal = "metal", "Metal";
        Tools = "tools", "Tools";
        Cloth = "cloth", "Cloth";
        Ale = "ale", "Ale";
        Weapons = "weapons", "Weapons";
    }
}

pub type Amount = (Resource, f32);
pub type Cost = &'static [Amount];

impl Resource {
    /// Base value of one unit in gold, before supply and demand move the market.
    pub const fn base_price(self) -> f32 {
        match self {
            Resource::Gold => 1.0,
            Resource::Food => 0.8,
            Resource::Wood | Resource::Clay => 1.0,
            Resource::Stone | Resource::Fiber => 1.2,
            Resource::Ore => 1.6,
            Resource::Planks => 2.4,
            Resource::Bricks => 2.8,
            Resource::Metal => 4.0,
            Resource::Cloth => 4.0,
            Resource::Ale => 3.2,
            Resource::Tools => 6.5,
            Resource::Weapons => 8.0,
        }
    }

    pub const fn desc(self) -> &'static str {
        match self {
            Resource::Gold => "Pays upkeep, trade and diplomacy. Raised by taxes and markets.",
            Resource::Food => "Every citizen eats. Run out and your people starve or leave.",
            Resource::Wood => "The first building material, felled from nearby woods.",
            Resource::Stone => "Cut from rocky outcrops for roads, walls and civic works.",
            Resource::Clay => "Dug from riverbanks and fired into bricks.",
            Resource::Ore => "Mined from veins in the hills and smelted into metal.",
            Resource::Fiber => "Wool and flax for the weavers.",
            Resource::Planks => "Sawn timber for better houses and workshops.",
            Resource::Bricks => "Fired clay for lasting buildings.",
            Resource::Metal => "Smelted ore for tools, weapons and machinery.",
            Resource::Tools => "Every workshop in the realm works faster with a stock of tools.",
            Resource::Cloth => "Townsfolk want good clothes before they move up in the world.",
            Resource::Ale => "Keeps the taverns full and the people merry.",
            Resource::Weapons => "Arms for professional soldiers.",
        }
    }
}
