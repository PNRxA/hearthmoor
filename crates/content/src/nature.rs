//! What the land does by itself: weather that means business, woods that come and go, and beasts with names.

use crate::{Amount, BuildingKind, Effect, Effect as E, Resource::*, Season};

kinds! {
    /// How much the wild makes of itself.
    Wildness in "wildness" {
        Gentle = "gentle", "Gentle";
        Normal = "normal", "Normal";
        Harsh = "harsh", "Harsh";
    }
}

impl Wildness {
    pub const fn desc(self) -> &'static str {
        match self {
            Wildness::Gentle => "Floods apologise, wolves keep their distance, and woods grow back in no time.",
            Wildness::Normal => "A flood here, a fire there, always with a warning. Something good is left behind.",
            Wildness::Harsh => "Trouble comes sooner, stays longer and brings its friends. Build levees.",
        }
    }
    /// Multiplies the quiet time between two dangers.
    pub const fn rest(self) -> f32 {
        match self {
            Wildness::Gentle => 1.6,
            Wildness::Normal => 1.0,
            Wildness::Harsh => 0.65,
        }
    }
    /// Multiplies what a danger does.
    pub const fn bite(self) -> f32 {
        match self {
            Wildness::Gentle => 0.6,
            Wildness::Normal => 1.0,
            Wildness::Harsh => 1.45,
        }
    }
    /// Multiplies how long woods take to grow back.
    pub const fn regrowth(self) -> f32 {
        match self {
            Wildness::Gentle => 0.7,
            Wildness::Normal => 1.0,
            Wildness::Harsh => 1.35,
        }
    }
}

kinds! {
    /// What lies on top of a tile for a while.
    Cover in "cover on the ground" {
        None = "none", "Nothing";
        Flood = "flood", "Floodwater";
        Silt = "silt", "River Silt";
        Fire = "fire", "Fire";
        Ash = "ash", "Ash";
    }
}

impl Cover {
    /// How much slower everyone crosses it, roads included.
    pub const fn drag(self) -> f32 {
        match self {
            Cover::Flood => 2.2,
            Cover::Fire => 4.0,
            _ => 1.0,
        }
    }
    /// What it does for whatever is sown there.
    pub const fn fertility(self) -> f32 {
        match self {
            Cover::Silt => 1.3,
            Cover::Ash => 1.15,
            _ => 1.0,
        }
    }
    pub const fn desc(self) -> &'static str {
        match self {
            Cover::None => "",
            Cover::Flood => "The river has come to visit. Everyone wades, and nothing here works until it goes home.",
            Cover::Silt => "Left behind by a flood. Farms on it yield 30% more.",
            Cover::Fire => "Best walked around.",
            Cover::Ash => "Cold now, and good for the soil. Farms on it yield 15% more.",
        }
    }
}

kinds! {
    /// The moods of the land.
    Hazard in "danger" {
        Flood = "flood", "Flood";
        Drought = "drought", "Drought";
        Wildfire = "wildfire", "Wildfire";
        Blizzard = "blizzard", "Blizzard";
        Gale = "gale", "Great Storm";
        Locusts = "locusts", "Locusts";
        Quake = "quake", "Earthquake";
    }
}

pub struct HazardDef {
    /// For a tooltip.
    pub desc: &'static str,
    /// The sign that it is coming, and the news that it is here.
    pub omen: &'static str,
    pub news: &'static str,
    /// When it is over, and what it leaves.
    pub after: &'static str,
    /// What can still be done about it.
    pub advice: &'static [&'static str],
    /// Buildings that help against it.
    pub helps: &'static [BuildingKind],
    pub seasons: &'static [Season],
    /// Seconds of warning, and how long it stays.
    pub warning: u32,
    pub lasts: u32,
    /// In tiles.
    pub radius: f32,
    /// What it takes to send a neighbour help, before it is scaled to the age.
    pub aid: &'static [Amount],
}

