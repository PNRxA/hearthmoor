use hm_content::*;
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
                Farm | Pasture | Fishery | Forager => mult(self.food),
                LumberCamp | Quarry | ClayPit | Mine => mult(self.gather),
                k if k.def().category == BuildCategory::Industry => mult(self.industry),
                _ => 1.0,
            }
    }
}

/// What a finished wonder does for its owner, beyond the numbers in its table entry.
pub(crate) fn wonder_effects(kind: BuildingKind) -> &'static [Effect] {
    use Effect as E;
    match kind {
        BuildingKind::GreatLibrary => &[E::Knowledge(0.25)],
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
}

impl TempKind {
    pub fn label(self) -> &'static str {
        match self {
            TempKind::Festival => "Festival",
            TempKind::Generosity => "Bread for strangers",
            TempKind::ColdHearted => "Turned away the needy",
            TempKind::HarvestFeast => "Harvest feast",
            TempKind::HarvestSupper => "Harvest supper",
            TempKind::LongHours => "Long hours",
            TempKind::Quarantine => "Quarantine",
            TempKind::Sickness => "Creeping sickness",
            TempKind::BucketChain => "Bucket chain",
            TempKind::RoadClosed => "Trade road closed",
            TempKind::MissedTree => "The old tree is missed",
            TempKind::Blessing => "Shrine's blessing",
            TempKind::Tales => "Tales of the ancients",
            TempKind::Pillaged => "Pillaged",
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
            TempKind::Quarantine | TempKind::BucketChain => &[],
        }
    }
    /// Change to all production.
    pub fn output(self) -> f32 {
        match self {
            TempKind::LongHours => 0.10,
            TempKind::Quarantine => -0.15,
            TempKind::BucketChain => -1.0,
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
