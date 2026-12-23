//! The people of a town: what they are called, what they are like, what they do all day, and everything they say.
//!
//! Lines are whole sentences with places to fill in such as `{name}`, never pieces of grammar, so that they can be
//! translated one by one. Nothing here says "he" or "she": lines about a person do without.

use crate::{BuildingKind, Effect, Effect as E, TICKS_PER_SEASON};

mod gazette;
mod lives;
mod names;
mod thoughts;
mod work;

pub use gazette::*;
pub use lives::*;
pub use names::*;
pub use thoughts::*;
pub use work::*;

/// People have a birthday every season, so that a child of the first year can be a grandparent by the last age.
pub const TICKS_PER_BIRTHDAY: u64 = TICKS_PER_SEASON;
/// From this age on people work, marry and march. A little earlier they lend a hand.
pub const GROWN_UP: u32 = 15;
pub const ELDERLY: u32 = 60;

/// How somebody looks through life: a figure in the street and a portrait for each stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub woman: bool,
    /// Figures `u/villager/v<n>` as a child, grown up and elderly.
    pub figures: [u8; STAGES],
}

/// Child, grown up, elderly. Portraits are `portrait/folk_<look>_<stage>`.
pub const STAGES: usize = 3;

pub const fn stage(age: u32) -> usize {
    match age {
        0..GROWN_UP => 0,
        GROWN_UP..ELDERLY => 1,
        _ => 2,
    }
}

const fn look(woman: bool, child: u8, grown: u8, old: u8) -> Look {
    Look {
        woman,
        figures: [child, grown, old],
    }
}

/// The order is that of `PEOPLE` in `tools/art/ui_folk.py`: women first, then men.
pub const LOOKS: &[Look] = &[
    look(true, 6, 3, 7),
    look(true, 6, 8, 7),
    look(true, 6, 9, 7),
    look(true, 6, 3, 7),
    look(true, 12, 1, 13),
    look(true, 12, 10, 13),
    look(true, 12, 1, 13),
    look(true, 12, 11, 13),
    look(true, 12, 11, 13),
    look(true, 12, 10, 13),
    look(false, 4, 0, 5),
    look(false, 4, 14, 5),
    look(false, 4, 15, 5),
    look(false, 4, 0, 5),
    look(false, 16, 2, 17),
    look(false, 16, 18, 17),
    look(false, 16, 2, 17),
    look(false, 16, 19, 17),
    look(false, 16, 19, 17),
    look(false, 16, 18, 17),
];
/// How many figures there are.
pub const FIGURES: usize = 20;

kinds! {
    /// Temperament, for life.
    Nature {
        Cheerful = "cheerful", "Cheerful";
        Gloomy = "gloomy", "Gloomy";
        Stubborn = "stubborn", "Stubborn";
        Nosy = "nosy", "Nosy";
        Dreamy = "dreamy", "Dreamy";
        Thrifty = "thrifty", "Thrifty";
        Proud = "proud", "Proud";
        Gentle = "gentle", "Gentle";
        Prickly = "prickly", "Prickly";
        Curious = "curious", "Curious";
        Shy = "shy", "Shy";
        Loud = "loud", "Loud";
        Patient = "patient", "Patient";
        Reckless = "reckless", "Reckless";
        Tidy = "tidy", "Tidy";
        Hungry = "hungry", "Always Hungry";
    }
}

kinds! {
    /// What somebody has become known for.
    Fame {
        HundredthTool = "hundredth_tool", "Smith of the Hundredth Tool";
        TwiceWounded = "twice_wounded", "Twice-Wounded Sergeant";
        FoundTheRuins = "found_the_ruins", "Finder of the Ruins";
        Eldest = "eldest", "Oldest Soul in Town";
        Foundling = "foundling", "Child From the Basket";
        LastStone = "last_stone", "Layer of the Last Stone";
        FedTheTown = "fed_the_town", "Keeper of the Last Loaf";
        SickbedSaint = "sickbed_saint", "Healer Who Stayed";
        FullHouse = "full_house", "Head of a Full House";
        LoneSurvivor = "lone_survivor", "The One Who Came Back";
        CampBreaker = "camp_breaker", "Breaker of Camps";
        FirstScholar = "first_scholar", "Scholar of the First Page";
        LongRoad = "long_road", "Friend of the Long Road";
        VoiceOfFaith = "voice_of_faith", "Voice at the Door";
        LifeOfTheFeast = "life_of_the_feast", "Life of the Feast";
        Peacemaker = "peacemaker", "Mender of Fences";
    }
}

