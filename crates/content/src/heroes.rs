//! Heroes: what they are called to, what they learn, what they carry, and where they go. The rules are in `heroes` of the
//! simulation.
//!
//! Every line is a whole sentence with places to fill in such as `{name}`. As with people, nothing says "he" or "she" about
//! somebody of a realm. Only those met on the road, who are always the same, are a "he" or a "she".

use crate::{Age, Effect, Effect as E};

mod places;
mod relics;
mod scenes;
mod words;

#[cfg(test)]
mod tests;

pub use places::*;
pub use relics::*;
pub use scenes::*;
pub use words::*;

kinds! {
    /// What a choice on the road asks of whoever makes it.
    Craft in "craft of a hero" {
        Might = "might", "Might";
        Lore = "lore", "Lore";
        Wilds = "wilds", "Wilds";
        Guile = "guile", "Guile";
        Heart = "heart", "Heart";
    }
}

impl Craft {
    pub const fn desc(self) -> &'static str {
        match self {
            Craft::Might => "Lifting it, holding it up, or standing in front of it.",
            Craft::Lore => "Old letters, old stones, and knowing which of them is lying.",
            Craft::Wilds => "Weather, tracks, and which of the berries.",
            Craft::Guile => "Locks, back doors and a straight face.",
            Craft::Heart => "Keeping everyone going, and being believed.",
        }
    }
}

kinds! {
    Calling in "calling of a hero" {
        Captain = "captain", "Captain";
        Ranger = "ranger", "Ranger";
        Scholar = "scholar", "Loremaster";
        Healer = "healer", "Wayside Healer";
        Rogue = "rogue", "Rogue";
        Envoy = "envoy", "Envoy";
    }
}

/// What a knack or a relic does for whoever has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gift {
    /// Better at one craft.
    Craft(Craft, u8),
    /// Better at all of them.
    Crafts(u8),
    /// For the squad they lead: attack, health and speed, as shares.
    Squad { attack: f32, hp: f32, speed: f32 },
    /// For the realm, while they are at home and well.
    Home(Effect),
    /// Their party needs this much less food and gold.
    Thrift(f32),
    /// Their party travels this much faster.
    Swift(f32),
    /// Their party brings home this much more gold and goods.
    Haul(f32),
    /// Learns this much faster.
    Keen(f32),
    /// Everybody else in the party learns this much faster.
    Teach(f32),
    /// Is on their feet again in half the time.
    Tough,
    /// Nobody in their party is hurt as easily: this share of all wounds does not happen.
    Nurse(f32),
    /// Never dies of a dangerous choice.
    Escape,
}

pub struct CallingDef {
    pub desc: &'static str,
    /// Of each [`Craft`], as a beginner.
    pub crafts: [u8; Craft::COUNT],
    /// Grows by one with every level.
    pub main: Craft,
    /// What two picks are offered on reaching levels 2, 3, 4 and 5.
    pub knacks: [[Knack; 2]; HERO_LEVELS - 1],
}

