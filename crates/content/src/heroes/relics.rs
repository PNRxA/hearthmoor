//! Relics: there is one of each in the world. Whoever has it can have a hero carry it, put it on display, or give it away.

use super::{Craft as C, Gift};
use crate::{Effect, Effect as E};

kinds! {
    /// Where a hero carries something. One relic each.
    Slot in "where a relic is worn" {
        Hand = "hand", "In the Hand";
        Worn = "worn", "Worn";
        Charm = "charm", "Around the Neck";
    }
}

kinds! {
    Relic in "relic" {
        LowTideLantern = "low_tide_lantern", "Lantern of Low Tide";
        BorrowedSword = "borrowed_sword", "The Borrowed Sword";
        MapmakersThumb = "mapmakers_thumb", "The Mapmaker's Thumb";
        MothCloak = "moth_cloak", "Cloak of Many Moths";
        TonguelessBell = "tongueless_bell", "Bell Without a Tongue";
        SaintsLadle = "saints_ladle", "The Saint's Ladle";
        NinthKey = "ninth_key", "The Ninth Key";
        GiantsButton = "giants_button", "The Giant's Button";
        WidowsCompass = "widows_compass", "The Widow's Compass";
        CoatOfOldRain = "coat_of_old_rain", "Coat of Old Rain";
        BookOfMargins = "book_of_margins", "The Book of Margins";
        TinCrown = "tin_crown", "The Crown of Tin";
        FrostNeedle = "frost_needle", "The Frost Needle";
        WhaleWhistle = "whale_whistle", "The Whale Whistle";
        SmithsGlove = "smiths_glove", "The Smith's Left Glove";
        DrownedDice = "drowned_dice", "Dice of the Drowned";
        ShepherdsHorn = "shepherds_horn", "The Shepherd's Horn";
        SleepingMask = "sleeping_mask", "The Sleeping Mask";
        LongRoadBoots = "long_road_boots", "Boots of the Long Road";
        StarInAJar = "star_in_a_jar", "Star in a Jar";
        FirstEmber = "first_ember", "Ember of the First Fire";
    }
}

pub struct RelicDef {
    pub slot: Slot,
    pub desc: &'static str,
    /// What it does for whoever carries it, in plain words, and as rules.
    pub gain: &'static str,
    pub gifts: &'static [Gift],
    /// What it does for the realm on display.
    pub shown: &'static [Effect],
}

const fn relic(
    slot: Slot,
    desc: &'static str,
    gain: &'static str,
    gifts: &'static [Gift],
    shown: &'static [Effect],
) -> RelicDef {
    RelicDef {
        slot,
        desc,
        gain,
        gifts,
        shown,
    }
}

