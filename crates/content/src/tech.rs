use hm_words::{say, signed};

kinds! {
    Age in "age" {
        Hearth = "hearth", "Hearth Age";
        Bronze = "bronze", "Bronze Age";
        Iron = "iron", "Iron Age";
        Crown = "crown", "Age of Crowns";
        Reason = "reason", "Age of Reason";
    }
}

impl Age {
    /// Techs that must be known (from any age) before this age begins.
    pub const fn techs_needed(self) -> u32 {
        match self {
            Age::Hearth => 0,
            Age::Bronze => 5,
            Age::Iron => 13,
            Age::Crown => 22,
            Age::Reason => 33,
        }
    }
}

kinds! {
    TechBranch in "branch of knowledge" {
        Growth = "growth", "Growth";
        Industry = "industry", "Industry";
        Society = "society", "Society";
        Warfare = "warfare", "Warfare";
    }
}

kinds! {
    Tech in "technology" {
        // Hearth
        Agriculture = "agriculture", "Agriculture";
        AnimalHusbandry = "animal_husbandry", "Animal Husbandry";
        Carpentry = "carpentry", "Carpentry";
        Pottery = "pottery", "Pottery";
        Mining = "mining", "Mining";
        Wayfinding = "wayfinding", "Wayfinding";
        Archery = "archery", "Archery";
        Storytelling = "storytelling", "Storytelling";
        // Bronze
        Masonry = "masonry", "Masonry";
        BronzeWorking = "bronze_working", "Bronze Working";
        Kilns = "kilns", "Kilns";
        Writing = "writing", "Writing";
        Trade = "trade", "Trade";
        Weaving = "weaving", "Weaving";
        Brewing = "brewing", "Brewing";
        Herbalism = "herbalism", "Herbalism";
        HorsebackRiding = "horseback_riding", "Horseback Riding";
        // Iron
        IronWorking = "iron_working", "Iron Working";
        Milling = "milling", "Milling";
        Currency = "currency", "Currency";
        Sailing = "sailing", "Sailing";
        Philosophy = "philosophy", "Philosophy";
        Theology = "theology", "Theology";
        Aqueducts = "aqueducts", "Aqueducts";
        Engineering = "engineering", "Engineering";
        CropRotation = "crop_rotation", "Crop Rotation";
        Shipbuilding = "shipbuilding", "Shipbuilding";
        // Crown
        Drama = "drama", "Drama";
        Education = "education", "Education";
        Machinery = "machinery", "Machinery";
        Chivalry = "chivalry", "Chivalry";
        Coinage = "coinage", "Coinage";
        Guilds = "guilds", "Guilds";
        Architecture = "architecture", "Architecture";
        Fortification = "fortification", "Fortification";
        Navigation = "navigation", "Navigation";
        // Reason
        Banking = "banking", "Banking";
        Gunpowder = "gunpowder", "Gunpowder";
        Astronomy = "astronomy", "Astronomy";
        Medicine = "medicine", "Medicine";
        Mechanisation = "mechanisation", "Mechanisation";
        Enlightenment = "enlightenment", "Enlightenment";
    }
}

/// Realm-wide modifiers. Values add up, then apply as `1 + total`, unless noted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    /// Food from farms, pastures, fisheries and foragers.
    FoodOutput(f32),
    /// Lumber camps, quarries, clay pits, mines.
    GatherOutput(f32),
    /// Every building in the Industry category.
    IndustryOutput(f32),
    GoldIncome(f32),
    Knowledge(f32),
    Culture(f32),
    /// Flat happiness points (0-100 scale).
    Happiness(f32),
    /// Flat health points (0-100 scale).
    Health(f32),
    PopGrowth(f32),
    HouseCapacity(f32),
    Storage(f32),
    BuildSpeed(f32),
    UnitAttack(f32),
    UnitHp(f32),
    UnitSpeed(f32),
    TrainSpeed(f32),
    BuildingHp(f32),
    /// Flat extra tiles of unit and building vision.
    Vision(f32),
    TradeIncome(f32),
    Upkeep(f32),
    /// How little floods, fires and the like do. Never quite everything.
    Prepared(f32),
}

