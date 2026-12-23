//! What is said about heroes: how they came, what became of them, and why a chance is what it is.

use super::Calling;

/// Why somebody of the realm asks to be let go, by calling. `{name}`, `{town}`.
pub const ASKS: [&[&str]; Calling::COUNT] = [
    &[
        "{name} has settled every quarrel in {town} without raising a hand, and has run out of quarrels.",
        "{name} carried two people out of a cellar in {town}, and then went back for the cat.",
        "People in {town} already line up when {name} walks past. It is getting embarrassing.",
    ],
    &[
        "{name} went out of {town} for mushrooms and came back nine days later with a map.",
        "{name} knows every path that leads out of {town}, and has started asking where they go.",
        "{name} cannot sleep under a roof. The neighbours in {town} have stopped asking.",
    ],
    &[
        "{name} has read everything there is in {town}, twice, and found two mistakes in it.",
        "{name} says that the old stones by {town} are not a wall but a sentence, and wants to see the rest of it.",
        "{name} has a theory. All of {town} has heard it. It needs testing, and preferably elsewhere.",
    ],
    &[
        "{name} set nine bones in {town} last winter, one of them on a goose.",
        "Everybody in {town} feels better already when {name} comes in. {name} would like to find out why.",
        "{name} has a remedy for everything but wanting to know what is over the hill.",
    ],
    &[
        "{name} returned a purse in {town} that nobody had noticed was gone. It seems best to give {name} something to do.",
        "Every lock in {town} has been opened, and shut again, with a note saying how. {name} denies it.",
        "{name} won the town hall of {town} at cards, and gave it back because of the roof.",
    ],
    &[
        "{name} went to complain about the noise in {town}, and was at the wedding by nine.",
        "{name} has talked two families in {town} into one ladder. This is felt to be a gift.",
        "{name} knows how to say good morning in seven languages, and {town} speaks one.",
    ],
];

/// The same for somebody met on the road, `{name}`.
pub const STRANGERS: [&[&str]; Calling::COUNT] = [
    &["{name} was sitting on a milestone, mending a shield, and asked whether we were hiring."],
    &["{name} had been following our people for two days, out of politeness, as they were going the wrong way."],
    &["{name} was found inside a ruin, reading it, and has not yet noticed having been rescued."],
    &["{name} came to the gate with a bag of bandages and asked who was next."],
    &["{name} was in the wagon when it was unpacked. Nothing else in it is missing, which is almost worse."],
    &["{name} arrived with greetings from a court nobody has heard of, and with excellent manners."],
];

/// On the stone of a hero. `{name}`.
pub const HERO_STONES: &[&str] = &[
    "{name}. Gone to look what is over there.",
    "{name}. Knew the way.",
    "{name} always came back. Leave a lamp on.",
    "{name}. The donkey is well.",
    "{name}. It was not even the biggest one.",
];

/// Why a chance is what it is. `{name}` tries it, `{n}` is a number, `{thing}` a kit.
pub const WHY_SKILL: &str = "{name} has {n} for it. The craft is: {craft}.";
pub const WHY_HARD: &str = "This asks for {n}.";
pub const WHY_HELP: &str = "The others add {n}.";
pub const WHY_KIT: &str = "It helps to have packed: {thing}.";
pub const WHY_NO_KIT: &str = "It would help to have: {thing}.";
pub const WHY_HURT: &str = "{name} is hurt, which costs {n}.";

/// Reports for the log and the notices.
pub const SET_OUT: &str = "{name} has set out: {place}.";
pub const ARRIVED: &str = "The party has arrived: {place}.";
pub const DECIDE: &str = "{name} asks what to do: {scene}.";
pub const HOME_AGAIN: &str = "{name} is home from the road: {place}.";
pub const TURNED_BACK: &str = "{name} has turned back: {place}.";
pub const GONE_ALREADY: &str = "There was nothing left to find: {place}.";
pub const NEW_HERO: &str = "{name} has taken to the road for us. Calling: {calling}.";
pub const WANTS_IN: &str = "{name} would like to take to the road for us. Calling: {calling}.";
pub const NEW_LEVEL: &str = "{name} has learnt something on the road, and may choose a new knack.";
pub const HURT: &str = "{name} was hurt and needs rest.";
pub const HERO_DIED: &str = "{name} did not come back from the road.";
pub const HERO_FELL: &str = "{name} fell with the squad.";
pub const HERO_SURVIVED: &str = "{name} was carried out of the fight, badly hurt.";
pub const HERO_RETIRED: &str = "{name} has hung up the boots, on a nail where they can be seen.";
pub const RELIC_FOUND: &str = "Found: {thing}.";
pub const RELIC_LOST: &str = "Lost, for somebody else to find: {thing}.";
pub const RELIC_TAKEN: &str = "{realm} has carried off {thing}.";
pub const RELIC_WON: &str = "{thing} has fallen into our hands.";
pub const RELIC_GIFT: &str = "{realm} has sent us a present: {thing}.";
pub const PIECE_FOUND: &str = "A piece of the old map has been found, {n} of {most}.";
pub const MAP_WHOLE: &str = "The old map is whole. There is a road on it to the first fire.";
pub const FIRE_FOUND: &str = "{name} of {realm} has stood at the first fire, and brought its light home.";
pub const EMBER_FOUND: &str = "{name} of {realm} has stood at the first fire, and brought home an ember of it.";
pub const EMBER_COLD: &str =
    "The ember had gone cold by the first milestone. There is only ever one of them, and it burns in {realm}.";
pub const WHY_DEADLY: &str = "{name} is hurt already, and might not survive another wound.";
pub const WHY_SURE: &str = "This needs no luck.";
pub const NO_HARM: &str = "Nobody was hurt after all.";
pub const BROUGHT: &str = "They bring: {things}.";
pub const NOTHING_FOUND: &str = "They bring nothing but the story.";
pub const RIVALS: &str = "A party from {realm} has turned up where ours is: {place}.";
pub const JOINED: &str = "Friends from {realm} have joined the party: {place}.";
pub const INVITED: &str = "{realm} is getting an expedition ready, and there is room for friends: {place}.";
pub const DIED_AMONG_FRIENDS: &str = "{name} was hurt before it began, and dared it all the same. This time it was too much. The others buried them under a tree with a view.";
pub const DIED_ALONE: &str = "{name} was hurt before it began, and dared it all the same. This time it was too much. Nobody else was there but the donkey.";
pub const LOST_PARTY: &str = "Only the donkey came home: {place}.";
pub const WAY_WALKED: &str = "Your people have been there. Nobody needs to go twice.";
pub const WAY_PIECES: &str = "The way is on an old map that was torn up. You have {n} of its {most} pieces.";
pub const WAY_RESTS: &str = "The last party has only just unpacked. The way will be open again in a while.";