impl Relic {
    pub const fn def(self) -> &'static RelicDef {
        use Slot::*;
        const T: &[RelicDef; Relic::COUNT] = &[
            relic(
                Hand,
                "It only burns when the sea is out. It is lit at the moment.",
                "+1 wilds, +1 lore",
                &[Gift::Craft(C::Wilds, 1), Gift::Craft(C::Lore, 1)],
                &[E::FoodOutput(0.02)],
            ),
            relic(
                Hand,
                "Lent to a hero for one afternoon, some eight hundred years ago. There is a polite note tied to the hilt.",
                "+2 might",
                &[Gift::Craft(C::Might, 2)],
                &[E::UnitAttack(0.02)],
            ),
            relic(
                Charm,
                "Points to wherever the map was wrong. It is a wooden thumb, thank goodness.",
                "Their party travels 15% faster",
                &[Gift::Swift(0.15)],
                &[E::Vision(1.0)],
            ),
            relic(
                Worn,
                "Dusty, grey and very quiet. In the dark it is mostly not there.",
                "+2 guile",
                &[Gift::Craft(C::Guile, 2)],
                &[E::Culture(0.02)],
            ),
            relic(
                Charm,
                "Makes no sound when it is rung. Everybody turns round all the same.",
                "+2 heart",
                &[Gift::Craft(C::Heart, 2)],
                &[E::Happiness(1.0)],
            ),
            relic(
                Hand,
                "The soup lasts one bowl longer than it should. Nobody has ever caught it at it.",
                "Their party needs 20% less food and gold to set out",
                &[Gift::Thrift(0.20)],
                &[E::FoodOutput(0.02)],
            ),
            relic(
                Charm,
                "The other eight open doors.",
                "+1 guile, +1 lore",
                &[Gift::Craft(C::Guile, 1), Gift::Craft(C::Lore, 1)],
                &[E::Storage(0.04)],
            ),
            relic(
                Charm,
                "The size of a cartwheel, with four holes. Somebody has been looking for it.",
                "+1 might, +1 heart",
                &[Gift::Craft(C::Might, 1), Gift::Craft(C::Heart, 1)],
                &[E::BuildSpeed(0.03)],
            ),
            relic(
                Charm,
                "Does not point north. Points to the way home, and trembles a little.",
                "+2 wilds",
                &[Gift::Craft(C::Wilds, 2)],
                &[E::TradeIncome(0.03)],
            ),
            relic(
                Worn,
                "It has been raining inside it since before there were coats. The outside is dry.",
                "+1 wilds, and is on their feet again in half the time",
                &[Gift::Craft(C::Wilds, 1), Gift::Tough],
                &[E::Health(1.0)],
            ),
            relic(
                Hand,
                "The book itself is dull. Eleven centuries of readers have written what they thought of it.",
                "+2 lore",
                &[Gift::Craft(C::Lore, 2)],
                &[E::Knowledge(0.02)],
            ),
            relic(
                Worn,
                "Belonged to a king of one valley and forty sheep. It was a good reign.",
                "+1 heart, +1 guile",
                &[Gift::Craft(C::Heart, 1), Gift::Craft(C::Guile, 1)],
                &[E::Happiness(1.0)],
            ),
            relic(
                Hand,
                "Cold to the touch. What it has sewn stays sewn, cloth or otherwise.",
                "25% of the wounds in their party do not happen",
                &[Gift::Nurse(0.25)],
                &[E::Health(1.0)],
            ),
            relic(
                Charm,
                "Blow it by the sea and wait. Then stand back from the edge.",
                "+1 heart, +1 wilds",
                &[Gift::Craft(C::Heart, 1), Gift::Craft(C::Wilds, 1)],
                &[E::FoodOutput(0.02)],
            ),
            relic(
                Worn,
                "Nobody knows what became of the right one. The left one still does half the work by itself.",
                "+1 might, +1 lore",
                &[Gift::Craft(C::Might, 1), Gift::Craft(C::Lore, 1)],
                &[E::IndustryOutput(0.02)],
            ),
            relic(
                Charm,
                "They always come up seven. That was the trouble.",
                "Their party brings home 15% more gold and goods",
                &[Gift::Haul(0.15)],
                &[E::GoldIncome(0.02)],
            ),
            relic(
                Hand,
                "Calls everybody in. Sheep first, then the rest.",
                "+1 heart, and the squad they lead moves 8% faster",
                &[
                    Gift::Craft(C::Heart, 1),
                    Gift::Squad {
                        attack: 0.0,
                        hp: 0.0,
                        speed: 0.08,
                    },
                ],
                &[E::PopGrowth(0.03)],
            ),
            relic(
                Worn,
                "Whoever wears it looks asleep. It has started many interesting conversations.",
                "+1 guile, +1 heart",
                &[Gift::Craft(C::Guile, 1), Gift::Craft(C::Heart, 1)],
                &[E::Culture(0.02)],
            ),
            relic(
                Worn,
                "They have been further than anybody who ever wore them, and would like to go again.",
                "Their party travels 20% faster",
                &[Gift::Swift(0.20)],
                &[E::UnitSpeed(0.03)],
            ),
            relic(
                Hand,
                "It fell into a jam jar in somebody's garden, and seems quite content.",
                "+1 lore, and earns 15% more experience",
                &[Gift::Craft(C::Lore, 1), Gift::Keen(0.15)],
                &[E::Knowledge(0.02)],
            ),
            relic(
                Charm,
                "The fire that every hearth was lit from. It is warm in the hand, and does not burn.",
                "+1 to every craft",
                &[Gift::Crafts(1)],
                &[E::Happiness(3.0), E::Culture(0.03)],
            ),
        ];
        &T[self as usize]
    }

    /// Lies in some ruin until somebody finds it. The ember is only to be had at the first fire.
    pub fn hidden(self) -> bool {
        self != Relic::FirstEmber
    }
}

/// What a relic is worth in gold, to those who have to put a price on it.
pub const RELIC_WORTH: f32 = 220.0;
