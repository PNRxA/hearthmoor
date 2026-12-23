//! The people who run towns on a ruler's behalf.

use crate::{Amount, Cost, Effect, Effect as E, Resource::*};

kinds! {
    /// What a governor is known for. Good at something, and tiresome about something else.
    GovernorTrait in "trait of a governor" {
        GreenFingered = "green_fingered", "Green-Fingered";
        PennyWise = "penny_wise", "Penny-Wise";
        Bookish = "bookish", "Bookish";
        Reveller = "reveller", "Reveller";
        Drillmaster = "drillmaster", "Drillmaster";
        Scaffolder = "scaffolder", "Scaffolder";
        Haggler = "haggler", "Haggler";
        Stargazer = "stargazer", "Stargazer";
        SootStained = "soot_stained", "Soot-Stained";
        Woodwise = "woodwise", "Woodwise";
        Bonesetter = "bonesetter", "Bonesetter";
        Matchmaker = "matchmaker", "Matchmaker";
        NightOwl = "night_owl", "Night Owl";
        Squirrel = "squirrel", "Squirrel";
        Dandy = "dandy", "Dandy";
        Mender = "mender", "Mender";
    }
}

pub struct GovernorTraitDef {
    pub desc: &'static str,
    /// At level 1. What is good about them grows with experience, what is not stays as it is.
    pub effects: &'static [Effect],
}

impl GovernorTrait {
    pub const fn def(self) -> &'static GovernorTraitDef {
        const T: &[GovernorTraitDef; GovernorTrait::COUNT] = &[
            GovernorTraitDef {
                desc: "Talks to the turnips. The turnips seem to listen.",
                effects: &[E::FoodOutput(0.14), E::IndustryOutput(-0.05)],
            },
            GovernorTraitDef {
                desc: "Counts the coins, then counts them again to be polite.",
                effects: &[E::GoldIncome(0.12), E::Happiness(-3.0)],
            },
            GovernorTraitDef {
                desc: "Reads at breakfast, at council and while crossing the road.",
                effects: &[E::Knowledge(0.14), E::BuildSpeed(-0.05)],
            },
            GovernorTraitDef {
                desc: "Has never once left a party first.",
                effects: &[E::Happiness(5.0), E::Upkeep(0.08)],
            },
            GovernorTraitDef {
                desc: "Rises before the cockerel, and wakes it.",
                effects: &[E::TrainSpeed(0.25), E::UnitAttack(0.06), E::Happiness(-2.0)],
            },
            GovernorTraitDef {
                desc: "Cannot see an empty plot without holding up a thumb at it.",
                effects: &[E::BuildSpeed(0.20), E::Culture(-0.06)],
            },
            GovernorTraitDef {
                desc: "Once sold a man his own hat.",
                effects: &[E::TradeIncome(0.20), E::Knowledge(-0.05)],
            },
            GovernorTraitDef {
                desc: "Walks into things, but always beautifully.",
                effects: &[E::Culture(0.20), E::GatherOutput(-0.05)],
            },
            GovernorTraitDef {
                desc: "Leaves fingerprints on every document of state.",
                effects: &[E::IndustryOutput(0.14), E::Health(-3.0)],
            },
            GovernorTraitDef {
                desc: "Knows every tree by name and most of them by character.",
                effects: &[E::GatherOutput(0.14), E::Culture(-0.05)],
            },
            GovernorTraitDef {
                desc: "Will look at your tongue whether you asked or not.",
                effects: &[E::Health(8.0), E::GoldIncome(-0.05)],
            },
            GovernorTraitDef {
                desc: "Has already picked someone out for you.",
                effects: &[E::PopGrowth(0.20), E::Knowledge(-0.04)],
            },
            GovernorTraitDef {
                desc: "Has not slept since the spring, and has seen everything.",
                effects: &[E::BuildingHp(0.18), E::Vision(1.0), E::FoodOutput(-0.04)],
            },
            GovernorTraitDef {
                desc: "You never know when you might need four hundred buckets.",
                effects: &[E::Storage(0.20), E::TradeIncome(-0.06)],
            },
            GovernorTraitDef {
                desc: "The hat arrives first. The governor follows.",
                effects: &[E::Happiness(4.0), E::Culture(0.08), E::GoldIncome(-0.06)],
            },
            GovernorTraitDef {
                desc: "Darns socks, fences and grudges.",
                effects: &[E::Upkeep(-0.12), E::IndustryOutput(-0.04)],
            },
        ];
        &T[self as usize]
    }
}

kinds! {
    /// Something a governor asks for.
    Plea in "wish of a governor" {
        Raise = "raise", "A Rise in Pay";
        Supper = "supper", "A Proper Supper";
        Books = "books", "A Shelf of Books";
        Roof = "roof", "A Roof That Holds";
        Tools = "tools", "Decent Tools";
        Leave = "leave", "A Few Days Off";
    }
}

pub struct PleaDef {
    pub text: &'static str,
    pub cost: Cost,
}

impl Plea {
    pub const fn def(self) -> &'static PleaDef {
        const T: &[PleaDef; Plea::COUNT] = &[
            PleaDef {
                text: "I have done the sums, and the sums say I am cheap.",
                cost: &[(Gold, 60.0)],
            },
            PleaDef {
                text: "The council would argue less with its mouth full.",
                cost: &[(Food, 80.0)],
            },
            PleaDef {
                text: "I have read the one we have. Twice.",
                cost: &[(Gold, 45.0)],
            },
            PleaDef {
                text: "It rains on the ledgers. The figures are running together.",
                cost: &[(Wood, 90.0)],
            },
            PleaDef {
                text: "The town hammer has two owners and no handle.",
                cost: &[(Wood, 40.0), (Stone, 40.0)],
            },
            PleaDef {
                text: "My aunt is getting married again. Somebody has to stop the speeches.",
                cost: &[],
            },
        ];
        &T[self as usize]
    }
}

