//! Faiths: gentle beliefs that realms found, that spread from town to town, and that nobody is ever forced into.

use crate::{Age, Effect, Effect as E};

kinds! {
    /// Each can be founded by one realm in the world at a time.
    Faith in "faith" {
        KeptFlame = "kept_flame", "The Kept Flame";
        LongRiver = "long_river", "The Long River";
        QuietOrchard = "quiet_orchard", "The Quiet Orchard";
        ManyDoors = "many_doors", "The House of Many Doors";
        PatientStone = "patient_stone", "The Patient Stone";
        WiderSky = "wider_sky", "The Wider Sky";
    }
}

pub struct FaithDef {
    pub desc: &'static str,
    /// Something they say.
    pub saying: &'static str,
}

impl Faith {
    pub const fn def(self) -> &'static FaithDef {
        const T: &[FaithDef; Faith::COUNT] = &[
            FaithDef {
                desc: "Somewhere a fire has never gone out. People take turns to sit up with it, and bring a book.",
                saying: "Leave it burning for whoever is late.",
            },
            FaithDef {
                desc: "Everything passes, and most of it comes round again as rain. They are very relaxed about bridges.",
                saying: "You are allowed to float.",
            },
            FaithDef {
                desc: "Plant a tree you will not sit under. Then sit under somebody else's, and be nice about it.",
                saying: "Ripe is a kind of patience.",
            },
            FaithDef {
                desc: "There are many ways in, and all of them are open. The draught is a matter of doctrine.",
                saying: "Knock if you like. It is not locked.",
            },
            FaithDef {
                desc: "Nothing worth having was ever done in a hurry. Their services start late and end when they end.",
                saying: "The hill is also on its way.",
            },
            FaithDef {
                desc: "They look up once a day, together, and feel pleasantly small. Hats are held on.",
                saying: "There is room.",
            },
        ];
        &T[self as usize]
    }
}

kinds! {
    /// What a faith asks of those who keep it. Its founder picks two.
    Tenet in "tenet of a faith" {
        OpenTable = "open_table", "The Open Table";
        HonestMeasure = "honest_measure", "Honest Measure";
        MorningBells = "morning_bells", "Morning Bells";
        LateMornings = "late_mornings", "Late Mornings";
        LongMemory = "long_memory", "A Long Memory";
        AskedQuestions = "asked_questions", "Questions Are Welcome";
        CleanHands = "clean_hands", "Clean Hands";
        SwordsAtTheDoor = "swords_at_the_door", "Swords at the Door";
        WanderingFeet = "wandering_feet", "Wandering Feet";
        DeepRoots = "deep_roots", "Deep Roots";
    }
}

pub struct TenetDef {
    pub desc: &'static str,
    /// Felt in every town that keeps the faith, wherever it is, by the share of the realm living there.
    pub effects: &'static [Effect],
    /// What it does beyond numbers, in words. Empty for most.
    pub rule: &'static str,
}

/// Tenets each faith has.
pub const TENETS: usize = 2;

impl Tenet {
    pub const fn def(self) -> &'static TenetDef {
        const T: &[TenetDef; Tenet::COUNT] = &[
            TenetDef {
                desc: "One more chair, one more bowl. Nobody asks where you are from until pudding.",
                effects: &[E::PopGrowth(0.10), E::FoodOutput(-0.04)],
                rule: "",
            },
            TenetDef {
                desc: "A pound is a pound, even when nobody is looking. Traders come from far away to be amazed.",
                effects: &[E::TradeIncome(0.12), E::GoldIncome(-0.03)],
                rule: "",
            },
            TenetDef {
                desc: "Up with the sun. The sun has asked them to keep it down.",
                effects: &[E::IndustryOutput(0.06), E::Happiness(-2.0)],
                rule: "",
            },
            TenetDef {
                desc: "Rest is holy, and so is breakfast, in that order.",
                effects: &[E::Happiness(4.0), E::IndustryOutput(-0.05)],
                rule: "",
            },
            TenetDef {
                desc: "Every name is read aloud once a year. It takes most of the year.",
                effects: &[E::Culture(0.12), E::BuildSpeed(-0.06)],
                rule: "",
            },
            TenetDef {
                desc: "Children may interrupt the sermon. Several have improved it.",
                effects: &[E::Knowledge(0.05), E::Culture(-0.06)],
                rule: "",
            },
            TenetDef {
                desc: "Wash before prayer, after prayer, and if in doubt.",
                effects: &[E::Health(6.0), E::Upkeep(0.04)],
                rule: "",
            },
            TenetDef {
                desc: "Weapons are left in the porch, where there is a rack, and a small boy with a ticket system.",
                effects: &[E::Upkeep(-0.05), E::TrainSpeed(-0.20)],
                rule: "Realms that share this faith like each other twice as much",
            },
            TenetDef {
                desc: "Belief is something you do with your boots.",
                effects: &[],
                rule: "Traders and pilgrims spread it twice as well, but its own shrines count for a quarter less",
            },
            TenetDef {
                desc: "It grew here and it likes it here.",
                effects: &[],
                rule: "Shrines count for half as much again in their own town, but its word hardly carries over the hill",
            },
        ];
        &T[self as usize]
    }
}

kinds! {
    /// How a realm treats those who believe something else.
    #[derive(Default)]
    FaithStance in "stance on faiths" {
        #[default]
        Tolerance = "tolerance", "Tolerance";
        Fervour = "fervour", "Fervour";
    }
}

impl FaithStance {
    pub const fn desc(self) -> &'static str {
        match self {
            FaithStance::Tolerance => "Everyone sings what they like, and some of it is quite good.",
            FaithStance::Fervour => "One song, sung loudly. Visitors are handed the words at the gate.",
        }
    }
    /// What it does, a line for each thing.
    pub const fn rules(self) -> &'static [&'static str] {
        match self {
            FaithStance::Tolerance => &[
                "+2 happiness for each further faith with a following here, up to +4",
                "Nobody thinks less of you for what you believe",
            ],
            FaithStance::Fervour => &[
                "Foreign faiths are heard half as well, and your shrines a third better",
                "Shared faith counts for more abroad, and differing faith against you",
                "Up to -4 happiness, by the share of your people who keep another faith",
            ],
        }
    }
}

/// Culture a realm needs to found the first faith in the world. Each one already founded raises it by `FAITH_CULTURE_MORE`.
pub const FAITH_CULTURE: f32 = 80.0;
pub const FAITH_CULTURE_MORE: f32 = 60.0;
/// Gold for the ceremony, most of which is lunch.
pub const FAITH_FEE: f32 = 60.0;
/// Seconds before a realm may change its mind about its [`FaithStance`] again.
pub const STANCE_SECS: u32 = 300;
/// What each follower abroad sends home to the keeper of a faith each minute, and the most that comes of it. The realms
/// they live in lose nothing.
pub const LETTER_GOLD: f32 = 0.05;
pub const LETTER_GOLD_MOST: f32 = 14.0;
pub const LETTER_CULTURE: f32 = 0.03;
pub const LETTER_CULTURE_MOST: f32 = 8.0;
/// Pilgrim squads that each temple can send out at a time.
pub const PILGRIMS_PER_TEMPLE: usize = 2;
/// Realms look for agents from this age on.
pub const AGENT_AGE: Age = Age::Bronze;