impl Effect {
    /// `+15% food output`, ready for a tooltip. A message, see `hm_words`.
    pub fn describe(self) -> String {
        use Effect::*;
        let pct = |v: f32| signed(v * 100.0, 0);
        match self {
            FoodOutput(v) => say!("{n}% food output", n = pct(v)),
            GatherOutput(v) => say!("{n}% wood, stone, clay and ore output", n = pct(v)),
            IndustryOutput(v) => say!("{n}% workshop output", n = pct(v)),
            GoldIncome(v) => say!("{n}% gold income", n = pct(v)),
            Knowledge(v) => say!("{n}% knowledge", n = pct(v)),
            Culture(v) => say!("{n}% culture", n = pct(v)),
            Happiness(v) => say!("{n} happiness", n = signed(v, 0)),
            Health(v) => say!("{n} health", n = signed(v, 0)),
            PopGrowth(v) => say!("{n}% population growth", n = pct(v)),
            HouseCapacity(v) => say!("{n}% house capacity", n = pct(v)),
            Storage(v) => say!("{n}% storage", n = pct(v)),
            BuildSpeed(v) => say!("{n}% construction speed", n = pct(v)),
            UnitAttack(v) => say!("{n}% unit attack", n = pct(v)),
            UnitHp(v) => say!("{n}% unit health", n = pct(v)),
            UnitSpeed(v) => say!("{n}% unit speed", n = pct(v)),
            TrainSpeed(v) => say!("{n}% training speed", n = pct(v)),
            BuildingHp(v) => say!("{n}% building strength", n = pct(v)),
            Vision(v) => say!("{n} vision", n = signed(v, 0)),
            TradeIncome(v) => say!("{n}% trade income", n = pct(v)),
            Upkeep(v) => say!("{n}% upkeep", n = pct(v)),
            Prepared(v) => say!("{n}% readiness for floods, fires and storms", n = pct(v)),
        }
    }