impl Hazard {
    pub const fn def(self) -> &'static HazardDef {
        use Season::*;
        const T: &[HazardDef; Hazard::COUNT] = &[
            HazardDef {
                desc: "The river leaves its bed. Buildings in the water stand still and take some harm, and cellars get wet.",
                omen: "The river is brown and talking to itself. It will be over its banks within the day.",
                news: "The river is out of its bed and in everybody else's.",
                after: "The water has gone home and left its best mud behind. Farms on the silt will thrive.",
                advice: &[
                    "A levee keeps the water off everything within four tiles.",
                    "Beavers upstream take the edge off a flood.",
                    "Storehouses away from the bank lose nothing.",
                ],
                helps: &[BuildingKind::Levee],
                seasons: &[Spring, Autumn],
                warning: 80,
                lasts: 90,
                radius: 15.0,
                aid: &[(Wood, 50.0), (Food, 50.0)],
            },
            HazardDef {
                desc: "No rain, low wells and farms that crackle. Woods burn easily while it lasts.",
                omen: "The swallows fly high, the wells sit low, and the old people say it will not rain.",
                news: "The ground has cracked. The wells give mud, and then an echo.",
                after: "Rain at last. The dry riverbed has given up a chest that somebody lost in it long ago.",
                advice: &[
                    "A cistern waters every farm and pasture within twelve tiles.",
                    "Fill the stores with food before the fields go brown.",
                    "Hunters, foragers and fisheries do not mind.",
                ],
                helps: &[BuildingKind::Cistern],
                seasons: &[Summer],
                warning: 90,
                lasts: 150,
                radius: 24.0,
                aid: &[(Food, 90.0)],
            },
            HazardDef {
                desc: "It runs through woods with the wind, and thatch is only wood that has been combed.",
                omen: "The woods are dry as biscuit, and somebody has smelled smoke.",
                news: "The woods are burning.",
                after: "The fire is out. Under the ash it is already green, and berries like it there.",
                advice: &[
                    "A fire watch protects everything within twelve tiles.",
                    "Fire does not cross roads, fields or bare ground easily.",
                    "Rain helps. It cannot be ordered.",
                ],
                helps: &[BuildingKind::FireWatch],
                seasons: &[Summer, Autumn],
                warning: 60,
                lasts: 110,
                radius: 18.0,
                aid: &[(Wood, 60.0), (Gold, 30.0)],
            },
            HazardDef {
                desc: "Roads vanish, everybody crawls, and hearths eat firewood by the armful.",
                omen: "The sky in the north has gone the colour of slate, and the geese left yesterday.",
                news: "Snow to the windowsills, and still coming down sideways.",
                after: "The snow has stopped. By now everyone knows everyone's stories, and some of them are good.",
                advice: &[
                    "Hearths burn a third of a log per citizen each minute while it lasts. Fill the wood stores.",
                    "Bring caravans and squads home before the roads go.",
                    "Without firewood people fall ill. They also sing less.",
                ],
                helps: &[BuildingKind::Storehouse, BuildingKind::ForesterLodge],
                seasons: &[Winter],
                warning: 75,
                lasts: 100,
                radius: 28.0,
                aid: &[(Wood, 90.0)],
            },
            HazardDef {
                desc: "Docks and fisheries shut, and ships on the open sea are knocked about.",
                omen: "The gulls have come inland and will not say why. A great storm is on its way.",
                news: "The sea is standing up. Every harbour is shut.",
                after: "The storm has blown out. The beach is covered in timber, and somebody's cargo.",
                advice: &[
                    "Ships are safe beside a dock or a shipyard.",
                    "Docks and fisheries open again as soon as it is over.",
                    "Walk the beach afterwards. Something always washes up.",
                ],
                helps: &[BuildingKind::Dock, BuildingKind::Shipyard],
                seasons: &[Spring, Autumn, Winter],
                warning: 60,
                lasts: 80,
                radius: 24.0,
                aid: &[(Wood, 60.0), (Planks, 15.0)],
            },
            HazardDef {
                desc: "A cloud that eats. Farms and pastures in its way give little until it moves on.",
                omen: "There is a cloud on the horizon, and it is chewing.",
                news: "The locusts have sat down to dinner.",
                after: "The locusts have left. The geese are too fat to walk, and the fields have been thoroughly manured.",
                advice: &[
                    "Woods beside a farm are full of birds, and birds eat locusts. Six trees within five tiles will do.",
                    "With a storehouse in the swarm's path, what is on the shelves is out of reach.",
                    "Hunters, foragers and fisheries do not mind.",
                ],
                helps: &[BuildingKind::ForesterLodge, BuildingKind::Storehouse],
                seasons: &[Summer, Autumn],
                warning: 75,
                lasts: 80,
                radius: 18.0,
                aid: &[(Food, 90.0)],
            },
            HazardDef {
                desc: "Rare, and only near the hills. Cracks walls, and now and then opens a vein nobody knew of.",
                omen: "The wells have gone cloudy and every dog in the hills is facing the same way.",
                news: "The hills have shrugged.",
                after: "The hills lie still again. Where the slope came down, something glitters.",
                advice: &[
                    "Buildings in good repair stand firm. Mend what is cracked now.",
                    "Wooded slopes stay where they are.",
                    "Nothing falls down that was standing up properly.",
                ],
                helps: &[BuildingKind::ForesterLodge],
                seasons: &[Spring, Summer, Autumn, Winter],
                warning: 60,
                lasts: 12,
                radius: 13.0,
                aid: &[(Stone, 60.0), (Wood, 40.0)],
            },
        ];
        &T[self as usize]
    }
}

