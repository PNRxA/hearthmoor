use hm_content::*;
use hm_words::mark;
use serde::{Deserialize, Serialize};

/// Sum of every realm-wide effect currently in force.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Mods {
    pub food: f32,
    pub gather: f32,
    pub industry: f32,
    pub gold: f32,
    pub knowledge: f32,
    pub culture: f32,
    pub happiness: f32,
    pub health: f32,
    pub growth: f32,
    pub house: f32,
    pub storage: f32,
    pub build: f32,
    pub attack: f32,
    pub hp: f32,
    pub speed: f32,
    pub train: f32,
    pub walls: f32,
    pub vision: f32,
    pub trade: f32,
    pub upkeep: f32,
    /// Everything produced by every workplace.
    pub output: f32,
    /// Readiness for floods, fires and the like.
    pub prepared: f32,
}

/// A summed percentage as a multiplier. Never lets penalties reach zero.
pub(crate) fn mult(v: f32) -> f32 {
    (1.0 + v).max(0.1)
}

impl Mods {
    pub fn add(&mut self, e: Effect) {
        use Effect::*;
        let (slot, v) = match e {
            FoodOutput(v) => (&mut self.food, v),
            GatherOutput(v) => (&mut self.gather, v),
            IndustryOutput(v) => (&mut self.industry, v),
            GoldIncome(v) => (&mut self.gold, v),
            Knowledge(v) => (&mut self.knowledge, v),
            Culture(v) => (&mut self.culture, v),
            Happiness(v) => (&mut self.happiness, v),
            Health(v) => (&mut self.health, v),
            PopGrowth(v) => (&mut self.growth, v),
            HouseCapacity(v) => (&mut self.house, v),
            Storage(v) => (&mut self.storage, v),
            BuildSpeed(v) => (&mut self.build, v),
            UnitAttack(v) => (&mut self.attack, v),
            UnitHp(v) => (&mut self.hp, v),
            UnitSpeed(v) => (&mut self.speed, v),
            TrainSpeed(v) => (&mut self.train, v),
            BuildingHp(v) => (&mut self.walls, v),
            Vision(v) => (&mut self.vision, v),
            TradeIncome(v) => (&mut self.trade, v),
            Upkeep(v) => (&mut self.upkeep, v),
            Prepared(v) => (&mut self.prepared, v),
        };
        *slot += v;
    }
    pub fn add_all(&mut self, es: &[Effect]) {
        for e in es {
            self.add(*e);
        }
    }
    /// The output multiplier for a workplace of this kind.
    pub fn output_for(&self, kind: BuildingKind) -> f32 {
        use BuildingKind::*;
        mult(self.output)
            * match kind {
                Farm | Pasture | Fishery | Forager | HuntingLodge => mult(self.food),
                LumberCamp | ForesterLodge | Quarry | ClayPit | Mine => mult(self.gather),
                k if k.def().category == BuildCategory::Industry => mult(self.industry),
                _ => 1.0,
            }
    }
}

/// What a finished wonder does for its owner, beyond the numbers in its table entry.
pub(crate) fn wonder_effects(kind: BuildingKind) -> &'static [Effect] {
    use Effect as E;
    match kind {
        BuildingKind::GreatLibrary => &[E::Knowledge(0.15)],
        BuildingKind::Colossus => &[E::GoldIncome(0.20)],
        BuildingKind::HangingGardens => &[E::FoodOutput(0.20), E::Happiness(6.0)],
        BuildingKind::GrandCathedral => &[E::Culture(0.50)],
        BuildingKind::WorldTree => &[E::Happiness(10.0), E::PopGrowth(0.25), E::Culture(0.25)],
        _ => &[],
    }
}

/// A passing state of the realm: festivals, sickness, the aftermath of a dilemma.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum TempKind {
    Festival,
    Generosity,
    ColdHearted,
    HarvestFeast,
    HarvestSupper,
    LongHours,
    Quarantine,
    Sickness,
    BucketChain,
    RoadClosed,
    MissedTree,
    Blessing,
    Tales,
    Pillaged,
    HallChild,
    CarefulCrank,
    Initials,
    OakWedding,
    Lanterns,
    MarketBear,
    BearMissed,
    ShutStalls,
    BadOmen,
    FairPay,
    ShortDays,
    Grumbling,
    IceFair,
    DeepWells,
    Rationing,
    Thirst,
    LookedAfter,
    Mourning,
    PoorCat,
    SlowMill,
    HonestScales,
    HeavyThumb,
    WellTolls,
    RoadFires,
    BarredDoors,
    FreePress,
    BurntPaper,
    SmallNose,
    SmallFeast,
    BlossomFair,
    MidsummerFires,
    HarvestHome,
    WinterLights,
    Rumours,
    LooseCogs,
    TwoPorches,
    Headache,
    Whispering,
    NothingToLose,
    Mud,
    SharedWall,
    ShortLadders,
    FenceWedding,
    NamedBench,
    DryWells,
    ColdHearths,
    WarmHearths,
    ThinCoats,
    FatGeese,
    WellPrepared,
    HelpCame,
    RiverMud,
    MudIndoors,
    /// From a mod or a scenario, by its number in the book.
    Told(u16),
}