/// Paid to a new governor on arrival, times one more than the age reached.
pub const GOVERNOR_FEE: f32 = 40.0;
/// Gold per minute for each level.
pub const GOVERNOR_WAGE: f32 = 1.0;
pub const GOVERNOR_LEVELS: u8 = 5;
/// Different portraits: `portrait/governor_0` and so on.
pub const GOVERNOR_FACES: u8 = 24;

/// What a trait's effects come to at a level.
pub fn governor_effects(t: GovernorTrait, level: u8) -> impl Iterator<Item = Effect> {
    let grown = 1.0 + 0.25 * f32::from(level.clamp(1, GOVERNOR_LEVELS) - 1);
    (t.def().effects.iter()).map(move |e| if e.is_good() { e.scaled(grown) } else { *e })
}

pub const GOVERNOR_NAMES: &[&str] = &[
    "Osric Thimblewick",
    "Petra Vane",
    "Old Hob Larkin",
    "Ysolde Crumb",
    "Barnaby Fisk",
    "Marguerite Oats",
    "Tam o' the Bridge",
    "Sunniva Dale",
    "Corvin Ashpenny",
    "Bettany Rook",
    "Ludo Marchbanks",
    "Ingrith Salt",
    "Wat Underhill",
    "Philippa Nettle",
    "Jory Quill",
    "Aunt Brisket",
    "Emeric Dove",
    "Hesper Lowe",
    "Dunstan Pike",
    "Oriel Fenwick",
    "Mother Tansy",
    "Garrick Loam",
    "Isaura Bell",
    "Nob Carraway",
    "Winifred Stoat",
    "Alaric Pottage",
    "Rosamund Eel",
    "Cuthbert Moss",
    "Linnet Harrow",
    "Severin Coil",
    "Dagny Plume",
    "Absalom Tuck",
    "Clemency Wren",
    "Ragnhild Oar",
    "Piers Gooseberry",
    "Zenobia Marl",
    "Hal Withers",
    "Orla Kettleby",
    "Lambert Sly",
    "Edda Broadaxe",
    "Josse Candlemas",
    "Marta Holloway",
    "Finch Abernathy",
    "Sabine Thorne",
    "Uncle Vetch",
    "Tilda Greaves",
    "Ambrose Pell",
    "Nan Copperpot",
];

/// Something people say about them, whatever their trait.
pub const GOVERNOR_QUIRKS: &[&str] = &[
    "Keeps a list of everyone who has ever been late.",
    "Is followed everywhere by the same goose.",
    "Claims to have invented the sandwich, and may have.",
    "Hums during executions of policy.",
    "Has strong opinions about gravel.",
    "Will not cross a bridge without thanking it.",
    "Owns eleven spoons and can tell them apart.",
    "Was once mistaken for a bishop and did not correct it.",
    "Signs everything twice, in case the first one runs out.",
    "Laughs at jokes a day later.",
    "Has a cousin in every town and owes money to most.",
    "Sleeps in a chair, on principle.",
    "Collects doorknobs. Doors have been complaining.",
    "Can predict rain, but only yesterday's.",
    "Owns half a boat, and will not say which half.",
    "Keeps bees in the council chamber.",
    "Is writing a history of the realm. It has reached Tuesday.",
    "Lost a duel to a scarecrow and speaks well of it.",
    "Waters the hat stand.",
    "Knows three card tricks and one of them works.",
    "Has never been seen to eat, only to have eaten.",
    "Refers to the weather as a colleague.",
    "Carries a spare door key to a house that burned down.",
    "Bows to cats.",
    "Pronounces the silent letters.",
    "Won the pie contest and has been insufferable since.",
    "Whittles very small, very accurate insults.",
    "Is on first-name terms with every pothole.",
    "Arrives early and waits outside, looking punctual.",
    "Believes the moon is watching, and dresses for it.",
    "Can whistle in two languages.",
    "Has retired four times already.",
];

/// Small news from a town, told by its governor. `{g}` is the governor, `{t}` the town.
pub const GOSSIP: &[&str] = &[
    "{g} writes from {t}: the pig is back, and nobody will say where it has been.",
    "{g} reports that {t} has voted on the colour of the pump. It is still brown.",
    "{g} has opened a very short bridge in {t}, with a very long speech.",
    "{g} begs to report that the ghost in {t} was a cupboard.",
    "{g} has settled the matter of the two bakers in {t}. There are now three.",
    "{g} writes that {t} is quiet, and that this is suspicious.",
    "{g} has introduced queueing to {t}. People are lining up to try it.",
    "{g} informs you that the largest marrow in {t} has been stolen, and is being looked for by smell.",
    "{g} has had the potholes of {t} numbered. Work on filling them may follow.",
    "{g} reports a fine week in {t}. Somebody even waved.",
    "{g} asks whether {t} may keep the bear. There is no further detail.",
    "{g} writes that the choir of {t} has improved, or stopped.",
];

/// Whether a governor's plea can be met from what is there.
pub fn covers(stock: &[f32], cost: &[Amount]) -> bool {
    cost.iter().all(|(r, a)| stock.get(r.index()).is_some_and(|s| *s >= *a))
}
