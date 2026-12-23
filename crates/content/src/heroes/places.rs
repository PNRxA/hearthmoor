//! Where expeditions go: places on the map, two ways off its edge, and the first fire.

use super::Craft as C;
use super::Scene;

kinds! {
    Quest in "expedition" {
        FallenHall = "fallen_hall", "Fallen Hall";
        DeepCave = "deep_cave", "Deep Cave";
        Wreck = "wreck", "Stranded Wreck";
        HillShrine = "hill_shrine", "Forgotten Shrine";
        OldTower = "old_tower", "Leaning Tower";
        Barrow = "barrow", "Quiet Barrow";
        FarIsles = "far_isles", "Beyond the Horizon";
        LongRoad = "long_road", "The Road Off the Map";
        FirstFire = "first_fire", "The First Fire";
    }
}

pub struct QuestDef {
    pub desc: &'static str,
    /// The crafts that count for most there.
    pub crafts: [C; 2],
    /// What happens there, in order. Places on the map have something on the way first.
    pub scenes: &'static [Scene],
    /// Told to those who know the land around, when it turns up.
    pub rumour: &'static str,
    /// Told when it is no longer worth the walk.
    pub fades: &'static str,
}

impl Quest {
    /// Those that lie on the map.
    pub const PLACES: &'static [Quest] = &[
        Quest::FallenHall,
        Quest::DeepCave,
        Quest::Wreck,
        Quest::HillShrine,
        Quest::OldTower,
        Quest::Barrow,
    ];

    pub const fn on_map(self) -> bool {
        !matches!(self, Quest::FarIsles | Quest::LongRoad | Quest::FirstFire)
    }

    pub const fn def(self) -> &'static QuestDef {
        const T: &[QuestDef; Quest::COUNT] = &[
            QuestDef {
                desc: "Four walls, half a roof, and a draught that sounds like somebody clearing their throat.",
                crafts: [C::Lore, C::Might],
                scenes: &[Scene::HallOfEchoes, Scene::TableStillLaid],
                rumour: "A shepherd has found an old hall where last week there was only bramble.",
                fades: "What was left of the fallen hall has fallen the rest of the way.",
            },
            QuestDef {
                desc: "Cold air comes out of it, and goes back in.",
                crafts: [C::Might, C::Wilds],
                scenes: &[Scene::NarrowPlace, Scene::SomethingBreathing],
                rumour: "A landslip has opened a cave. The goats will not go near it.",
                fades: "Another landslip has closed the cave again. The goats are back.",
            },
            QuestDef {
                desc: "It came in on a tide that nobody saw, with its lamps still hanging.",
                crafts: [C::Wilds, C::Guile],
                scenes: &[Scene::SlantingDeck, Scene::CaptainsCabin],
                rumour: "Fishermen speak of a wreck on the shore, and of not going aboard it.",
                fades: "The sea has come back for the wreck.",
            },
            QuestDef {
                desc: "Somebody still sweeps the steps. Nobody has seen who.",
                crafts: [C::Heart, C::Lore],
                scenes: &[Scene::HundredSteps, Scene::TheKeeper],
                rumour: "Pilgrims have been asking the way to a shrine that is on no map.",
                fades: "The path to the forgotten shrine has been forgotten as well.",
            },
            QuestDef {
                desc: "Leans a little more each time one looks, and stops when one stares.",
                crafts: [C::Guile, C::Might],
                scenes: &[Scene::WrongStairs, Scene::RoomAtTheTop],
                rumour: "There was a light in the old tower last night. There are no floors in the old tower.",
                fades: "The leaning tower has finished leaning.",
            },
            QuestDef {
                desc: "A round green hill with a door in it, which is one door more than most hills.",
                crafts: [C::Lore, C::Heart],
                scenes: &[Scene::DoorWithNoHandle, Scene::GuestOfHonour],
                rumour: "Sheep have grazed a hill down to its door. The door is shut.",
                fades: "The grass has grown back over the barrow, and good luck to it.",
            },
            QuestDef {
                desc: "Out past the last buoy, where the charts have been left blank out of politeness.",
                crafts: [C::Wilds, C::Heart],
                scenes: &[Scene::NothingInAnyDirection, Scene::IslandThatMoved, Scene::GlassBeach],
                rumour: "A bottle has washed ashore with a letter in it, and a stamp nobody knows.",
                fades: "The wind has turned.",
            },
            QuestDef {
                desc: "The road goes on. It is only the map that stops.",
                crafts: [C::Heart, C::Guile],
                scenes: &[Scene::LastMilestone, Scene::WalkingMarket, Scene::CityOfDoors],
                rumour: "A pedlar has come from beyond the edge of the map, and was surprised to hear that it has one.",
                fades: "The pass is shut.",
            },
            QuestDef {
                desc: "Every hearth was lit from another. Somewhere there is the one that was not.",
                crafts: [C::Heart, C::Lore],
                scenes: &[
                    Scene::GreyCountry,
                    Scene::BridgeOfSmoke,
                    Scene::ThoseWhoWentBefore,
                    Scene::TheFirstFire,
                ],
                rumour: "Five pieces of an old map fit together, and there is a road on it that goes all the way.",
                fades: "The road has gone grey again.",
            },
        ];
        &T[self as usize]
    }
}