impl TempKind {
    pub fn label(self) -> &'static str {
        match self {
            TempKind::Festival => mark!("Festival"),
            TempKind::Generosity => mark!("Bread for strangers"),
            TempKind::ColdHearted => mark!("Turned away the needy"),
            TempKind::HarvestFeast => mark!("Harvest feast"),
            TempKind::HarvestSupper => mark!("Harvest supper"),
            TempKind::LongHours => mark!("Long hours"),
            TempKind::Quarantine => mark!("Quarantine"),
            TempKind::Sickness => mark!("Creeping sickness"),
            TempKind::BucketChain => mark!("Bucket chain"),
            TempKind::RoadClosed => mark!("Trade road closed"),
            TempKind::MissedTree => mark!("The old tree is missed"),
            TempKind::Blessing => mark!("Shrine's blessing"),
            TempKind::Tales => mark!("Tales of the ancients"),
            TempKind::Pillaged => mark!("Pillaged"),
            TempKind::HallChild => mark!("The child at the hall"),
            TempKind::CarefulCrank => mark!("The careful crank"),
            TempKind::Initials => mark!("\"What initials?\""),
            TempKind::OakWedding => mark!("A wedding under the oak"),
            TempKind::Lanterns => mark!("Lanterns in the oak"),
            TempKind::MarketBear => mark!("The market bear"),
            TempKind::BearMissed => mark!("The bear is missed"),
            TempKind::ShutStalls => mark!("Market shut, bear within"),
            TempKind::BadOmen => mark!("A star with a tail"),
            TempKind::FairPay => mark!("Fair pay"),
            TempKind::ShortDays => mark!("Shorter days"),
            TempKind::Grumbling => mark!("Grumbling in the quarry"),
            TempKind::IceFair => mark!("The fair on the ice"),
            TempKind::DeepWells => mark!("Deeper wells"),
            TempKind::Rationing => mark!("Water rationing"),
            TempKind::Thirst => mark!("Low wells"),
            TempKind::LookedAfter => mark!("Families looked after"),
            TempKind::Mourning => mark!("The long list"),
            TempKind::PoorCat => mark!("Blamed the cat"),
            TempKind::SlowMill => mark!("A slow mill"),
            TempKind::HonestScales => mark!("Honest scales"),
            TempKind::HeavyThumb => mark!("The miller's thumb"),
            TempKind::WellTolls => mark!("A toll on a tune"),
            TempKind::RoadFires => mark!("Fires along the road"),
            TempKind::BarredDoors => mark!("Wolves at the treeline"),
            TempKind::FreePress => mark!("Pamphlets"),
            TempKind::BurntPaper => mark!("Burnt pamphlets"),
            TempKind::SmallNose => mark!("A flattering portrait"),
            TempKind::SmallFeast => mark!("A small festival"),
            TempKind::BlossomFair => mark!("The Blossom Fair"),
            TempKind::MidsummerFires => mark!("Midsummer Fires"),
            TempKind::HarvestHome => mark!("Harvest Home"),
            TempKind::WinterLights => mark!("Winter Lights"),
            TempKind::Rumours => mark!("A rumour about your hat"),
            TempKind::LooseCogs => mark!("Loose cogs"),
            TempKind::TwoPorches => mark!("Two porches, two choirs"),
            TempKind::Headache => mark!("Two hymns at once"),
            TempKind::Whispering => mark!("Whispering in the halls"),
            TempKind::NothingToLose => mark!("Nothing left to lose"),
            TempKind::Mud => mark!("Mud in everything"),
            TempKind::SharedWall => mark!("A wall built by two families"),
            TempKind::ShortLadders => mark!("The matter of the ladder"),
            TempKind::FenceWedding => mark!("A wedding across the fence"),
            TempKind::NamedBench => mark!("A bench with a name on it"),
            TempKind::DryWells => mark!("Wells run dry"),
            TempKind::ColdHearths => mark!("Cold hearths"),
            TempKind::WarmHearths => mark!("Warm hearths"),
            TempKind::ThinCoats => mark!("Thin coats"),
            TempKind::FatGeese => mark!("Very fat geese"),
            TempKind::WellPrepared => mark!("Ready for the worst"),
            TempKind::HelpCame => mark!("Help came"),
            TempKind::RiverMud => mark!("River mud on the fields"),
            TempKind::MudIndoors => mark!("Mud indoors"),
            TempKind::Told(m) => book::mood(m).name,
        }
    }
    pub fn effects(self) -> &'static [Effect] {
        use Effect as E;
        match self {
            TempKind::Festival => &[E::Happiness(12.0), E::Culture(0.20)],
            TempKind::Generosity => &[E::Happiness(3.0)],
            TempKind::ColdHearted => &[E::Happiness(-4.0)],
            TempKind::HarvestFeast => &[E::Happiness(10.0)],
            TempKind::HarvestSupper => &[E::Happiness(4.0)],
            TempKind::LongHours => &[E::Happiness(-5.0)],
            TempKind::Sickness => &[E::Health(-22.0)],
            TempKind::RoadClosed => &[E::TradeIncome(-0.25)],
            TempKind::MissedTree => &[E::Happiness(-3.0)],
            TempKind::Blessing => &[E::Happiness(6.0), E::PopGrowth(0.15)],
            TempKind::Tales => &[E::Culture(0.30)],
            TempKind::Pillaged => &[E::Happiness(-6.0)],
            TempKind::HallChild => &[E::Happiness(2.0)],
            TempKind::CarefulCrank => &[E::IndustryOutput(0.08)],
            TempKind::Initials => &[E::Happiness(-4.0)],
            TempKind::OakWedding => &[E::Happiness(8.0)],
            TempKind::Lanterns => &[E::Happiness(3.0)],
            TempKind::MarketBear => &[E::Happiness(6.0)],
            TempKind::BearMissed => &[E::Happiness(-3.0)],
            TempKind::ShutStalls => &[E::GoldIncome(-0.08)],
            TempKind::BadOmen => &[E::Happiness(-4.0)],
            TempKind::FairPay => &[E::Happiness(4.0)],
            TempKind::ShortDays => &[E::Happiness(6.0)],
            TempKind::Grumbling => &[E::Happiness(-7.0)],
            TempKind::IceFair => &[E::Happiness(8.0)],
            TempKind::DeepWells => &[E::Health(6.0)],
            TempKind::Rationing => &[E::FoodOutput(-0.10)],
            TempKind::Thirst => &[E::Health(-10.0)],
            TempKind::LookedAfter => &[E::Happiness(5.0)],
            TempKind::Mourning => &[E::Happiness(-3.0)],
            TempKind::PoorCat => &[E::Happiness(-2.0)],
            TempKind::SlowMill => &[E::FoodOutput(-0.05)],
            TempKind::HonestScales => &[E::Happiness(5.0)],
            TempKind::HeavyThumb => &[E::Happiness(-3.0)],
            TempKind::WellTolls => &[E::Happiness(-2.0)],
            TempKind::RoadFires => &[E::Happiness(3.0)],
            TempKind::BarredDoors => &[E::Happiness(-4.0)],
            TempKind::FreePress => &[E::Knowledge(0.12), E::Happiness(-3.0)],
            TempKind::BurntPaper => &[E::Happiness(-6.0)],
            TempKind::SmallNose => &[E::Happiness(2.0)],
            TempKind::SmallFeast => &[E::Happiness(4.0)],
            TempKind::BlossomFair => &[E::Happiness(8.0), E::PopGrowth(0.15)],
            TempKind::MidsummerFires => &[E::Happiness(8.0), E::Culture(0.10)],
            TempKind::HarvestHome => &[E::Happiness(8.0), E::Health(5.0)],
            TempKind::WinterLights => &[E::Happiness(8.0), E::Culture(0.10)],
            TempKind::Rumours => &[E::Happiness(-5.0)],
            TempKind::LooseCogs => &[E::IndustryOutput(-0.12)],
            TempKind::TwoPorches => &[E::Happiness(6.0)],
            TempKind::Headache | TempKind::Whispering => &[E::Happiness(-2.0)],
            TempKind::Quarantine | TempKind::BucketChain | TempKind::NothingToLose => &[],
            TempKind::Mud => &[E::Health(-10.0), E::PopGrowth(-0.35)],
            TempKind::SharedWall => &[E::Happiness(2.0)],
            TempKind::ShortLadders => &[E::Happiness(-2.0)],
            TempKind::FenceWedding => &[E::Happiness(5.0)],
            TempKind::NamedBench => &[E::Happiness(3.0)],
            TempKind::DryWells => &[E::Health(-6.0)],
            TempKind::ColdHearths => &[E::Happiness(-5.0), E::Health(-8.0)],
            TempKind::WarmHearths => &[E::Happiness(6.0)],
            TempKind::ThinCoats => &[E::Health(-6.0)],
            TempKind::FatGeese => &[E::FoodOutput(0.12)],
            TempKind::WellPrepared => &[E::Happiness(5.0)],
            TempKind::HelpCame => &[E::Happiness(4.0)],
            TempKind::RiverMud => &[E::FoodOutput(0.12)],
            TempKind::MudIndoors => &[E::Happiness(-3.0)],
            TempKind::Told(m) => book::mood(m).effects,
        }
    }
    /// Change to all production.
    pub fn output(self) -> f32 {
        match self {
            TempKind::LongHours => 0.10,
            TempKind::ShortDays => -0.08,
            TempKind::Quarantine => -0.15,
            TempKind::BucketChain => -1.0,
            TempKind::NothingToLose => 0.33,
            TempKind::Mud => -0.6,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_add_up() {
        let mut m = Mods::default();
        m.add_all(&[
            Effect::FoodOutput(0.1),
            Effect::FoodOutput(0.2),
            Effect::Happiness(-3.0),
        ]);
        assert!((m.output_for(BuildingKind::Farm) - 1.3).abs() < 1e-5);
        assert_eq!(m.output_for(BuildingKind::Mine), 1.0);
        assert_eq!(m.happiness, -3.0);
        assert!(mult(-5.0) > 0.0);
    }
}