impl Calling {
    pub const fn def(self) -> &'static CallingDef {
        use Knack as K;
        const T: &[CallingDef; Calling::COUNT] = &[
            CallingDef {
                desc: "Goes first through doors, and counts everybody out again.",
                crafts: [4, 1, 2, 1, 2],
                main: Craft::Might,
                knacks: [
                    [K::HoldTheLine, K::QuickMarch],
                    [K::ThickSkin, K::QuickStudy],
                    [K::FirstThrough, K::OldSoldier],
                    [K::EveryTrade, K::SongOfTheirOwn],
                ],
            },
            CallingDef {
                desc: "Knows where the path went, and why it thought better of it.",
                crafts: [2, 1, 4, 2, 1],
                main: Craft::Wilds,
                knacks: [
                    [K::ReadsTheGround, K::ShortCuts],
                    [K::ThickSkin, K::QuickStudy],
                    [K::NightEyes, K::ColdCamp],
                    [K::EveryTrade, K::SongOfTheirOwn],
                ],
            },
            CallingDef {
                desc: "Has read about this place. Did not expect it to be so damp.",
                crafts: [1, 4, 1, 2, 2],
                main: Craft::Lore,
                knacks: [
                    [K::OldAlphabets, K::MarginNotes],
                    [K::ThickSkin, K::QuickStudy],
                    [K::KnowsTheWorth, K::ThinksAloud],
                    [K::EveryTrade, K::SongOfTheirOwn],
                ],
            },
            CallingDef {
                desc: "Carries bandages, soup and bad news, in that order.",
                crafts: [1, 2, 3, 1, 4],
                main: Craft::Heart,
                knacks: [
                    [K::CleanBandages, K::KitchenGarden],
                    [K::ThickSkin, K::QuickStudy],
                    [K::StillAwake, K::FieldHospital],
                    [K::EveryTrade, K::SongOfTheirOwn],
                ],
            },
            CallingDef {
                desc: "Was never here, and has a receipt to prove it.",
                crafts: [2, 1, 1, 4, 2],
                main: Craft::Guile,
                knacks: [
                    [K::SoftBoots, K::DeepPockets],
                    [K::ThickSkin, K::QuickStudy],
                    [K::BackDoor, K::KnowsAFence],
                    [K::EveryTrade, K::SongOfTheirOwn],
                ],
            },
            CallingDef {
                desc: "Can be shown to anybody, and comes back with their recipes.",
                crafts: [1, 3, 1, 2, 4],
                main: Craft::Heart,
                knacks: [
                    [K::EasyManner, K::KnowsTheInnkeeper],
                    [K::ThickSkin, K::QuickStudy],
                    [K::LettersOfPassage, K::OpenDoors],
                    [K::EveryTrade, K::SongOfTheirOwn],
                ],
            },
        ];
        &T[self as usize]
    }
}

kinds! {
    /// Picks on reaching a new level, one out of two each time.
    Knack in "knack of a hero" {
        HoldTheLine = "hold_the_line", "Hold the Line";
        QuickMarch = "quick_march", "Quick March";
        FirstThrough = "first_through", "First Through the Door";
        OldSoldier = "old_soldier", "Old Soldier";
        ReadsTheGround = "reads_the_ground", "Reads the Ground";
        ShortCuts = "short_cuts", "Short Cuts";
        NightEyes = "night_eyes", "Night Eyes";
        ColdCamp = "cold_camp", "Cold Camp";
        OldAlphabets = "old_alphabets", "Old Alphabets";
        MarginNotes = "margin_notes", "Notes in the Margin";
        KnowsTheWorth = "knows_the_worth", "Knows What It Is Worth";
        ThinksAloud = "thinks_aloud", "Thinks Aloud";
        CleanBandages = "clean_bandages", "Clean Bandages";
        KitchenGarden = "kitchen_garden", "Kitchen Garden";
        StillAwake = "still_awake", "Still Awake";
        FieldHospital = "field_hospital", "Field Hospital";
        SoftBoots = "soft_boots", "Soft Boots";
        DeepPockets = "deep_pockets", "Deep Pockets";
        BackDoor = "back_door", "There Is Always a Back Door";
        KnowsAFence = "knows_a_fence", "Knows Somebody Who Buys";
        EasyManner = "easy_manner", "Easy Manner";
        KnowsTheInnkeeper = "knows_the_innkeeper", "Knows the Innkeeper";
        LettersOfPassage = "letters_of_passage", "Letters of Passage";
        OpenDoors = "open_doors", "Open Doors";
        ThickSkin = "thick_skin", "Thick Skin";
        QuickStudy = "quick_study", "Quick Study";
        EveryTrade = "every_trade", "A Bit of Everything";
        SongOfTheirOwn = "song_of_their_own", "A Song of Their Own";
    }
}

pub struct KnackDef {
    pub desc: &'static str,
    /// What it does, in plain words. A test compares the numbers with `gift`.
    pub gain: &'static str,
    pub gift: Gift,
}

const fn knack(desc: &'static str, gain: &'static str, gift: Gift) -> KnackDef {
    KnackDef { desc, gain, gift }
}

const fn squad(attack: f32, hp: f32, speed: f32) -> Gift {
    Gift::Squad { attack, hp, speed }
}

