//! What happens to a party: short scenes with a decision each. Whoever is best at what is asked does it, and is `{name}`
//! in the lines; the rest of the party helps. Every party has a donkey.

use super::{Craft as C, Kit as K};

/// What an ending brings. Amounts are for the first age and the nearest places; see `heroes` in the simulation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Find {
    Gold(f32),
    Food(f32),
    /// Something the realm could use, by its age.
    Goods(f32),
    Knowledge(f32),
    Culture(f32),
    /// The chance of a relic.
    Relic(f32),
    /// A piece of the old map, if the place is remote enough to have one.
    MapPiece,
    /// Word of another place worth a visit.
    Rumour,
    /// Whoever tried it is hurt.
    Wound,
    /// Seconds lost.
    Delay(f32),
}

pub struct Ending {
    pub text: &'static str,
    pub finds: &'static [Find],
}

pub struct Choice {
    pub label: &'static str,
    /// None needs no luck: it always ends in `win`.
    pub craft: Option<C>,
    /// Compared with the craft of the party.
    pub hard: u8,
    pub kit: Option<K>,
    /// Can cost the life of somebody who is already hurt.
    pub deadly: bool,
    pub win: Ending,
    pub lose: Ending,
}

const fn end(text: &'static str, finds: &'static [Find]) -> Ending {
    Ending { text, finds }
}

const fn try_it(label: &'static str, craft: C, hard: u8, kit: Option<K>, win: Ending, lose: Ending) -> Choice {
    Choice {
        label,
        craft: Some(craft),
        hard,
        kit,
        deadly: false,
        win,
        lose,
    }
}

/// Like `try_it`, and it can end badly.
const fn dare(label: &'static str, craft: C, hard: u8, kit: Option<K>, win: Ending, lose: Ending) -> Choice {
    Choice {
        label,
        craft: Some(craft),
        hard,
        kit,
        deadly: true,
        win,
        lose,
    }
}

/// The careful way, which every scene ends its list with.
const fn careful(label: &'static str, text: &'static str, finds: &'static [Find]) -> Choice {
    Choice {
        label,
        craft: None,
        hard: 0,
        kit: None,
        deadly: false,
        win: end(text, finds),
        lose: end("", &[]),
    }
}

pub struct SceneDef {
    pub text: &'static str,
    pub choices: [Choice; 3],
}

kinds! {
    Scene in "scene on the road" {
        // On the way to a place on the map.
        RiverInFlood = "river_in_flood", "The River Is Up";
        TollBridge = "toll_bridge", "A Bridge and Its Keeper";
        FogOnTheMoor = "fog_on_the_moor", "Fog on the Moor";
        StrangersFire = "strangers_fire", "A Fire With Nobody at It";
        CartInTheDitch = "cart_in_the_ditch", "A Cart in the Ditch";
        WolvesAtDusk = "wolves_at_dusk", "Eyes at Dusk";
        // Two for each kind of place.
        HallOfEchoes = "hall_of_echoes", "The Hall of Echoes";
        TableStillLaid = "table_still_laid", "The Table Is Still Laid";
        NarrowPlace = "narrow_place", "The Narrow Place";
        SomethingBreathing = "something_breathing", "Something Is Breathing";
        SlantingDeck = "slanting_deck", "The Slanting Deck";
        CaptainsCabin = "captains_cabin", "The Captain's Cabin";
        HundredSteps = "hundred_steps", "A Hundred Steps, Swept";
        TheKeeper = "the_keeper", "The Keeper";
        WrongStairs = "wrong_stairs", "Stairs, Mostly";
        RoomAtTheTop = "room_at_the_top", "The Room at the Top";
        DoorWithNoHandle = "door_with_no_handle", "A Door With No Handle";
        GuestOfHonour = "guest_of_honour", "The Guest of Honour";
        // By sea.
        NothingInAnyDirection = "nothing_in_any_direction", "Nothing in Any Direction";
        IslandThatMoved = "island_that_moved", "The Island That Moved";
        GlassBeach = "glass_beach", "The Beach of Glass";
        // By land.
        LastMilestone = "last_milestone", "The Last Milestone";
        WalkingMarket = "walking_market", "The Walking Market";
        CityOfDoors = "city_of_doors", "The City of Doors";
        // To the first fire.
        GreyCountry = "grey_country", "The Grey Country";
        BridgeOfSmoke = "bridge_of_smoke", "The Bridge of Smoke";
        ThoseWhoWentBefore = "those_who_went_before", "Those Who Went Before";
        TheFirstFire = "the_first_fire", "The First Fire";
        // Another realm's party at the same place.
        OtherLanterns = "other_lanterns", "Other Lanterns";
    }
}