pub struct FameDef {
    /// How it came about.
    pub desc: &'static str,
    /// Told to the realm when it happens.
    pub news: &'static str,
    /// While they live here. Small on purpose.
    pub effects: &'static [Effect],
    /// Carved on the stone.
    pub epitaphs: &'static [&'static str],
}

impl Fame {
    pub const fn def(self) -> &'static FameDef {
        const T: &[FameDef; Fame::COUNT] = &[
            FameDef {
                desc: "Made the hundredth tool of the realm, held it up to the light, and asked for the hundred and first iron.",
                news: "{name} has made the hundredth tool of the realm. The other ninety-nine have been told not to take it personally.",
                effects: &[E::IndustryOutput(0.02)],
                epitaphs: &[
                    "The anvil is still warm.",
                    "Measured twice. Always.",
                    "Everything {name} made still works.",
                ],
            },
            FameDef {
                desc: "Has been carried off the field twice, and complained about the stretcher both times.",
                news: "{name} has been wounded a second time and is asking who moved the front line.",
                effects: &[E::UnitHp(0.02)],
                epitaphs: &[
                    "The third time, it was only a bed.",
                    "At ease.",
                    "Held the line, then held a grudge.",
                ],
            },
            FameDef {
                desc: "Followed the scouts out of town, got lost, and found something a thousand years old on the way back.",
                news: "{name}, aged {n}, has found forgotten ruins, and is very late for supper.",
                effects: &[E::Knowledge(0.01)],
                epitaphs: &[
                    "Went to have a look.",
                    "Found it. Whatever it was.",
                    "Late for supper, one last time.",
                ],
            },
            FameDef {
                desc: "Has outlived everybody who could contradict the stories.",
                news: "{name}, aged {n}, is now the oldest soul in town, and has begun correcting the chronicle.",
                effects: &[E::Culture(0.02)],
                epitaphs: &[
                    "Remembered everything, including what you said.",
                    "Saw it all. Was not impressed by most of it.",
                    "Knew where everything used to be.",
                ],
            },
            FameDef {
                desc: "Was left on the steps of the town hall in a basket, with a wooden spoon. Still has the spoon.",
                news: "The child from the basket has a name now: {name}. The spoon has been put somewhere safe.",
                effects: &[E::Happiness(1.0)],
                epitaphs: &[
                    "Arrived in a basket. Left in good company.",
                    "The spoon is in here too.",
                    "Everybody's child.",
                ],
            },
            FameDef {
                desc: "Set the last stone of a wonder, stepped back to look, and nearly stepped off.",
                news: "{name} has laid the last stone of {thing}, and would like it known that it is straight.",
                effects: &[E::BuildSpeed(0.03)],
                epitaphs: &[
                    "One more stone. Straight.",
                    "Built to be looked up at.",
                    "The other one is bigger.",
                ],
            },
            FameDef {
                desc: "Cut the last loaf into very small, very equal pieces until the carts came in.",
                news: "The hungry days are over. {name} shared out the last loaf, and has been asked to share out everything else from now on.",
                effects: &[E::FoodOutput(0.02)],
                epitaphs: &[
                    "There was always a bit more.",
                    "Everyone got the same. {name} got the crust.",
                    "Please help yourself.",
                ],
            },
            FameDef {
                desc: "Stayed with the sick when it would have been sensible not to, and made soup.",
                news: "The sickness has passed. {name} stayed up with it for all of us, and has now gone to bed.",
                effects: &[E::Health(1.0)],
                epitaphs: &[
                    "Sat up so that others could sleep.",
                    "The soup recipe is on the back.",
                    "Drink something hot.",
                ],
            },
            FameDef {
                desc: "Has raised six children, and can still name them in order on a good day.",
                news: "{name} has a sixth child, and a table that no longer fits through the door.",
                effects: &[E::PopGrowth(0.02)],
                epitaphs: &[
                    "Somebody was always up.",
                    "Survived by practically everyone.",
                    "Shut the door, please.",
                ],
            },
            FameDef {
                desc: "Marched out with a squad and walked back alone. Sets two places at table.",
                news: "{name} is the only one of the squad to come home. Nobody asks. Somebody always sits down next to {name} at supper.",
                effects: &[E::UnitAttack(0.02)],
                epitaphs: &[
                    "Caught up with the others.",
                    "Came back once. That was enough.",
                    "All present.",
                ],
            },
            FameDef {
                desc: "Was first over the fence of a raider camp, having misheard the order.",
                news: "{name} was first into the raiders' camp, and has brought back their kettle.",
                effects: &[E::UnitAttack(0.02)],
                epitaphs: &[
                    "First in. Finally out.",
                    "The kettle stays with the family.",
                    "Never did hear the order.",
                ],
            },
            FameDef {
                desc: "Turned the page on which a new age began, and wrote a small note in the margin.",
                news: "The {thing} has begun, and {name} is said to have read about it first.",
                effects: &[E::Knowledge(0.02)],
                epitaphs: &["To be continued.", "See also: everything.", "Still has a book out."],
            },
            FameDef {
                desc: "Has walked the trade road so often that the milestones say good morning.",
                news: "{name} is back from the road again. The dog at the third milestone has started to pine.",
                effects: &[E::TradeIncome(0.03)],
                epitaphs: &[
                    "Gone on ahead.",
                    "Knew a shorter way.",
                    "The mule would like it known that it is sad.",
                ],
            },
            FameDef {
                desc: "Stands at the door of the temple and asks people how they are. People keep telling.",
                news: "{name} has been speaking at the temple door. Nobody was converted, and everybody stayed.",
                effects: &[E::Happiness(1.0)],
                epitaphs: &["It is not locked.", "Listened for a living.", "Knows now."],
            },
            FameDef {
                desc: "Was last to leave three festivals, and is believed to be still at one of them.",
                news: "{name} danced until the lamps went out, and then with the lamps.",
                effects: &[E::Happiness(1.0)],
                epitaphs: &[
                    "Went home early, for once.",
                    "Please dance.",
                    "Owes the fiddler a drink. The fiddler has forgiven it.",
                ],
            },
            FameDef {
                desc: "Talked two families out of a feud by boring both of them equally.",
                news: "{name} has mended a fence between two families, and also the actual fence.",
                effects: &[E::Happiness(1.0)],
                epitaphs: &[
                    "Both families came.",
                    "There were two sides. {name} sat in the middle.",
                    "Good fences were not the point.",
                ],
            },
        ];
        &T[self as usize]
    }
}