/// Tiles around a levee, a cistern and a fire watch that they protect.
pub const LEVEE_REACH: f32 = 4.5;
pub const CISTERN_REACH: f32 = 12.0;
pub const WATCH_REACH: f32 = 12.0;
/// Help is welcome for this long after the worst is over.
pub const AFTERMATH_SECS: u32 = 150;
/// Firewood burnt in a blizzard, per citizen and minute.
pub const HEARTH_WOOD: f32 = 0.33;

kinds! {
    /// What the wild is doing to a building just now.
    Trouble in "trouble of a building" {
        Flooded = "flooded", "Under water";
        Parched = "parched", "Parched";
        Swarmed = "swarmed", "Being eaten";
        SnowedIn = "snowed_in", "Snowed in";
        StormTossed = "storm_tossed", "Shut by the storm";
        Wolves = "wolves", "Wolves about";
        Bears = "bears", "A bear nearby";
    }
}

impl Trouble {
    pub const fn desc(self) -> &'static str {
        match self {
            Trouble::Flooded => "Nothing much gets done until the water leaves. A levee would have kept it out.",
            Trouble::Parched => "The ground is cracked. A cistern within twelve tiles would help.",
            Trouble::Swarmed => "Locusts. Trees nearby bring birds, and birds bring justice.",
            Trouble::SnowedIn => "People have to dig their way to work.",
            Trouble::StormTossed => "Nobody puts out in this.",
            Trouble::Wolves => {
                "The shepherds stay in. Soldiers, a watchtower or a hunting lodge nearby keep wolves away."
            }
            Trouble::Bears => "Work goes on, quietly, and in pairs. A hunting lodge nearby settles it.",
        }
    }
}

kinds! {
    /// Beasts that live in herds, packs and families.
    Beast in "beast" {
        Deer = "deer", "Deer";
        Boar = "boar", "Wild Boar";
        Wolves = "wolves", "Wolf Pack";
        Bears = "bears", "Bears";
        Beavers = "beavers", "Beavers";
    }
}

pub struct BeastDef {
    pub desc: &'static str,
    /// Heads in a full herd.
    pub herd: u8,
    /// Tiles per second.
    pub speed: f32,
    /// What hunters count it as. 0 is not hunted for the pot.
    pub game: f32,
}

impl Beast {
    pub const fn def(self) -> &'static BeastDef {
        const T: &[BeastDef; Beast::COUNT] = &[
            BeastDef {
                desc: "Graze in the open, and take to the woods in winter. A hunting lodge lives off them.",
                herd: 8,
                speed: 0.55,
                game: 1.0,
            },
            BeastDef {
                desc: "Root about under the trees in a very bad mood. Good eating.",
                herd: 5,
                speed: 0.4,
                game: 1.4,
            },
            BeastDef {
                desc: "Keep to themselves, except in a hard winter. Soldiers, towers and hunters keep them off.",
                herd: 6,
                speed: 0.7,
                game: 0.0,
            },
            BeastDef {
                desc: "Live in the deep woods and dislike being chopped around.",
                herd: 2,
                speed: 0.3,
                game: 0.0,
            },
            BeastDef {
                desc: "Dam the streams, which tames the floods downriver. They do not send a bill.",
                herd: 4,
                speed: 0.25,
                game: 0.0,
            },
        ];
        &T[self as usize]
    }
}

kinds! {
    /// Beasts of which there is only one. Each has a name, a trail and an opinion of you.
    Legend in "legendary beast" {
        LanternStag = "lantern_stag", "The Lantern Stag";
        GrandmotherMoss = "grandmother_moss", "Grandmother Moss";
        PaleWinter = "pale_winter", "Pale Winter";
        TheAlderman = "the_alderman", "The Alderman";
        AuntieFathom = "auntie_fathom", "Auntie Fathom";
    }
}

