//! What happens to people, in words: the entries of a life, stones and what is on them, and the small talk around them.

macro_rules! chapters {
    ($($(#[$m:meta])* $var:ident => [$($line:literal,)+];)+) => {
        /// An entry in the story of a life. Only appended to, since saves refer to them by place.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        pub enum Chapter { $($(#[$m])* $var),+ }

        impl Chapter {
            pub const ALL: &'static [Chapter] = &[$(Chapter::$var),+];
            /// Sentences without a subject, so that they fit everybody.
            pub const fn lines(self) -> &'static [&'static str] {
                match self { $(Chapter::$var => &[$($line),+]),+ }
            }
        }
    };
}

chapters! {
    /// Was there at the beginning.
    Founder => [
        "Walked here behind the first cart, carrying the kettle.",
        "Helped to light the first fire, and has opinions about how it was stacked.",
        "Was here when there was only a cart, a goat and a good deal of hope.",
        "Slept under the cart for a week before there was a roof to complain about.",
    ];
    Arrived => [
        "Came up the road one morning with a bag and a question about lodgings.",
        "Stopped for a glass of water and stayed.",
        "Came to visit a cousin. There was no cousin. Liked it anyway.",
        "Arrived in the rain and was handed a towel. That settled it.",
        "Followed a cart of cabbages here, and has never explained why.",
        "Came looking for work and was asked to hold something. Is still holding it.",
        "Was only passing through, and has been saying so ever since.",
        "Got off the wrong cart, looked around, and paid the driver anyway.",
        "Came for the market, missed the way back, and did not look very hard for it.",
        "Heard that there was a town here, and came to see whether it was true.",
        "Moved here to be nearer to a sister, and further from another sister.",
        "Had been told to follow the river until it got interesting.",
        "Came with a trunk, a hen and three letters of recommendation, all about the hen.",
        "Walked in at suppertime, which was no accident.",
        "Was looking for somewhere quiet. Has made the best of it.",
    ];
    /// `{name}` is a parent.
    Born => [
        "Born here, to {name}, in the middle of supper.",
        "Born here, to {name}, two weeks early and in a temper.",
        "Born here, to {name}, during a thunderstorm that nobody heard over the noise.",
        "Born here, to {name}, who had just sat down.",
        "Born here, to {name}, and shown to the goat at once.",
    ];
    Basket => ["Found on the steps of the town hall in a basket, with a blanket and a wooden spoon.",];
    Married => [
        "Married {name}. It rained, and nobody noticed.",
        "Married {name}, after four years of saying hello.",
        "Married {name}. The cake fell over and was eaten where it lay.",
        "Married {name}. Both of them said yes before they were asked.",
        "Married {name}, in borrowed shoes.",
        "Married {name}, over the objections of a goose.",
        "Married {name}. The fiddler was late, so everybody hummed.",
        "Married {name}, having first tried to sell {name} a rake.",
        "Married {name}, on the only dry day of the season.",
        "Married {name}. The speech was short, because of the crying.",
    ];
    /// `{name}` is the child.
    HadChild => [
        "Welcomed {name}, and has not finished a hot drink since.",
        "Welcomed {name}. Everyone was very brave, except the uncle.",
        "Welcomed {name}, and told the whole street, twice.",
        "Welcomed {name}, and sat up all night just looking.",
        "Welcomed {name}, and has been walking very quietly ever since.",
        "Welcomed {name}. Built a cradle. It rocks in three directions.",
        "Welcomed {name}, and forgot every word of advice at once.",
    ];
    LostPartner => [
        "Lost {name}. The neighbours brought soup for a month.",
        "Lost {name}. Still lays the table for two on rest days.",
        "Lost {name}, and went on winding the clock the way {name} did.",
    ];
    LostParent => [
        "Lost {name}, and found out how much there had been to ask.",
        "Lost {name}. Kept the chair, the pipe and the stories.",
        "Lost {name}, and caught sight of the same nose in the mirror.",
    ];
    LostChild => [
        "Lost {name}. There are no good words for it, and nobody tried any.",
        "Lost {name}. Planted a tree, and talks to it.",
    ];
    /// `{place}` is a building in lower case.
    TookWork => [
        "Took a job at the {place}, and was late on the first day out of nerves.",
        "Started at the {place}, and broke only one thing.",
        "Went to work at the {place}, in a clean shirt, once.",
        "Talked somebody at the {place} into a trial week. It never ended.",
        "Was taken on at the {place}, mostly for being there.",
        "Joined the {place}, and has a peg there now, with a name over it.",
        "Asked for work at the {place} and was handed the heavy end.",
        "Started at the {place}. Came home tired, and rather pleased about it.",
        "Found a place at the {place}. The first week was mainly sweeping.",
    ];
    HelpsOut => [
        "Began to help out at the {place}. Is in the way, and much loved.",
        "Talked the {place} into letting a child hold the lantern.",
    ];
    /// `{place}` is what the house has become.
    MovedUp => [
        "Saw the old house grow into a {place}, and wiped every pair of feet that came in.",
        "Got a second floor and a proper door. Calls it a {place} at every opportunity.",
        "Woke up in a {place}. Has not stopped mentioning the stairs.",
        "Watched the builders make a {place} of the old place, and kept one of the old beams.",
        "Lives in a {place} now, and still ducks at the door out of habit.",
    ];
    Moved => [
        "Moved house, with one cart, six chairs and a cat that would not get in the basket.",
        "Moved across town. Still walks to the old door when thinking of something else.",
        "Found a new roof to live under, and said a polite goodbye to the old one.",
        "Changed houses. The table would not go through the door, so there is a new table.",
        "Moved in with new neighbours, and learnt all their snores within a week.",
        "Packed up and moved three streets over, which took all day and four arguments.",
    ];
    /// `{thing}` is the kind of squad, as in its table.
    Enlisted => [
        "Joined the {thing}. The boots were the wrong size and it was too late to say so.",
        "Marched off with the {thing}, waving until the bend in the road, and a bit after.",
        "Signed up for the {thing}, because a friend did. The friend had been joking.",
        "Left with the {thing}, with half a loaf and a great deal of advice.",
    ];
    CameHome => [
        "Came home, put down the pack, and slept for two days.",
        "Came home to the same door, and stood outside for a minute first.",
        "Came home. Told the funny stories.",
    ];
    LimpedHome => [
        "Came home on somebody else's shoulder. Most of the others did not.",
        "Limped home when the squad was broken, and has never told all of it.",
    ];
    Wounded => [
        "Was hurt in the fighting, and says it looked worse than it was. It looked very bad.",
        "Took a wound and kept standing, chiefly out of annoyance.",
        "Was patched up by a horse doctor, who was very pleased with the result.",
    ];
    /// Went out with settlers.
    Settled => ["Walked for days with everything on one cart, and helped to found a town at the end of it.",];
    Hungry => [
        "Lived through the hungry days, and has finished every plate since.",
        "Went hungry with everyone else. Still keeps a crust in a pocket.",
    ];
    Sick => [
        "Lay ill when the sickness came, and got up again out of boredom.",
        "Was very ill, and remembers only the soup.",
    ];
    BurntOut => [
        "Lost the house, and saved the cat, the quilt and one left shoe.",
        "Stood in the street and watched the house go. Then helped with the next one.",
    ];
    /// The town changed hands.
    Captured => [
        "Went to bed in one realm and woke up in another. The bed had not moved.",
        "Watched the flag on the hall come down and another go up, and then went to see about breakfast.",
    ];
    /// `{name}` is a family.
    FellOut => [
        "Fell out with the {name} family over a ladder.",
        "Has not spoken to the {name} family since the matter of the hedge.",
        "Took against the {name} family, over a goat, a gate and a remark.",
    ];
    MadeFriends => [
        "Became fast friends with the {name} family, over a broken wheel.",
        "Took in the {name} family's washing before a storm. They have been inseparable since.",
    ];
    MadeUp => [
        "Made it up with the {name} family. Nobody could remember who had the ladder.",
        "Shook hands with the {name} family, stiffly, and then less stiffly.",
    ];
    /// `{thing}` is the title.
    Famed => ["Became known as the {thing}.",];
    Feasted => [
        "Danced at the festival until the shoes gave out, and then without them.",
        "Won the pie contest, and has been asked not to enter again.",
        "Was seen on a table at the festival, making a speech about friendship.",
        "Led the singing at the festival, in the wrong key and with great authority.",
    ];
    TookOffice => ["Was asked to govern a town, looked over one shoulder, and found that nobody else was there.",];
    LeftOffice => ["Gave up the governor's chair, and kept the cushion.",];
    WentQuiet => ["Took up some other work, and would rather not say what. Everyone knows what.",];
    SawWonder => [
        "Carried stones for a wonder of the world, and can point at three of them.",
        "Was there when the last stone went up, and held a hat.",
    ];
    SavedRow => ["Stood in the bucket chain until the fire was out, and then until somebody noticed it was out.",];
    Turned => ["Changed faiths, quietly, and moved to a pew with a better view.",];
    Honoured => ["Was shown the statue. Said that the ears were wrong, and could not speak for a while.",];
    /// `{thing}` is the calling. Marks somebody who is or was a hero.
    TookToRoad => ["Took to the road for the realm, and wrote under occupation: {thing}.",];
    /// `{place}` is where the expedition went.
    CameBack => [
        "Came back from the road, with a story about it. It was this one: {place}.",
        "Was away for a while, and came home thinner and louder. Asked where, says only: {place}.",
        "Came home, emptied both boots on the step, and told the street all about it: {place}.",
        "Went and saw. It was as bad as they say, and is recommended: {place}.",
    ];
    /// `{thing}` is a relic.
    FoundRelic => [
        "Found something that others had been looking for since before there were roads: {thing}.",
        "Came home with something under one arm, wrapped in a coat: {thing}.",
    ];
    HurtOnRoad => [
        "Was carried home from the road, and complained about the carrying.",
        "Got hurt a long way from home, and has a different story about it every time.",
    ];
    LeftRoad => ["Hung up the boots, on a nail where they can be seen.",];
    SawFirstFire => ["Sat down at the first fire of all, and told it what had become of it.",];
}

/// Told about somebody whose life the ruler follows.
pub const PIN_NEWS: &str = "{name}: {what}";
pub const PIN_DIED: &[&str] = &[
    "{name} has died, aged {n}. The whole street has its shutters closed.",
    "{name} has died, aged {n}, in the good chair, by the window.",
    "{name} is gone, aged {n}. Somebody has put flowers on the step already.",
];
pub const PIN_FELL: &[&str] = &[
    "{name} did not come back with the others, aged {n}.",
    "{name} fell in the fighting, aged {n}. A friend has brought home the scarf.",
];
pub const PIN_LEFT: &[&str] = &[
    "{name} has packed a bag and taken the road out of town.",
    "{name} has left to look for better luck elsewhere, and turned round twice to wave.",
];

/// About those we followed or knew by name, when their town was taken with them in it.
pub const TAKEN: &[&str] = &[
    "{name} lives under the flag of {realm} now, along with the rest of {town}. The house is the same. The post is slower.",
    "{town} has fallen to {realm}, with {name} in it. A neighbour saw them at the window, and they waved.",
    "{name} was at home when {realm} took {town}. We will not hear from that street for a while.",
];
/// Somebody of our own had offered to govern, and is no longer here to do it.
pub const NO_LONGER_WAITING: &str = "{name} is no longer waiting at the hall. {other} has moved up a chair.";
pub const TOOK_OVER_ERRANDS: &str = "{name} is gone. {other} has taken over the errands, the hats and the good umbrella, and nobody has noticed a thing.";

/// In the chronicle, about those who were known for something.
pub const BOOK_DIED: &[&str] = &[
    "{name}, the {thing}, died aged {n}. The shutters were closed all along the street.",
    "Farewell to {name}, the {thing}, aged {n}. Everybody brought a chair, and nobody left early.",
    "{name} died aged {n}. There was only ever one {thing} like that.",
    "The {thing} is gone. {name} was {n}, and had just asked what was for supper.",
];
pub const BOOK_STATUE: &[&str] = &[
    "{name} was put up in stone in {town}, and went to look twice.",
    "A statue of {name} was unveiled in {town}. The nose was discussed.",
];

/// For stones of those with no title of their own, by how they went.
pub const EPITAPHS: &[&str] = &[
    "{name}. Missed at supper.",
    "Gone to see about something.",
    "Here lies {name}, who would rather be standing.",
    "A good neighbour, and not only to the neighbours.",
    "It was nice, thank you.",
    "Rested at last, and about time.",
    "{name} was right about the roof.",
    "Kind to dogs, clerks and strangers.",
    "Mind the flowers.",
];
/// For those who fell in a fight.
pub const EPITAPHS_FALLEN: &[&str] = &[
    "Went so that others could stay.",
    "Never saw the end of it. Saw to the end of it.",
    "The road home was longer than it looked.",
    "{name} kept the promise.",
];
/// For those the ruler had a statue put up for. They were usually alive to complain about it.
pub const PLINTHS: &[&str] = &[
    "{name}. The ears are not right.",
    "To {name}, from everybody.",
    "{name}. Pigeons, have some respect.",
    "{name}. Life size, or a little over, by request.",
];

/// How somebody famous made a festival. The rest of the news of the festival comes before it.
pub const AT_THE_FEAST: &[&str] = &[
    "{name} was the last to sit down.",
    "{name} led the dancing, and lost a shoe to it.",
    "{name} made a speech. It was short, and then there was another.",
    "{name} was carried home on a door, singing.",
    "{name} judged the pies, slowly, and then judged them again.",
];

/// What brings families together, and what does not. For the page about the people of a realm.
pub const FEUD_CAUSES: &[&str] = &[
    "a ladder that was lent and came back shorter",
    "the height of a hedge",
    "a goat that ate a wedding hat",
    "who won the pie contest, and with whose recipe",
    "a remark about a nose",
    "a rooster with no sense of time",
    "a shared wall and a borrowed drill",
    "the last bench at the festival",
];
pub const FRIEND_CAUSES: &[&str] = &[
    "a broken wheel and a long wait",
    "the same taste in terrible songs",
    "a storm, two buckets and one roof",
    "children who will not be parted",
    "a lost dog, found",
    "soup, sent round in a bad week",
    "a game of cards that is still going on",
];