impl Knack {
    pub const fn def(self) -> &'static KnackDef {
        const T: &[KnackDef; Knack::COUNT] = &[
            knack(
                "Says it quietly. It carries.",
                "The squad they lead has 10% more health",
                squad(0.0, 0.10, 0.0),
            ),
            knack(
                "Left, right, and no looking at the view.",
                "The squad they lead moves 12% faster",
                squad(0.0, 0.0, 0.12),
            ),
            knack("Knocks afterwards.", "+2 might", Gift::Craft(Craft::Might, 2)),
            knack(
                "Has seen this before, and remembers how it ended.",
                "The squad they lead hits 12% harder",
                squad(0.12, 0.0, 0.0),
            ),
            knack(
                "A bent blade of grass is a whole letter.",
                "+2 wilds",
                Gift::Craft(Craft::Wilds, 2),
            ),
            knack(
                "They are short. They are not dry.",
                "Their party travels 20% faster",
                Gift::Swift(0.20),
            ),
            knack(
                "Walks round the town after dark, and is never surprised by it.",
                "+1 vision for the realm while at home",
                Gift::Home(E::Vision(1.0)),
            ),
            knack(
                "No fire, no second helpings, no complaints.",
                "Their party needs 25% less food and gold to set out",
                Gift::Thrift(0.25),
            ),
            knack(
                "Reads the inscription, and then the scratches under it.",
                "+2 lore",
                Gift::Craft(Craft::Lore, 2),
            ),
            knack(
                "Returns library books with corrections.",
                "+2% knowledge for the realm while at home",
                Gift::Home(E::Knowledge(0.02)),
            ),
            knack(
                "Leaves the gold plate. Takes the ugly jug.",
                "Their party brings home 20% more gold and goods",
                Gift::Haul(0.20),
            ),
            knack(
                "Explains it while doing it. Then explains why it fell over.",
                "The others in their party earn 25% more experience",
                Gift::Teach(0.25),
            ),
            knack(
                "Boiled, rolled, and counted twice.",
                "33% of the wounds in their party do not happen",
                Gift::Nurse(0.33),
            ),
            knack(
                "Half of it is for soup. The other half is for what the soup cannot do.",
                "+2 health for the realm while at home",
                Gift::Home(E::Health(2.0)),
            ),
            knack(
                "Sat up with you. Will not mention it.",
                "+2 heart",
                Gift::Craft(Craft::Heart, 2),
            ),
            knack(
                "A tent, a kettle and a firm voice.",
                "The squad they lead has 15% more health",
                squad(0.0, 0.15, 0.0),
            ),
            knack(
                "The third stair creaks. It did not creak.",
                "+2 guile",
                Gift::Craft(Craft::Guile, 2),
            ),
            knack(
                "They were deeper on the way back.",
                "Their party brings home 20% more gold and goods",
                Gift::Haul(0.20),
            ),
            knack(
                "Finds it on the way in.",
                "Never dies of a dangerous choice",
                Gift::Escape,
            ),
            knack(
                "No names. A fair price, though.",
                "+2% gold income for the realm while at home",
                Gift::Home(E::GoldIncome(0.02)),
            ),
            knack(
                "Has been told a great many secrets, and still likes people.",
                "+2 heart",
                Gift::Craft(Craft::Heart, 2),
            ),
            knack(
                "And the innkeeper's cousin, one valley over.",
                "Their party needs 25% less food and gold to set out",
                Gift::Thrift(0.25),
            ),
            knack("Most of the seals are real.", "+2 guile", Gift::Craft(Craft::Guile, 2)),
            knack(
                "Is asked to stay for supper, and brings the order book.",
                "+4% trade income for the realm while at home",
                Gift::Home(E::TradeIncome(0.04)),
            ),
            knack(
                "It is mostly scars. They are mostly good stories.",
                "Is on their feet again in half the time",
                Gift::Tough,
            ),
            knack(
                "Makes every mistake once, thoroughly.",
                "Earns 25% more experience",
                Gift::Keen(0.25),
            ),
            knack(
                "Has done that as well, one summer.",
                "+1 to every craft",
                Gift::Crafts(1),
            ),
            knack(
                "Eleven verses. People know all of them.",
                "+3% culture for the realm while at home",
                Gift::Home(E::Culture(0.03)),
            ),
        ];
        &T[self as usize]
    }
}

kinds! {
    /// What a party can pack. Each helps with some choices along the way.
    Kit in "luggage" {
        Ropes = "ropes", "Ropes and Hooks";
        Lamps = "lamps", "Lamps and Oil";
        Remedies = "remedies", "Remedies";
        Wares = "wares", "Things to Trade";
        Blankets = "blankets", "Blankets and Tea";
    }
}