/// How much of a crop, a cure or a tune one person can be responsible for: no realm gets more from its famous than
/// this many of them at a time. `folk.gd` and the help panel say the number in words.
pub const FAMOUS_AT_WORK: usize = 6;
/// Living people a realm keeps a fuller record of, and stones it keeps in order.
pub const FAMOUS_MOST: usize = 14;
pub const STONES_MOST: usize = 18;
/// People whose lives a realm follows.
pub const PINS_MOST: usize = 5;

impl Nature {
    pub const fn desc(self) -> &'static str {
        const T: &[&str; Nature::COUNT] = &[
            "Whistles before breakfast. Has been asked not to.",
            "Expects rain, and is quietly pleased when it comes.",
            "Has never lost an argument, only opponents.",
            "Knows what you had for supper, and who with.",
            "Can be told something three times and hear it once.",
            "Unpicks old jumpers and saves the string.",
            "Has a good side, and will wait until you find it.",
            "Carries spiders outside and wishes them well.",
            "Is lovely, once you have apologised.",
            "Has taken the clock apart. Twice.",
            "Says very little, and thinks about it afterwards.",
            "Can be heard in the next valley, whispering.",
            "Once waited for a kettle and enjoyed it.",
            "Has a scar for every good idea.",
            "Straightens other people's pictures.",
            "Has just eaten, and could eat.",
        ];
        T[self as usize]
    }
}

/// Fills the places of a line. Names nobody has given are left as they are, which tests look for.
pub fn fill(line: &str, with: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(line.len() + 24);
    let mut rest = line;
    while let Some(i) = rest.find('{') {
        let (before, from) = rest.split_at(i);
        out.push_str(before);
        let Some(end) = from.find('}') else {
            rest = from;
            break;
        };
        let key = &from[1..end];
        match with.iter().find(|w| w.0 == key) {
            Some(w) => out.push_str(w.1),
            None => out.push_str(&from[..=end]),
        }
        rest = &from[end + 1..];
    }
    out.push_str(rest);
    out
}

/// Places of worship, for those who speak at their doors.
pub const fn is_holy(k: BuildingKind) -> bool {
    matches!(
        k,
        BuildingKind::Shrine | BuildingKind::Temple | BuildingKind::GrandCathedral
    )
}

#[cfg(test)]
mod tests;