    fn map(self, f: impl Fn(f32) -> f32) -> Self {
        use Effect::*;
        match self {
            FoodOutput(v) => FoodOutput(f(v)),
            GatherOutput(v) => GatherOutput(f(v)),
            IndustryOutput(v) => IndustryOutput(f(v)),
            GoldIncome(v) => GoldIncome(f(v)),
            Knowledge(v) => Knowledge(f(v)),
            Culture(v) => Culture(f(v)),
            Happiness(v) => Happiness(f(v)),
            Health(v) => Health(f(v)),
            PopGrowth(v) => PopGrowth(f(v)),
            HouseCapacity(v) => HouseCapacity(f(v)),
            Storage(v) => Storage(f(v)),
            BuildSpeed(v) => BuildSpeed(f(v)),
            UnitAttack(v) => UnitAttack(f(v)),
            UnitHp(v) => UnitHp(f(v)),
            UnitSpeed(v) => UnitSpeed(f(v)),
            TrainSpeed(v) => TrainSpeed(f(v)),
            BuildingHp(v) => BuildingHp(f(v)),
            Vision(v) => Vision(f(v)),
            TradeIncome(v) => TradeIncome(f(v)),
            Upkeep(v) => Upkeep(f(v)),
            Prepared(v) => Prepared(f(v)),
        }
    }
    pub fn scaled(self, by: f32) -> Self {
        self.map(|v| v * by)
    }
    /// Whether anyone would want this.
    pub fn is_good(self) -> bool {
        match self {
            Effect::Upkeep(v) => v <= 0.0,
            // `map` visits the one value there is.
            e => e.map(|v| if v >= 0.0 { 1.0 } else { -1.0 }) == e.map(|_| 1.0),
        }
    }
    /// Whether it changes only what is made in one place. The rest is felt by people, wherever it comes from.
    pub fn is_local(self) -> bool {
        use Effect::*;
        matches!(
            self,
            FoodOutput(_) | GatherOutput(_) | IndustryOutput(_) | GoldIncome(_) | Knowledge(_) | Culture(_)
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TechDef {
    pub age: Age,
    pub branch: TechBranch,
    /// Knowledge points.
    pub cost: f32,
    pub requires: &'static [Tech],
    pub effects: &'static [Effect],
    pub desc: &'static str,
}

const fn t(
    age: Age,
    branch: TechBranch,
    cost: f32,
    requires: &'static [Tech],
    effects: &'static [Effect],
    desc: &'static str,
) -> TechDef {
    TechDef {
        age,
        branch,
        cost,
        requires,
        effects,
        desc,
    }
}

impl Tech {
    pub const fn def(self) -> &'static TechDef {
        use Age::*;
        use Effect as E;
        use TechBranch::*;
        const T: &[TechDef; Tech::COUNT] = &[
            t(
                Hearth,
                Growth,
                10.0,
                &[],
                &[],
                "Plant a seed, wait, and never wander again.",
            ),
            t(
                Hearth,
                Growth,
                18.0,
                &[Tech::Agriculture],
                &[E::FoodOutput(0.05)],
                "Sheep are easier to catch when they know your name.",
            ),
            t(
                Hearth,
                Industry,
                14.0,
                &[],
                &[E::BuildSpeed(0.10)],
                "Measure twice, cut once, blame the saw.",
            ),
            t(
                Hearth,
                Industry,
                16.0,
                &[],
                &[E::Storage(0.15)],
                "Jars, urns and the first shopping list.",
            ),
            t(
                Hearth,
                Industry,
                20.0,
                &[],
                &[E::GatherOutput(0.05)],
                "The good rocks are underneath the other rocks.",
            ),
            t(
                Hearth,
                Society,
                16.0,
                &[],
                &[E::Vision(1.0)],
                "Read the stars, trust the moss, found new towns.",
            ),
            t(Hearth, Warfare, 18.0, &[], &[], "Argue from a distance."),
            t(
                Hearth,
                Society,
                12.0,
                &[],
                &[E::Culture(0.15), E::Happiness(2.0)],
                "Every winter the bear in the tale gets bigger.",
            ),
            // Bronze
            t(
                Bronze,
                Industry,
                54.0,
                &[Tech::Mining],
                &[E::BuildingHp(0.15)],
                "Stone on stone on stone.",
            ),
            t(
                Bronze,
                Industry,
                59.0,
                &[Tech::Mining],
                &[],
                "Copper, tin and a very hot fire.",
            ),
            t(Bronze, Industry, 51.0, &[Tech::Pottery], &[], "Mud, but forever."),
            t(
                Bronze,
                Society,
                26.0,
                &[Tech::Storytelling, Tech::Pottery],
                &[E::Knowledge(0.10)],
                "Now the arguments can outlive the arguers.",
            ),
            t(
                Bronze,
                Society,
                49.0,
                &[Tech::Wayfinding, Tech::Pottery],
                &[],
                "Your surplus, their surplus, a handshake.",
            ),
            t(
                Bronze,
                Growth,
                49.0,
                &[Tech::AnimalHusbandry],
                &[E::Happiness(1.0)],
                "Warm and occasionally fashionable.",
            ),
            t(
                Bronze,
                Growth,
                44.0,
                &[Tech::Agriculture, Tech::Pottery],
                &[E::Happiness(2.0)],
                "An accident, enthusiastically repeated.",
            ),
            t(
                Bronze,
                Growth,
                51.0,
                &[Tech::Agriculture],
                &[E::Health(6.0)],
                "Chew this. Not that. Definitely not that.",
            ),
            t(
                Bronze,
                Warfare,
                59.0,
                &[Tech::AnimalHusbandry],
                &[],
                "Six legs are faster than two.",
            ),
            // Iron
            t(
                Iron,
                Warfare,
                350.0,
                &[Tech::BronzeWorking, Tech::Kilns],
                &[E::UnitAttack(0.05)],
                "Harder to make, harder to break.",
            ),
            t(
                Iron,
                Growth,
                310.0,
                &[Tech::Agriculture, Tech::Masonry],
                &[],
                "Let the wind do the work.",
            ),
            t(
                Iron,
                Society,
                320.0,
                &[Tech::Trade, Tech::BronzeWorking],
                &[E::GoldIncome(0.10)],
                "Everyone agrees this small disc is worth a goat.",
            ),
            t(
                Iron,
                Industry,
                310.0,
                &[Tech::Carpentry, Tech::Trade],
                &[E::TradeIncome(0.15)],
                "The far shore has a far shore of its own.",
            ),
            t(
                Iron,
                Society,
                360.0,
                &[Tech::Writing],
                &[E::Knowledge(0.10)],
                "But why?",
            ),
            t(
                Iron,
                Society,
                340.0,
                &[Tech::Writing, Tech::Masonry],
                &[E::Happiness(2.0)],
                "Big questions deserve big ceilings.",
            ),
            t(
                Iron,
                Growth,
                350.0,
                &[Tech::Masonry, Tech::Kilns],
                &[E::Health(8.0), E::PopGrowth(0.10)],
                "Water, politely asked to walk uphill.",
            ),
            t(
                Iron,
                Industry,
                380.0,
                &[Tech::Masonry, Tech::Carpentry],
                &[E::BuildSpeed(0.15)],
                "Give me a lever and somewhere to stand.",
            ),
            t(
                Iron,
                Growth,
                320.0,
                &[Tech::Herbalism, Tech::AnimalHusbandry],
                &[E::FoodOutput(0.15)],
                "Fields need holidays too.",
            ),
            t(
                Iron,
                Warfare,
                330.0,
                &[Tech::Sailing],
                &[],
                "First the ribs, then the planks, then the arguing about the name.",
            ),
            // Crown
            t(
                Crown,
                Society,
                2350.0,
                &[Tech::Philosophy, Tech::Brewing],
                &[E::Culture(0.15)],
                "The mask slips, and the crowd goes silent.",
            ),
            t(
                Crown,
                Society,
                1950.0,
                &[Tech::Philosophy, Tech::Theology],
                &[E::Knowledge(0.15)],
                "Rows of desks, rows of futures.",
            ),
            t(
                Crown,
                Industry,
                3740.0,
                &[Tech::Engineering, Tech::Milling],
                &[E::IndustryOutput(0.10)],
                "Cogs upon cogs upon cogs.",
            ),
            t(
                Crown,
                Warfare,
                3820.0,
                &[Tech::IronWorking, Tech::HorsebackRiding],
                &[E::UnitHp(0.10)],
                "Steel, oaths and very expensive horses.",
            ),
            t(
                Crown,
                Industry,
                3650.0,
                &[Tech::Currency, Tech::IronWorking],
                &[E::GoldIncome(0.10)],
                "The ruler's face in every pocket.",
            ),
            t(
                Crown,
                Industry,
                3740.0,
                &[Tech::Currency, Tech::Weaving],
                &[E::IndustryOutput(0.15)],
                "Seven years of sweeping, then the secrets.",
            ),
            t(
                Crown,
                Growth,
                3980.0,
                &[Tech::Engineering, Tech::Aqueducts],
                &[E::HouseCapacity(0.15), E::BuildSpeed(0.10)],
                "Arches holding up the sky.",
            ),
            t(
                Crown,
                Warfare,
                3490.0,
                &[Tech::Engineering, Tech::Archery],
                &[E::BuildingHp(0.35)],
                "Think like the enemy, then build in the way.",
            ),
            t(
                Crown,
                Industry,
                3090.0,
                &[Tech::Shipbuilding, Tech::Philosophy],
                &[E::Vision(1.0), E::TradeIncome(0.20)],
                "Ships sail a fifth faster once they know where they are going.",
            ),
            // Reason
            t(
                Reason,
                Society,
                3100.0,
                &[Tech::Coinage, Tech::Education],
                &[E::GoldIncome(0.20), E::TradeIncome(0.20)],
                "Money that makes money while it sleeps.",
            ),
            t(
                Reason,
                Warfare,
                3280.0,
                &[Tech::Machinery, Tech::Fortification],
                &[E::UnitAttack(0.15)],
                "Thunder in a barrel.",
            ),
            t(
                Reason,
                Society,
                3440.0,
                &[Tech::Education, Tech::Sailing],
                &[E::Knowledge(0.20), E::Vision(2.0)],
                "We are very small, and we worked it out.",
            ),
            t(
                Reason,
                Growth,
                3180.0,
                &[Tech::Education, Tech::Herbalism],
                &[E::Health(15.0), E::PopGrowth(0.25)],
                "Wash your hands. No, really.",
            ),
            t(
                Reason,
                Industry,
                3350.0,
                &[Tech::Machinery, Tech::Guilds],
                &[E::IndustryOutput(0.25), E::GatherOutput(0.25)],
                "The workshop hums by itself now.",
            ),
            t(
                Reason,
                Society,
                4890.0,
                &[Tech::Astronomy, Tech::Medicine, Tech::Banking],
                &[E::Knowledge(0.10), E::Culture(0.25), E::Happiness(5.0)],
                "Dare to know.",
            ),
        ];
        &T[self as usize]
    }
}