kinds! {
    /// What became of a legendary beast.
    LegendFate in "fate of a legendary beast" {
        Wild = "wild", "At large";
        Hunted = "hunted", "Hunted";
        Tamed = "tamed", "Tamed";
        Spared = "spared", "Left in peace";
    }
}

/// Sightings it takes before a beast can be found.
pub const SIGHTINGS: u8 = 3;

pub struct LegendDef {
    pub desc: &'static str,
    /// What people report the first time and the second.
    pub sightings: [&'static str; 2],
    /// What its fate does for a realm, for good.
    pub hunted: &'static [Effect],
    pub tamed: &'static [Effect],
    pub spared: &'static [Effect],
}

impl Legend {
    pub const fn effects(self, fate: LegendFate) -> &'static [Effect] {
        match fate {
            LegendFate::Wild => &[],
            LegendFate::Hunted => self.def().hunted,
            LegendFate::Tamed => self.def().tamed,
            LegendFate::Spared => self.def().spared,
        }
    }
    pub const fn def(self) -> &'static LegendDef {
        const T: &[LegendDef; Legend::COUNT] = &[
            LegendDef {
                desc: "A white stag with small lights in his antlers. Nobody has ever seen anyone light them.",
                sightings: [
                    "Charcoal burners swear they saw a white stag at dusk, with candles in his antlers.",
                    "The hoofprints of the white stag have been found again, and they glow a little.",
                ],
                hunted: &[E::UnitAttack(0.05), E::Happiness(-2.0)],
                tamed: &[E::Happiness(4.0)],
                spared: &[E::Culture(0.08)],
            },
            LegendDef {
                desc: "A bear so old that a birch grows on her back. The birds in it have been born there.",
                sightings: [
                    "A woodcutter says a birch tree got up and walked away. She has not been drinking, she adds.",
                    "The walking birch was seen again. There is a bear underneath it.",
                ],
                hunted: &[E::UnitHp(0.05), E::GatherOutput(-0.02)],
                tamed: &[E::GatherOutput(0.06)],
                spared: &[E::Health(5.0)],
            },
            LegendDef {
                desc: "A wolf the colour of snow, as tall as a pony. Other wolves do as they are told when she is near.",
                sightings: [
                    "Shepherds report a white wolf as tall as a pony. She counted the sheep and left.",
                    "The white wolf again, on the ridge, looking down at the lights of the town.",
                ],
                hunted: &[E::UnitAttack(0.04), E::Vision(1.0)],
                tamed: &[E::UnitSpeed(0.06)],
                spared: &[E::Prepared(0.15)],
            },
            LegendDef {
                desc: "A boar the size of a cottage. He walks through hedges as if they had been passed without his consent.",
                sightings: [
                    "Something has walked straight through three hedges and an orchard. The hole is the size of a cottage.",
                    "The great boar has been seen asleep across the road. The road went around him.",
                ],
                hunted: &[E::FoodOutput(0.04)],
                tamed: &[E::BuildSpeed(0.10)],
                spared: &[E::FoodOutput(0.05)],
            },
            LegendDef {
                desc: "A white whale with barnacles like a string of pearls. She hums, and ships' cats hum back.",
                sightings: [
                    "Fishermen heard an island humming. When they rowed closer it winked and went under.",
                    "The white whale has been seen off the coast, wearing what looks like pearls.",
                ],
                hunted: &[E::GoldIncome(0.04)],
                tamed: &[E::TradeIncome(0.12)],
                spared: &[E::FoodOutput(0.03), E::Happiness(2.0)],
            },
        ];
        &T[self as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_season_has_something_and_every_danger_gives_warning() {
        for s in Season::ALL {
            assert!(Hazard::ALL.iter().any(|h| h.def().seasons.contains(s)), "{s:?}");
        }
        for h in Hazard::ALL {
            let d = h.def();
            assert!(d.warning >= 60 && !d.advice.is_empty() && !d.helps.is_empty(), "{h:?}");
            assert!(!d.aid.is_empty() && d.radius > 5.0);
            assert!([d.omen, d.news, d.after].iter().all(|l| l.ends_with('.')));
        }
    }

    #[test]
    fn each_fate_of_a_legend_lasts() {
        for l in Legend::ALL {
            for f in LegendFate::ALL.iter().filter(|f| **f != LegendFate::Wild) {
                assert!(!l.effects(*f).is_empty(), "{l:?} {f:?}");
            }
            assert!(l.def().tamed.iter().chain(l.def().spared).all(|e| e.is_good()));
        }
    }
}