pub struct KitDef {
    pub desc: &'static str,
    pub gain: &'static str,
    /// Gold and food in the first age. Both grow with the ages, like the finds.
    pub gold: f32,
    pub food: f32,
}

const fn kit(desc: &'static str, gain: &'static str, gold: f32, food: f32) -> KitDef {
    KitDef { desc, gain, gold, food }
}

impl Kit {
    pub const fn def(self) -> &'static KitDef {
        const T: &[KitDef; Kit::COUNT] = &[
            kit(
                "For going up, for going down, and for the donkey.",
                "+18% wherever ropes help: steep, deep and broken places",
                10.0,
                0.0,
            ),
            kit(
                "It is always darker than they said.",
                "+18% wherever light helps: caves, cellars and long nights",
                12.0,
                0.0,
            ),
            kit(
                "Three bottles, all brown. Read the labels.",
                "+18% wherever somebody needs care, and 33% of all wounds do not happen",
                14.0,
                0.0,
            ),
            kit(
                "Beads, needles, a mirror, and a clock that nearly works.",
                "+18% wherever there is somebody to talk to",
                18.0,
                0.0,
            ),
            kit(
                "Morale, by weight.",
                "+18% wherever it is cold, wet or a long way from home",
                6.0,
                15.0,
            ),
        ];
        &T[self as usize]
    }
}

/// What the right kit adds to a chance.
pub const KIT_HELPS: f32 = 0.18;
/// How many kinds of kit a party can carry.
pub const KIT_MOST: usize = 3;
/// Share of wounds that remedies prevent.
pub const REMEDIES_SPARE: f32 = 0.33;

pub const HERO_LEVELS: usize = 5;
/// Experience for levels 2 to 5.
pub const HERO_LESSONS: [u32; HERO_LEVELS - 1] = [90, 230, 430, 700];
/// Heroes in one party, at most.
pub const PARTY_MOST: usize = 3;
/// Relics on display that do something for the realm. More may be shown.
pub const SHELF_AT_WORK: usize = 4;
/// Heroes leave the road at this age.
pub const HERO_RETIRES: u32 = 60;
/// Gold to take a hero into service in the first age, and what each further age adds.
pub const HERO_FEE: [f32; 2] = [30.0, 25.0];
/// Pieces of the old map it takes to find the way to the first fire, and the age from which on somebody can read them.
pub const MAP_PIECES: u8 = 5;
pub const FIRST_FIRE_AGE: Age = Age::Reason;
/// How many must go there, and the level that one of them must have.
pub const FIRE_PARTY: usize = 3;
pub const FIRE_LEVEL: u8 = 4;
/// Heroes in a party of two realms.
pub const JOINT_MOST: usize = 4;

/// How many heroes a realm can have in each age.
pub const fn heroes_most(age: Age) -> usize {
    match age {
        Age::Hearth => 1,
        Age::Bronze => 2,
        Age::Iron => 3,
        _ => 4,
    }
}

/// Gold and food to set out with, before any [`Gift::Thrift`]. Used by the simulation to charge and by the interface to say
/// so beforehand.
pub fn trip_cost(age: Age, quest: Quest, depth: u8, heroes: usize, kits: &[Kit], thrift: f32) -> [f32; 2] {
    let grown = 1.0 + 0.6 * age.index() as f32;
    let far = match quest {
        Quest::FirstFire => 5.0,
        Quest::FarIsles | Quest::LongRoad => 2.4,
        _ => 0.7 + 0.3 * f32::from(depth),
    };
    let mut gold = (6.0 + 5.0 * heroes as f32) * far;
    let mut food = (14.0 + 10.0 * heroes as f32) * far;
    for k in kits {
        gold += k.def().gold;
        food += k.def().food;
    }
    let share = grown * (1.0 - thrift.clamp(0.0, 0.5));
    [(gold * share).round(), (food * share).round()]
}

/// What a whole party has of a craft: all of the best, and a third of what the others have together.
pub fn party_craft(each: &[u8]) -> u8 {
    let best = each.iter().copied().max().unwrap_or(0);
    let rest: u32 = each.iter().map(|v| u32::from(*v)).sum::<u32>() - u32::from(best);
    best + (rest / 3).min(20) as u8
}