impl Scene {
    /// One of these happens on the way.
    pub const TRAIL: &'static [Scene] = &[
        Scene::RiverInFlood,
        Scene::TollBridge,
        Scene::FogOnTheMoor,
        Scene::StrangersFire,
        Scene::CartInTheDitch,
        Scene::WolvesAtDusk,
    ];

    pub const fn def(self) -> &'static SceneDef {
        use Find::*;
        const T: &[SceneDef; Scene::COUNT] = &[
            SceneDef {
                text: "The ford is under four feet of brown water and most of a tree. The donkey has sat down.",
                choices: [
                    dare(
                        "Wade across with a line",
                        C::Might,
                        4,
                        Some(K::Ropes),
                        end(
                            "{name} went over with the rope and the rest came after, wet to the neck and very pleased with themselves. There was a chest caught in the roots.",
                            &[Gold(14.0)],
                        ),
                        end(
                            "{name} got over, went under, and got over again. The river kept a boot and gave back a bruise.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Look for a better place upstream",
                        C::Wilds,
                        4,
                        None,
                        end(
                            "{name} followed the deer to where the deer cross. There were blackberries as well.",
                            &[Food(16.0)],
                        ),
                        end(
                            "Every better place turned out to be a worse one. Half a day went by, mostly in reeds.",
                            &[Delay(30.0)],
                        ),
                    ),
                    careful(
                        "Wait for the water to go down",
                        "It went down in its own time. The donkey got up again.",
                        &[Delay(25.0)],
                    ),
                ],
            },
            SceneDef {
                text: "An old bridge, and on it an old man with a stool, a tin and a rule that everybody pays. He seems to have made up the rule.",
                choices: [
                    try_it(
                        "Ask about his day",
                        C::Heart,
                        4,
                        Some(K::Wares),
                        end(
                            "Nobody had asked {name}'s question in eleven years. He told them about his day, and then about a place that is on no map.",
                            &[Rumour],
                        ),
                        end(
                            "He told {name} about his day, and then about the days before it. It was dark when they got across.",
                            &[Delay(25.0)],
                        ),
                    ),
                    try_it(
                        "Show him a very official paper",
                        C::Guile,
                        4,
                        None,
                        end(
                            "{name} held up the laundry list, folded, with a seal on it. He stood up, saluted, and handed over what the bridge owed the crown.",
                            &[Gold(18.0)],
                        ),
                        end(
                            "He could read. He read the laundry list aloud, slowly, and sent them round by the long way.",
                            &[Delay(35.0)],
                        ),
                    ),
                    careful(
                        "Pay the toll and say thank you",
                        "He put the coins in the tin and wished them good weather. They had good weather.",
                        &[],
                    ),
                ],
            },
            SceneDef {
                text: "The fog came down between one step and the next. Somewhere ahead there is a bell, and somewhere behind there is the same bell.",
                choices: [
                    try_it(
                        "Find the way by the ground",
                        C::Wilds,
                        5,
                        Some(K::Lamps),
                        end(
                            "{name} went on hands and knees, tasted the moss, and came out exactly where they had meant to. There was a lost purse in the moss.",
                            &[Gold(16.0)],
                        ),
                        end(
                            "The moss had been lying. They met their own footprints twice, and the second time there were more of them.",
                            &[Delay(35.0)],
                        ),
                    ),
                    try_it(
                        "Sing, and follow the echo",
                        C::Heart,
                        4,
                        None,
                        end(
                            "{name} sang, and somebody in the fog knew the second verse. They walked towards each other's voices, and nobody was there but a good dry road.",
                            &[Culture(12.0)],
                        ),
                        end(
                            "Something joined in, a little flat. They stopped singing and sat very close together until morning.",
                            &[Delay(30.0)],
                        ),
                    ),
                    careful(
                        "Sit down and put the kettle on",
                        "Fog does not like being ignored. It was gone by the second cup.",
                        &[Delay(20.0)],
                    ),
                ],
            },
            SceneDef {
                text: "A small fire, a pot of stew, one spoon. The stew is hot. There are no tracks but their own.",
                choices: [
                    try_it(
                        "Follow what is not there",
                        C::Guile,
                        5,
                        Some(K::Lamps),
                        end(
                            "{name} found where the leaves had been put back too neatly, and under them a box that somebody meant to come back for.",
                            &[Gold(20.0), MapPiece],
                        ),
                        end(
                            "The leaves had been put back neatly over a hole. It was not a deep hole. It was deep enough.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Read the marks on the pot",
                        C::Lore,
                        4,
                        None,
                        end(
                            "They were not marks but a very small letter, all the way round. {name} copied it out, and it made sense by morning.",
                            &[Knowledge(14.0)],
                        ),
                        end(
                            "They were marks. Somebody had burnt the stew before. By now they had burnt it too.",
                            &[],
                        ),
                    ),
                    careful(
                        "Leave a coin and take a bowl each",
                        "It was good stew. In the morning the coin was still there, and the spoon had been washed.",
                        &[Food(8.0)],
                    ),
                ],
            },
            SceneDef {
                text: "A cart lies on its side with one wheel still turning. Its owner is sitting on the bank, telling the horse that it is nobody's fault.",
                choices: [
                    try_it(
                        "Lift it out",
                        C::Might,
                        4,
                        Some(K::Ropes),
                        end(
                            "{name} took one end, and the cart came out as if it had only been waiting to be asked. The owner would not hear of them leaving without a sack.",
                            &[Food(14.0), Gold(8.0)],
                        ),
                        end(
                            "It came out, went over the road, and into the other ditch. {name} was under it for part of the way.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "See to the owner first",
                        C::Heart,
                        4,
                        Some(K::Remedies),
                        end(
                            "It was the arm. {name} set it while asking about the horse. The pedlar drew them a map on the last clean bandage.",
                            &[Rumour],
                        ),
                        end(
                            "The pedlar fainted, the horse bolted, and {name} spent the afternoon catching one and apologising to the other.",
                            &[Delay(30.0)],
                        ),
                    ),
                    careful(
                        "Help unload it, box by box",
                        "It took a while. The cart was righted by everybody at once, and everybody had a boiled egg.",
                        &[Delay(15.0)],
                    ),
                ],
            },
            SceneDef {
                text: "Two eyes at the edge of the firelight, and then eleven. An odd number is always worrying.",
                choices: [
                    dare(
                        "Stand up and be large",
                        C::Might,
                        5,
                        Some(K::Lamps),
                        end(
                            "{name} stood up, and went on standing up. The eyes went away in good order. They left most of a deer.",
                            &[Food(22.0)],
                        ),
                        end(
                            "The wolves had seen large before. {name} kept them off till dawn and has the arm to show for it.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Work out what they want",
                        C::Wilds,
                        5,
                        Some(K::Remedies),
                        end(
                            "They wanted the thorn out. {name} took it out. In the morning they were walked to the next valley, at a polite distance.",
                            &[Culture(10.0), Rumour],
                        ),
                        end(
                            "They wanted the bacon. They got the bacon, and the bag it was in, and it took all night.",
                            &[Delay(25.0)],
                        ),
                    ),
                    careful(
                        "Build the fire up and sit back to back",
                        "Nobody slept, nobody was eaten, and the donkey was very brave.",
                        &[],
                    ),
                ],
            },
            SceneDef {
                text: "Whatever is said in here comes back a little later, and a little different. Somebody has just been asked to wipe their feet.",
                choices: [
                    try_it(
                        "Answer it, politely",
                        C::Lore,
                        5,
                        None,
                        end(
                            "{name} spoke as people did when the hall had a roof. The echo was silent for a while, and then it told them where to look.",
                            &[Knowledge(18.0), Gold(16.0)],
                        ),
                        end(
                            "It was the wrong century. The hall laughed for some time, and a piece of the ceiling joined in.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Shift the fallen beam",
                        C::Might,
                        5,
                        Some(K::Ropes),
                        end(
                            "It moved. Behind it was a cupboard with its door still shut and its shelves still full.",
                            &[Goods(8.0), Gold(12.0)],
                        ),
                        end(
                            "It moved, and so did everything that had been leaning on it. It took until evening to dig out the donkey, who was asleep.",
                            &[Delay(35.0)],
                        ),
                    ),
                    careful(
                        "Wipe your feet and go on in",
                        "The echo said thank you. They all heard it.",
                        &[Gold(6.0)],
                    ),
                ],
            },
            SceneDef {
                text: "Forty places, forty cups, and dust as thick as a cloth. The chair at the head is the only one pushed back.",
                choices: [
                    try_it(
                        "Work out who sat where",
                        C::Lore,
                        6,
                        Some(K::Lamps),
                        end(
                            "{name} read the cups like a page. Whoever had left in a hurry had left something under the seat.",
                            &[Relic(0.55), MapPiece, Knowledge(16.0)],
                        ),
                        end(
                            "It was a riddle and not a seating plan. The floor under the wrong chair gave way as a matter of principle.",
                            &[Wound, Gold(10.0)],
                        ),
                    ),
                    dare(
                        "Take the chair at the head",
                        C::Might,
                        6,
                        None,
                        end(
                            "It did not want to be taken. {name} insisted. There was a treasury under it, which explained a good deal.",
                            &[Gold(46.0), Relic(0.25)],
                        ),
                        end(
                            "Something else had the chair already. {name} was put out by the collar, down all the stairs.",
                            &[Wound],
                        ),
                    ),
                    careful(
                        "Take the spoons and leave the chairs",
                        "Thirty-nine spoons. They counted twice.",
                        &[Gold(16.0)],
                    ),
                ],
            },
            SceneDef {
                text: "The passage is as wide as a person who has not had breakfast. Cold air comes out of it, and then goes back in.",
                choices: [
                    dare(
                        "Breathe out and push through",
                        C::Might,
                        5,
                        Some(K::Ropes),
                        end(
                            "{name} came out on the other side like a cork, into a room full of glitter. Some of it was only wet.",
                            &[Goods(8.0), Gold(16.0)],
                        ),
                        end(
                            "{name} went in as far as the middle, and it took the others an hour and some butter to get them out again.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Watch where the bats go",
                        C::Wilds,
                        5,
                        Some(K::Lamps),
                        end(
                            "The bats use the front door, which is round the back. {name} held it open for the donkey.",
                            &[Gold(14.0), Food(8.0)],
                        ),
                        end(
                            "The bats go everywhere, all at once, and mostly through hair. It was some time before anybody could be spoken to.",
                            &[Delay(30.0)],
                        ),
                    ),
                    careful(
                        "Take the long gallery round",
                        "It was long. It had a small stream in it, and blind white fish that did not mind.",
                        &[Food(10.0), Delay(15.0)],
                    ),
                ],
            },
            SceneDef {
                text: "It is asleep, it is the size of a barn, and it is lying on what they came for.",
                choices: [
                    try_it(
                        "Take it out from underneath",
                        C::Guile,
                        6,
                        None,
                        end(
                            "{name} slid it out a finger's width at a time and slid the kettle in instead. It turned over, and hugged the kettle.",
                            &[Relic(0.55), Gold(18.0), MapPiece],
                        ),
                        end(
                            "It opened one eye. They have all agreed not to say who screamed.",
                            &[Wound],
                        ),
                    ),
                    dare(
                        "Wake it, and have it out",
                        C::Might,
                        7,
                        None,
                        end(
                            "It was a short fight and a long chase, and in the end it moved to a better cave. {name} is unbearable about it.",
                            &[Gold(50.0), Relic(0.30), Culture(14.0)],
                        ),
                        end(
                            "They had it out. {name} was had out furthest, and landed in a tree.",
                            &[Wound],
                        ),
                    ),
                    careful(
                        "Fill your pockets at the edge",
                        "Whatever it was, it snored through all of it.",
                        &[Gold(18.0)],
                    ),
                ],
            },
            SceneDef {
                text: "The whole ship leans, and everything on it that is round has already rolled. The lamps hang straight, which makes it worse.",
                choices: [
                    try_it(
                        "Climb along the rail",
                        C::Wilds,
                        5,
                        Some(K::Ropes),
                        end(
                            "{name} went along it like a cat and let down a net. Most of what came up in it was dry.",
                            &[Goods(9.0), Food(12.0)],
                        ),
                        end(
                            "The rail was mostly paint. The sea was very cold and not very deep.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Find where the smugglers kept it",
                        C::Guile,
                        5,
                        Some(K::Lamps),
                        end(
                            "There is always a second floor under the floor. {name} knocked until it knocked back differently.",
                            &[Gold(28.0)],
                        ),
                        end(
                            "There was a second floor under the floor, and a third, and then the tide. They came back for the donkey at low water.",
                            &[Delay(35.0)],
                        ),
                    ),
                    careful(
                        "Pick over the beach",
                        "Two good barrels, a crate of candles and a hat that fitted.",
                        &[Goods(4.0)],
                    ),
                ],
            },
            SceneDef {
                text: "The log lies open. The last line reads: we have company. The ink is wet, but then so is everything.",
                choices: [
                    try_it(
                        "Read the log from the beginning",
                        C::Lore,
                        6,
                        Some(K::Lamps),
                        end(
                            "The captain had been to places the charts deny. {name} copied out the best of them, and found what had been used as a bookmark.",
                            &[MapPiece, Relic(0.40), Knowledge(18.0)],
                        ),
                        end(
                            "It was a dull voyage until the end of it, and by then the water was at the second shelf.",
                            &[Delay(30.0), Gold(8.0)],
                        ),
                    ),
                    try_it(
                        "Open the locker that says do not",
                        C::Guile,
                        6,
                        None,
                        end(
                            "Three locks, one of them a joke. {name} got the joke. What lay inside had been wrapped in somebody's best shirt.",
                            &[Relic(0.55), Gold(20.0)],
                        ),
                        end(
                            "It was good advice. {name}'s eyebrows are expected back by spring.",
                            &[Wound],
                        ),
                    ),
                    careful(
                        "Take the silver and wish them well",
                        "They wrote a line in the log to say so. It seemed only right.",
                        &[Gold(18.0)],
                    ),
                ],
            },
            SceneDef {
                text: "The steps have been swept this morning. The nearest broom is at least three days' walk away.",
                choices: [
                    try_it(
                        "Sweep the last ten yourselves",
                        C::Heart,
                        5,
                        None,
                        end(
                            "{name} found a branch and began. By the tenth step there were two of them sweeping, and by the top there was a basket of bread and nobody.",
                            &[Food(16.0), Culture(12.0)],
                        ),
                        end(
                            "They were doing it wrong. Nobody said so, but every leaf came back, one at a time, until dark.",
                            &[Delay(30.0)],
                        ),
                    ),
                    try_it(
                        "Read the names on the risers",
                        C::Lore,
                        5,
                        Some(K::Lamps),
                        end(
                            "One name for each step, and a hundred lives between them. {name} read all of them out, and somebody was glad to hear it.",
                            &[Knowledge(20.0), Culture(8.0)],
                        ),
                        end(
                            "The names went on, and so did the steps. {name} turned an ankle somewhere in the seventies.",
                            &[Wound],
                        ),
                    ),
                    careful(
                        "Walk up on the grass",
                        "It was steeper, and it left the steps clean. They think that was noticed.",
                        &[Culture(6.0)],
                    ),
                ],
            },
            SceneDef {
                text: "She is small, very old, and there is a third chair out already. She says that they are late. She says it kindly.",
                choices: [
                    try_it(
                        "Tell her the truth",
                        C::Heart,
                        6,
                        Some(K::Wares),
                        end(
                            "{name} said why they had really come. She nodded for a while, went into the back, and came out with something in a tea towel.",
                            &[Relic(0.60), MapPiece, Culture(12.0)],
                        ),
                        end(
                            "It took {name} until midnight to find out what the truth was. She was very patient. It hurt more than a fall.",
                            &[Delay(40.0), Culture(10.0)],
                        ),
                    ),
                    try_it(
                        "Ask her what she is guarding",
                        C::Lore,
                        6,
                        None,
                        end(
                            "Nobody ever asks, she said, they only ever take. She showed {name} all of it, and then wrote down where the rest is.",
                            &[Rumour, Knowledge(24.0), Relic(0.25)],
                        ),
                        end("The kettle, she said. They talked about the kettle.", &[Culture(6.0)]),
                    ),
                    careful(
                        "Drink the tea and mend the gate",
                        "It was a good gate afterwards. She waved until they were out of sight, and then a little longer.",
                        &[Culture(14.0), Food(6.0)],
                    ),
                ],
            },
            SceneDef {
                text: "The stairs go up the inside of the wall, and in two places they do not. There is a light at the top. There was a light at the top.",
                choices: [
                    dare(
                        "Jump the gap",
                        C::Might,
                        5,
                        Some(K::Ropes),
                        end(
                            "{name} jumped, landed, and pretended to have expected it. There was a landing, and on the landing was a chest.",
                            &[Gold(26.0)],
                        ),
                        end(
                            "{name} jumped. It was a very good jump, just not towards the stairs.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Look for the servants' stairs",
                        C::Guile,
                        5,
                        Some(K::Lamps),
                        end(
                            "Behind the fireplace, as always. {name} went first, and came back with somebody's wages for a very long year.",
                            &[Gold(18.0), Goods(5.0)],
                        ),
                        end(
                            "Behind the fireplace, as always, and so was three hundred years of soot.",
                            &[Delay(25.0)],
                        ),
                    ),
                    careful(
                        "Search the ground floor",
                        "A kitchen, a cellar, and a cat that is thought to own the place.",
                        &[Food(10.0), Gold(6.0)],
                    ),
                ],
            },
            SceneDef {
                text: "One round room, windows all the way about, and a view of somewhere else. On the table lies a game, half played. It is their move.",
                choices: [
                    try_it(
                        "Play",
                        C::Guile,
                        6,
                        None,
                        end(
                            "{name} cheated in the ninth move. So, it turned out, had the tower, in the fourth. It paid up like a good sport.",
                            &[Relic(0.55), Gold(20.0)],
                        ),
                        end(
                            "It was over in six moves. The tower has very fixed ideas about what happens to those who lose.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Draw what is in the windows",
                        C::Lore,
                        6,
                        Some(K::Lamps),
                        end(
                            "Eight windows and eight other countries. {name} drew until the lamp went out, and the last drawing matched an old map exactly.",
                            &[MapPiece, Rumour, Knowledge(20.0)],
                        ),
                        end(
                            "Each time {name} looked up, it had been moved a little to the left. It is an interesting drawing.",
                            &[Delay(25.0), Culture(8.0)],
                        ),
                    ),
                    careful(
                        "Tip over the king and go",
                        "The tower creaked, rather warmly. There was a coin on every stair on the way down.",
                        &[Gold(18.0)],
                    ),
                ],
            },
            SceneDef {
                text: "Three words are cut above it. The first is WELCOME. The third is AGAIN. Somebody has gone to great trouble over the second.",
                choices: [
                    try_it(
                        "Read the second word",
                        C::Lore,
                        5,
                        Some(K::Lamps),
                        end(
                            "It was a name, and {name} said it out loud. The door had only wanted to be spoken to by somebody who had tried.",
                            &[Knowledge(18.0), Gold(12.0)],
                        ),
                        end(
                            "It was not DEAR, and it was not NEVER. The door has a way of letting one know.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Knock, and wait",
                        C::Heart,
                        5,
                        None,
                        end(
                            "{name} waited so well that it was opened out of curiosity. There were candles lit all the way down.",
                            &[Culture(14.0), Gold(12.0)],
                        ),
                        end(
                            "It was opened by a draught, a good while later. Nobody apologised.",
                            &[Delay(30.0)],
                        ),
                    ),
                    careful(
                        "Leave flowers and use the badger's door",
                        "The badger was out. It was a tight fit for the donkey.",
                        &[Gold(8.0), Delay(10.0)],
                    ),
                ],
            },
            SceneDef {
                text: "There he lies, with his crown, his sword and a great many lids. One of his hands is held out, palm up, as if he were waiting for something.",
                choices: [
                    try_it(
                        "Work out what he is waiting for",
                        C::Heart,
                        6,
                        Some(K::Wares),
                        end(
                            "{name} put a clay marble in his hand. The fingers closed. The other hand opened, and that had been closed for a thousand years.",
                            &[Relic(0.60), MapPiece, Culture(14.0)],
                        ),
                        end(
                            "It was not the button, the cheese or the shoelace. {name} came out with the feeling of having let somebody down.",
                            &[Delay(25.0), Culture(6.0)],
                        ),
                    ),
                    dare(
                        "Borrow the sword",
                        C::Guile,
                        6,
                        None,
                        end(
                            "{name} left a note promising to bring it back, with a date. Under the sword was the good treasure.",
                            &[Gold(44.0), Relic(0.30)],
                        ),
                        end("He was a light sleeper.", &[Wound, Gold(8.0)]),
                    ),
                    careful(
                        "Bow, and take only the lids",
                        "They were very good lids. Nobody followed them out.",
                        &[Gold(17.0)],
                    ),
                ],
            },
            SceneDef {
                text: "Nine days of blue. The last gull turned back on the third, and gave them a look as it went.",
                choices: [
                    try_it(
                        "Steer by the swell",
                        C::Wilds,
                        5,
                        None,
                        end(
                            "{name} lay down in the bottom of the boat and felt for the land through the planks. It was where the planks said.",
                            &[Food(18.0), Gold(16.0)],
                        ),
                        end(
                            "The swell was coming from a storm. So, soon after, was everything else.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Keep them all from going mad",
                        C::Heart,
                        5,
                        Some(K::Blankets),
                        end(
                            "{name} started a play in nineteen acts, with parts for everybody and for the donkey. They reached land in the fourteenth and stayed aboard to finish it.",
                            &[Culture(26.0)],
                        ),
                        end(
                            "Somebody hid the last biscuit. It took a week to be friends again.",
                            &[Delay(35.0)],
                        ),
                    ),
                    careful(
                        "Ration the water and sail on",
                        "It was dull, and dry, and it worked.",
                        &[Delay(15.0)],
                    ),
                ],
            },
            SceneDef {
                text: "It was to the left of the bow last night. It has trees, a beach and a small waterfall, and it is breathing.",
                choices: [
                    try_it(
                        "Land very softly",
                        C::Wilds,
                        6,
                        Some(K::Ropes),
                        end(
                            "{name} went ashore barefoot, filled the casks and picked something shiny out of its ear. It sighed with relief, and gave them a push.",
                            &[Relic(0.35), Food(24.0), Gold(20.0)],
                        ),
                        end(
                            "The donkey sneezed. They were all in the water before the trees were.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Ask it the way",
                        C::Lore,
                        6,
                        None,
                        end(
                            "{name} knew eleven words of whale, and one of them was the right one. It has seen the old map being drawn.",
                            &[MapPiece, Knowledge(28.0)],
                        ),
                        end("{name}'s accent was a disgrace. It dived.", &[Wound]),
                    ),
                    careful(
                        "Wave, and go round",
                        "It is a big sea. The island raised something like an eyebrow.",
                        &[Culture(12.0)],
                    ),
                ],
            },
            SceneDef {
                text: "The sand is made of bottles, ground small by the tide. In every bottle that is still whole there is a letter, and nobody has answered one.",
                choices: [
                    try_it(
                        "Answer some",
                        C::Heart,
                        7,
                        Some(K::Blankets),
                        end(
                            "{name} wrote until the ink gave out. When they turned round the tide had left something on the sand for every letter.",
                            &[Relic(0.60), MapPiece, Gold(44.0), Culture(26.0)],
                        ),
                        end(
                            "The first was a love letter, and {name} knew the hand. They sat there until the stars came out.",
                            &[Culture(24.0), Delay(20.0)],
                        ),
                    ),
                    try_it(
                        "Look for the ones with maps",
                        C::Guile,
                        6,
                        Some(K::Lamps),
                        end(
                            "One in forty had a cross on it. {name} dug at three of the crosses, and two of them had been telling the truth.",
                            &[Gold(66.0), MapPiece],
                        ),
                        end(
                            "The cross marked where the last person had stood on the glass.",
                            &[Wound, Gold(22.0)],
                        ),
                    ),
                    careful(
                        "Load up with coloured glass",
                        "It is worth a good deal at home, where nobody knows how much of it there is.",
                        &[Gold(38.0)],
                    ),
                ],
            },
            SceneDef {
                text: "It says HERE. The other side is blank. Beyond it the road is in rather better repair.",
                choices: [
                    try_it(
                        "Scrape off the moss",
                        C::Lore,
                        5,
                        None,
                        end(
                            "Under HERE it said, smaller, THERE ARE BEDS AT THE NEXT ONE. {name} has seldom been so moved by a piece of writing.",
                            &[Knowledge(18.0), Food(14.0)],
                        ),
                        end(
                            "Under HERE it said, smaller, DO NOT SCRAPE. It fell over on somebody's foot.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Walk through the night",
                        C::Wilds,
                        5,
                        Some(K::Blankets),
                        end(
                            "{name} found the way by a set of stars that they do not have at home. They were at the pass before the snow was.",
                            &[Gold(24.0)],
                        ),
                        end("They met the snow in the pass. They got on badly.", &[Delay(35.0)]),
                    ),
                    careful(
                        "Write HELLO on the blank side",
                        "On the way back somebody had written HELLO under it.",
                        &[Culture(10.0)],
                    ),
                ],
            },
            SceneDef {
                text: "A whole market on legs, stalls and awnings and all, going the same way at the pace of a cow. Nobody in it can say where it stops.",
                choices: [
                    try_it(
                        "Set up a stall and walk along",
                        C::Heart,
                        6,
                        Some(K::Wares),
                        end(
                            "{name} sold the spare shoes, the kettle and a song, and bought back the kettle at a profit.",
                            &[Gold(52.0)],
                        ),
                        end(
                            "They sold everything, bought it again, and ended up with somebody else's donkey. It took days to swap back.",
                            &[Delay(35.0), Gold(14.0)],
                        ),
                    ),
                    try_it(
                        "Play the man with three cups",
                        C::Guile,
                        6,
                        None,
                        end(
                            "The pea was in {name}'s own sleeve. He laughed until he had to sit down, and paid with something he said he had never liked the look of.",
                            &[Relic(0.40), Gold(20.0)],
                        ),
                        end(
                            "The pea was in {name}'s own ear, and had been for some time. His cousin had the purse. There was a scuffle.",
                            &[Wound],
                        ),
                    ),
                    careful(
                        "Buy lunch and listen",
                        "Everybody talks in a market. Somebody was talking about old stones.",
                        &[Rumour],
                    ),
                ],
            },
            SceneDef {
                text: "No walls and no houses, only doors, standing in rows as far as one can see, each in its own frame. Behind some of them there is music.",
                choices: [
                    try_it(
                        "Find the one that is ajar",
                        C::Guile,
                        7,
                        Some(K::Lamps),
                        end(
                            "{name} listened at two hundred of them. Behind the one that was ajar somebody had just left, and had left in a hurry.",
                            &[Relic(0.60), MapPiece, Gold(48.0)],
                        ),
                        end("It was ajar because of the dog.", &[Wound, Gold(20.0)]),
                    ),
                    try_it(
                        "Knock where there is music",
                        C::Heart,
                        6,
                        Some(K::Wares),
                        end(
                            "They were just about to sit down, and there were exactly enough chairs. {name} came away with a treaty, a cake and an address.",
                            &[Gold(44.0), Culture(34.0), MapPiece],
                        ),
                        end(
                            "It was a wedding, and it went on for four days. They remember the first.",
                            &[Delay(40.0), Culture(24.0)],
                        ),
                    ),
                    careful(
                        "Oil the hinges",
                        "It took a day. People came out to say how much better it was, and nobody came with empty hands.",
                        &[Gold(38.0)],
                    ),
                ],
            },
            SceneDef {
                text: "Nothing has a colour here. The grass is grey, the sky is grey, and the bread tastes of having once been bread. They are forgetting what it is they came for.",
                choices: [
                    try_it(
                        "Tell them about home",
                        C::Heart,
                        7,
                        Some(K::Blankets),
                        end(
                            "{name} talked about {town}: who was up first, whose chimney smoked, which stair creaked. By the end of it one of the scarves was red again.",
                            &[Culture(30.0)],
                        ),
                        end(
                            "{name} could not remember the name of the street. They walked on all the same, and did not talk about it.",
                            &[Wound],
                        ),
                    ),
                    try_it(
                        "Follow the warm stones",
                        C::Wilds,
                        7,
                        Some(K::Lamps),
                        end(
                            "Every hundredth stone was a little less cold. {name} went from one to the next with bare hands.",
                            &[Knowledge(30.0)],
                        ),
                        end(
                            "The stones went round in a ring, and the ring was very wide.",
                            &[Delay(40.0)],
                        ),
                    ),
                    careful(
                        "Tie yourselves together and keep walking",
                        "It took as long as it took. Nobody was lost, and nobody was cheerful.",
                        &[Delay(30.0)],
                    ),
                ],
            },
            SceneDef {
                text: "It is only smoke. It goes across all the same, and there are cart tracks in it.",
                choices: [
                    dare(
                        "Run",
                        C::Might,
                        7,
                        Some(K::Ropes),
                        end(
                            "{name} ran with the donkey over both shoulders and did not look down. The donkey did, and has not been the same since.",
                            &[Culture(24.0)],
                        ),
                        end("It held for nine steps out of ten.", &[Wound]),
                    ),
                    try_it(
                        "Work out why it holds",
                        C::Lore,
                        7,
                        None,
                        end(
                            "It holds whoever has ever lit a fire for somebody else. {name} explained this, and then nobody was afraid of it.",
                            &[Knowledge(36.0)],
                        ),
                        end("It holds as long as nobody wonders why. {name} had wondered.", &[Wound]),
                    ),
                    careful(
                        "Wait until the smoke is thick",
                        "Somebody, somewhere, put on another log. They went over at first light.",
                        &[Delay(35.0)],
                    ),
                ],
            },
            SceneDef {
                text: "They are sitting by the road in the clothes of every age there has been, with their packs beside them. They got this far. They would like to know how it ends.",
                choices: [
                    try_it(
                        "Ask them for their names",
                        C::Heart,
                        8,
                        Some(K::Wares),
                        end(
                            "{name} wrote down every one of them and promised to read them out at home. They stood up, one after another, to let the party through.",
                            &[Culture(44.0)],
                        ),
                        end(
                            "There were so many. {name}'s voice gave out before the end, and the ones left over only smiled.",
                            &[Delay(40.0), Culture(18.0)],
                        ),
                    ),
                    try_it(
                        "Ask them what went wrong",
                        C::Lore,
                        7,
                        Some(K::Remedies),
                        end(
                            "They had all brought something to take the fire away in. {name} thought about that, and left the iron box by the road.",
                            &[Knowledge(44.0)],
                        ),
                        end(
                            "They told {name} exactly what had gone wrong. It took a long time to stop hearing it.",
                            &[Wound],
                        ),
                    ),
                    careful(
                        "Share out the bread",
                        "There was enough. There should not have been, but there was.",
                        &[Food(10.0)],
                    ),
                ],
            },
            SceneDef {
                text: "It is quite small. It burns between three black stones, on nothing, and it has been waiting. There is room for them to sit down.",
                choices: [
                    try_it(
                        "Sit down, and tell it what became of it",
                        C::Heart,
                        8,
                        Some(K::Blankets),
                        end(
                            "{name} told it about the kilns and the lamps, the bakers up at four, the candle in the window at {town}. It burned up bright, and one ember rolled out to {name}'s feet.",
                            &[Culture(120.0), Gold(120.0)],
                        ),
                        end(
                            "{name} got as far as the first winter, and could not go on. The fire seemed to understand. It let them carry a light home, though not an ember.",
                            &[Culture(80.0), Gold(60.0)],
                        ),
                    ),
                    try_it(
                        "Read what is cut into the stones",
                        C::Lore,
                        8,
                        Some(K::Lamps),
                        end(
                            "It was a recipe for bread. {name} laughed until it hurt, and read it out, and the fire gave them one ember to bake it with.",
                            &[Knowledge(160.0), Gold(120.0)],
                        ),
                        end(
                            "The stones were too hot to read, and {name} tried for too long. They carried a light home, though not an ember.",
                            &[Wound, Knowledge(80.0), Gold(60.0)],
                        ),
                    ),
                    careful(
                        "Warm your hands, and light a lamp from it",
                        "It is the same fire. It always was. They brought it all the way home, and it went out only twice.",
                        &[Culture(80.0), Gold(60.0)],
                    ),
                ],
            },
            SceneDef {
                text: "There are lanterns here already, and a donkey that is not theirs. A party from {realm} has had the same idea, and has the same look on its faces.",
                choices: [
                    try_it(
                        "Offer to share",
                        C::Heart,
                        5,
                        Some(K::Wares),
                        end(
                            "{name} put the kettle on, and it turned out that they had the other half of everything. Both parties did well out of it.",
                            &[Gold(18.0), Culture(12.0)],
                        ),
                        end(
                            "They shared. The others were better at sharing. {name} is still working out how it was done.",
                            &[Delay(20.0)],
                        ),
                    ),
                    try_it(
                        "Get there first",
                        C::Guile,
                        6,
                        Some(K::Lamps),
                        end(
                            "{name} sent them down the wrong passage with a helpful sign. It was very good handwriting.",
                            &[Gold(28.0)],
                        ),
                        end(
                            "They had put up a helpful sign of their own. It led to some stairs, briefly.",
                            &[Wound],
                        ),
                    ),
                    careful(
                        "Let them go first",
                        "They nodded, and left the door open for whoever came next. That was more than most do.",
                        &[Delay(20.0)],
                    ),
                ],
            },
        ];
        &T[self as usize]
    }
}
