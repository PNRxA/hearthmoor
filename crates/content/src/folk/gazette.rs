//! The town gazette: a page of news once a season. Everything reported has happened; the tone is the editor's own.

use crate::Season;

/// The name at the top, by the look of the realm's capital, `{town}`. One is chosen for good.
pub const MASTHEADS: &[&str] = &[
    "The {town} Gazette",
    "The {town} Crier",
    "The {town} Observer",
    "The {town} Lantern",
    "The {town} Almanack",
    "The {town} Weathercock",
    "The {town} Post",
];
pub const MOTTOES: &[&str] = &[
    "All the news that was awake.",
    "Printed when dry.",
    "True, or near enough to walk.",
    "Read by everyone. Paid for by some.",
    "We were told in confidence.",
    "Also useful for wrapping fish.",
];

/// A headline and what stands below it.
pub type Story = (&'static str, &'static str);

macro_rules! news {
    ($($(#[$m:meta])* $var:ident, $weight:literal => [$($story:expr,)+];)+) => {
        /// Something that made the news. Only appended to, since saves refer to them by place.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
        pub enum News { $($(#[$m])* $var),+ }

        impl News {
            pub const ALL: &'static [News] = &[$(News::$var),+];
            /// What goes to the top of the page.
            pub const fn weight(self) -> u32 { match self { $(News::$var => $weight),+ } }
            pub const fn stories(self) -> &'static [Story] {
                match self { $(News::$var => &[$($story),+]),+ }
            }
        }
    };
}

// `{name}` is a person, `{realm}` another realm, `{town}` one of our towns or, in news of war, whichever it was about,
// `{thing}` whatever it is and `{n}` a number.
news! {
    Founded, 95 => [
        ("Town Founded, Opinions Divided", "{town} now exists. Residents describe it as damp but promising. A search for the good hammer continues."),
        ("Fire Lit", "The first fire in {town} was lit at dusk by several people at once, each of whom would like the credit."),
    ];
    NewTown, 80 => [
        ("Another Town, Further Off", "Settlers have founded {town}. Those who stayed behind are being very generous about whose idea it was."),
        ("{town} Joins the Realm", "It has a hall, a well-worn path and one street, which is called Second Street in the hope of a first."),
    ];
    Wonder, 100 => [
        ("It Is Finished", "{thing} stands complete. Nobody has yet found the ladder that was left inside."),
        ("{thing} Opens to General Staring", "The public is asked not to lean on it, carve on it, or ask what it is for."),
        ("Necks Ache as {thing} Is Completed", "The builders have gone home. Several have been seen standing in their own kitchens, looking up."),
    ];
    NewBuilding, 30 => [
        ("New {thing} Opens in {town}", "The ribbon was cut on the third attempt. The scissors have been returned to the Weaver."),
        ("{town} Gets Its {thing}", "Work took longer than promised and less time than feared. The queue at the door is mostly people looking at the door."),
        ("For {town}: {thing}", "Neighbours report that it is louder than the drawing."),
        ("{thing} Open for Business", "The first visitor was a dog, who left satisfied."),
        ("Finished at Last: {thing}", "{town} has been walking round the scaffolding for so long that people still do."),
    ];
    NewAge, 90 => [
        ("The {thing} Begins", "It started on a weekday, without fuss. Older residents say that the last one was better built."),
        ("Welcome to the {thing}", "Citizens woke to find themselves in it. Most have had breakfast anyway."),
    ];
    Learnt, 25 => [
        ("Scholars Discover {thing}", "They came out blinking to announce it. Asked what it is for, they went back in."),
        ("{thing}, Explained", "It has been explained to this newspaper twice. We are in favour of it."),
        ("Local Minds Grasp {thing}", "Several people claim to have thought of it first, in the bath."),
    ];
    War, 92 => [
        ("War With {realm}", "Letters have been exchanged, and then arrows. Readers are asked to carry on, and to hang the washing on the near side of the house."),
        ("{realm} at Odds With Us", "It is war. The map in the hall has been turned to face the wall, so as not to worry visitors."),
    ];
    Peace, 88 => [
        ("Peace With {realm}", "The bells rang for an hour, until somebody went up and asked them to stop."),
        ("Swords Down, Kettles On", "We are at peace with {realm}. A number of borrowed pans may now be returned."),
    ];
    TookTown, 93 => [
        ("{town} Is Ours", "It has been taken from {realm}. Its people have been told that nothing will change, and have asked to have that in writing."),
        ("New Management in {town}", "The town came over to us from {realm} after some persuasion. The bakery never closed."),
    ];
    LostTown, 94 => [
        ("{town} Lost", "It is in the hands of {realm}. We print the names of its streets on the back page, so that they are not forgotten."),
        ("A Dark Day for {town}", "{realm} holds the town. If you have family there, write to them. If you have a spare room, make up the bed."),
    ];
    Raid, 60 => [
        ("Raiders Call, Uninvited", "They were met at the edge of the fields. Damage is being counted, and so are the spoons."),
        ("Unwelcome Visitors", "Raiders came over the hill this season. They were loud, and had plainly not read the sign."),
        ("Raiders Again", "They took three hens, a gate and a scarecrow. The scarecrow is thought to have gone willingly."),
        ("Trouble at the Fence", "Raiders tried the north side, the south side and, for a while, each other. Everybody is asked to bring the washing in."),
    ];
    HungerCame, 86 => [
        ("Bread Short", "The granaries are empty. This newspaper is told that the ink is mostly harmless."),
        ("Belts Tightened", "There is not enough to eat. If you have more than you need, your neighbour's door is the one next to yours."),
    ];
    HungerWent, 70 => [
        ("Bread Again", "The carts are in. There was a queue, and then there was a great deal of silence and chewing."),
        ("Granaries Fill Up", "The hungry days are over. The baker was kissed by eleven people and has asked for it to stop."),
    ];
    SicknessCame, 84 => [
        ("Much Coughing", "A sickness is going from street to street. Wash your hands, and stop shaking other people's."),
    ];
    SicknessWent, 68 => [
        ("Healthier All Round", "The sickness has gone. Handkerchiefs are being boiled, and old friends are being hugged, cautiously."),
    ];
    Festival, 45 => [
        ("{thing}: A Report", "It was a success. The report ends there, as the reporter was enjoying it."),
        ("A Fine {thing}", "Four hats were lost and seven found. Their owners may match them up at the hall."),
    ];
    GovernorCame, 50 => [
        ("New Governor for {town}", "{name} has taken the chair, tried it, and had it moved nearer the window."),
        ("{name} Takes Office", "The new governor of {town} promised little, and is already ahead of it."),
    ];
    GovernorWent, 48 => [
        ("{name} Leaves Office", "The chair is empty. The cushion is also missing."),
    ];
    Famous, 58 => [
        ("Our Own {name}", "Known from now on as the {thing}. Neighbours say they always knew it, though not when we asked."),
        ("{name}, {thing}", "A small crowd gathered outside the door. {name} came out, thanked everybody and asked them to mind the beans."),
        ("Talk of the Town: {name}", "People are calling {name} the {thing}. Asked for a comment, {name} asked for a chair."),
        ("{name} Makes a Name", "It is the {thing} from now on. The family has started to charge for the good chair."),
        ("Who Is the {thing}?", "It is {name}, and it turns out to have been {name} all along. We regret not having asked sooner."),
    ];
    FamousDied, 72 => [
        ("{name}, Aged {n}", "The {thing} has died. The street was full, and nobody was in a hurry to leave it."),
        ("Farewell to {name}", "Known to all as the {thing}. Aged {n}. The stone will be simple, and there will be cake, as instructed."),
        ("{name} Is Gone", "It is quieter at the pump. The {thing} was {n}, and had just said how well the garden was doing."),
        ("The {thing} Has Left Us", "{name}, aged {n}. The shutters were closed from the hall to the bridge, and somebody had wound the clock."),
        ("In Memory of {name}", "Aged {n}. We asked the neighbours for one story about the {thing}, and had to come back with a cart."),
    ];
    Statue, 66 => [
        ("Statue Unveiled", "{name} now stands in {town} in stone. Asked what the likeness lacks, {name} said lunch."),
        ("{name} in Stone", "The pigeons came first, and then the public. Both approve."),
    ];
    Quarrel, 28 => [
        ("Words Exchanged", "The {name} and {other} families are not speaking. The rest of the street is speaking of little else."),
        ("Feud Latest", "It is now the {name} family against the {other} family. The cause is said to be {thing}."),
    ];
    MadeUp, 34 => [
        ("Hands Shaken", "The {name} and {other} families have made it up. The street hardly knows what to do with its evenings."),
        ("Feud Over", "The {name} family has had the {other} family to supper. All the plates survived."),
        ("Peace on the Doorstep", "The {name} and {other} families are speaking again. It began with a dropped basket, and both of them bending down."),
    ];
    Wedding, 26 => [
        ("Wedding Bells", "{name} and {other} were married this season. The weather behaved, which is more than can be said for the uncles."),
        ("Just Married", "{name} and {other}. The bouquet was caught by a goat."),
        ("They Said Yes", "{name} and {other}, as everybody but the two of them had known since spring."),
        ("Two Fewer at the Bachelors' Table", "{name} and {other} have married. The table is for sale."),
        ("Rings Found, and Exchanged", "{name} and {other} are married. The rings were in the flour."),
    ];
    Milestone, 55 => [
        ("Now We Are {n}", "The realm has {n} people. There was some confusion as to who was the last, and all three have been given a bun."),
        ("{n} Souls", "The clerk counted twice, and then again without the scarecrow. It is {n}."),
        ("The Count Is In: {n}", "There are {n} of us now. If everybody stands up at once the bridge will want a word."),
    ];
    TaxesUp, 52 => [
        ("Taxes Rise", "The hall says that it hurts them more than it hurts us. Readers are invited to compare."),
        ("A Little More From Everyone", "Taxes have gone up. The collector has been given a larger bag and a friend."),
    ];
    TaxesDown, 46 => [
        ("Taxes Fall", "Nobody knows why, and nobody is going to ask."),
        ("Coins Stay in Pockets", "The hall is asking for less. Several citizens have written to say that they feel dizzy."),
    ];
    Broke, 64 => [
        ("Treasury Bare", "The vault was opened this season and found to contain a moth. The moth has been let go."),
    ];
    FaithFounded, 82 => [
        ("Something New to Believe In", "{thing} began here, in {town}. Services are open to all, and so far they end on time."),
    ];
    FaithArrived, 44 => [
        ("{town} Takes Up {thing}", "It came down the road with the pilgrims, and people found that they had been humming it already."),
    ];
    Burnt, 40 => [
        ("Fire in {town}", "The {thing} is gone. Everybody helped. There is a collection for new pans at the hall."),
        ("After the Blaze", "Where the {thing} stood there is a view. Nobody wanted the view."),
    ];
    CampGone, 56 => [
        ("Raider Camp Cleared", "The road is safe again. The raiders' stew was still warm, and is said to have been rather good."),
    ];
    RuinsFound, 38 => [
        ("Something Old Turns Up", "Our scouts have been poking about in old places again. They brought back stories, and a smell."),
        ("Digging for Answers", "Another forgotten place has been found and, it must be said, remembered."),
    ];
    Settled, 32 => [
        ("The Matter of \"{thing}\"", "It has been decided at the hall. How it should have been decided is being decided at the tavern."),
        ("\"{thing}\": What Was Said", "The council met, spoke, and did something about it. The full account runs to nine pages, of which eight are about the chairs."),
        ("The Hall Decides: \"{thing}\"", "Those in favour were in favour. Those against have been given a biscuit."),
        ("\"{thing}\", Settled", "A decision was reached shortly before lunch. The two events are not thought to be connected."),
        ("What to Do About \"{thing}\"", "Something. It has now been done, and people are walking about looking as if it had been their idea."),
    ];
    /// `{thing}` is a whole sentence from the chronicle.
    Wild, 78 => [
        ("The Wild Comes to Call", "{thing} Neighbours have been lending each other buckets, blankets and, in one case, a roof."),
        ("Nature Has Its Say", "{thing} The bench by the pump has been seen further down the road than usual."),
        ("Everybody Accounted For", "{thing} That includes the goose."),
        ("Weather and Other Neighbours", "{thing} Those who saw it are telling it a little larger every evening."),
        ("From the Edge of the Map", "{thing} Our reader in the last house on the left would like it noted that this was foreseen."),
    ];
    Homes, 24 => [
        ("Moving Up in {town}", "A family has turned its house into a {thing}. The neighbours have been to see the stairs."),
    ];
    HeroTook, 62 => [
        ("{name} Takes to the Road", "Asked what had been packed, {name} said socks. Asked what else, {name} said more socks. We are in good hands."),
        ("A Hero for {town}", "{name} has offered to go and look at things so that the rest of us need not. This newspaper is grateful."),
        ("Boots Bought", "{name} bought good boots on Monday and was seen looking at the horizon on Tuesday."),
    ];
    HeroHome, 64 => [
        ("{name} Is Back", "The party is home: {thing}. We have heard the story four times, and the bear has grown each time."),
        ("Home From the Road", "{name} came in by the east gate with the donkey in front. Where from: {thing}. The donkey is not giving interviews."),
        ("Expedition Returns", "It went, it saw, and it came home with wet feet: {thing}. {name} has asked for soup and quiet, in that order."),
    ];
    HeroLost, 90 => [
        ("{name} Will Not Be Coming Home", "The lamp in the window was lit all the same. Nobody wants to be the one to put it out."),
        ("{name}: a Life on the Road", "The road is long, and somebody has to go first along it. The donkey came home by itself, and has been given the good hay."),
    ];
    RelicFound, 61 => [
        ("An Old Thing Turns Up", "It is this: {thing}. Scholars are arguing over how old it is. Children are arguing over who may hold it."),
        ("Found: {thing}", "The hall would like to say that it is not to be touched. The hall has touched it."),
    ];
    FirstFire, 99 => [
        ("The First Fire", "{name} has been there, and sat by it, and come back. It is quite small, we are told. We are told that it was enough."),
    ];
}

/// For the top of the page when nothing happened at all.
pub const QUIET: &[Story] = &[
    (
        "Nothing Happened",
        "It went on not happening for the whole season. Older readers say that this is what they fought for.",
    ),
    (
        "All Quiet",
        "A door banged on the second day. It has been looked into, and was the wind.",
    ),
    (
        "Season Passes Without Incident",
        "This newspaper asked everybody. A cow was mentioned, but the cow was fine.",
    ),
    (
        "Things Much as They Were",
        "Your correspondent walked the length of the town twice in search of news, and can report a pleasant walk.",
    ),
];

/// Small items for a thin page. True everywhere and always.
pub const SMALL_NEWS: &[&str] = &[
    "The clock on the hall is right again, twice a day.",
    "A hat has been found. It is a good hat. Its owner knows where to come.",
    "The goose that chased the clerk has been spoken to.",
    "The debate on whether the bridge is a bridge or a wide plank has been put off until it is dry.",
    "The largest marrow of the season has been measured by three people, with three results.",
    "The missing bucket was in the well.",
    "The choir will practise on the hill until further notice, or until the wind changes.",
    "Somebody has been leaving flowers on the statue of nobody in particular.",
    "The cat at the granary has had kittens. There are no longer any mice, or any spare hats.",
    "A stranger asked the way to somewhere better, and was told that there was nowhere.",
    "The bench by the pump has been mended by the people who sit on it.",
    "The night watch reports that the night was watched.",
    "A pie was left on a sill and is no longer there. The sill is assisting with inquiries.",
    "The potholes on the east road have been given names, in the hope that this will shame somebody.",
    "Two people of the same name have been getting each other's letters, and have become engaged.",
    "The ferry of toy boats on the pond is suspended owing to ducks.",
];

/// Small advertisements.
pub const ADS: &[&str] = &[
    "FOR SALE: Ladder, one. Slightly short. Buyer to collect from a tree.",
    "WANTED: Somebody to listen. No experience needed.",
    "LOST: One goat, brown, answers to nothing.",
    "FOUND: One goat, brown. Please hurry.",
    "FOR SALE: Wedding shoes, worn once, walked home in.",
    "LESSONS in the flute. Neighbours may apply for a refund.",
    "TO LET: Half a room, with half a view. The other half snores.",
    "WANTED: Tall person for shelf.",
    "FOR SALE: Boat. Would suit a person with a river.",
    "BONES SET, boots mended. Please say which.",
    "LOST: My temper, near the market. Do not return.",
    "WANTED: A second opinion. The first one was rude.",
    "EGGS. You know where.",
    "FOR SALE: Scarecrow, little used, too good at it. I have not been able to go into the garden.",
    "PORTRAITS while you wait. Flattery extra.",
    "WILL the person who borrowed my wheelbarrow please also borrow what was in it.",
    "FOR SALE: Bed, for one. Reason for sale: wedding.",
    "WANTED: Bed, for two.",
    "ROOFS thatched. Hats considered.",
    "SWAP: Rooster for some sleep.",
    "LOST: One key. If you find the door as well, please shut it.",
    "FOR SALE: Large pan, small dent, long story.",
    "CHOIR seeks tenor. Choir will accept anybody.",
    "WANTED: Quiet lodger for loud house, to even things out.",
    "HONEY. The bees would like it known that it was all them.",
    "FOR SALE: Map of the known world. Some of it is under the jam.",
    "DANCING taught. Bring a spare foot.",
    "TO WHOEVER keeps leaving soup on my step: thank you. More pepper.",
];

/// What everybody asks about, by season.
pub const fn forecasts(s: Season) -> &'static [&'static str] {
    match s {
        Season::Spring => &[
            "Weather: showers, with bright spells for hanging out washing, followed by showers.",
            "Weather: mild. Coats off, coats on again, colds all round.",
            "Weather: blossom, heavy at times.",
        ],
        Season::Summer => &[
            "Weather: hot. If you must work, do it slowly and near a tree.",
            "Weather: dry, and going on about it.",
            "Weather: thunder expected on the day of whatever you have planned.",
        ],
        Season::Autumn => &[
            "Weather: wind, moving your leaves to next door and next door's leaves to you.",
            "Weather: mist until noon, then the memory of mist.",
            "Weather: gold in the mornings, mud from then on.",
        ],
        Season::Winter => &[
            "Weather: snow. You will have noticed.",
            "Weather: cold enough to make friends with a cow.",
            "Weather: dark, with a chance of soup.",
        ],
    }
}

macro_rules! letters {
    ($($(#[$m:meta])* $var:ident => [$($line:literal,)+];)+) => {
        /// What a reader has written about.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Letter { $($(#[$m])* $var),+ }

        impl Letter {
            pub const ALL: &'static [Letter] = &[$(Letter::$var),+];
            pub const fn lines(self) -> &'static [&'static str] {
                match self { $(Letter::$var => &[$($line),+]),+ }
            }
        }
    };
}

letters! {
    Taxes => [
        "Dear Editor, I have paid the window tax, the door tax and the tax on complaining about them. Please find my complaint enclosed, with a coin.",
        "Dear Editor, the collector has been so often that the dog now greets nobody else. Please advise.",
    ];
    Hungry => [
        "Dear Editor, your last issue mentioned a pie. Please do not do that again.",
        "Dear Editor, I tried the recipe on page two. It called for flour. Is this satire?",
    ];
    Crowded => [
        "Dear Editor, there are nine of us and one bed. We have a rota. I am Thursday.",
        "Dear Editor, when will there be more houses? I ask from under a table, which I share.",
    ];
    Idle => [
        "Dear Editor, I am strong, willing and up early. I have now helped everybody on my street, and they have asked me to stop.",
    ];
    AtWar => [
        "Dear Editor, could the war be held a little further away? It is putting off the hens.",
        "Dear Editor, please print this for our youngest, who is with the army: we have fed your rabbit. It is enormous.",
    ];
    Glum => [
        "Dear Editor, is it just me? Yours, everybody on Pump Street.",
        "Dear Editor, I would write more often, but what would be the use.",
    ];
    Content => [
        "Dear Editor, I have nothing to complain about, and it is keeping me awake.",
        "Dear Editor, my neighbour lent me a rake without being asked. What is the world coming to? More of it, please.",
        "Dear Editor, I should like to thank whoever fixed the step. I had got used to falling, but this is better.",
    ];
    Plain => [
        "Dear Editor, there are two mistakes in your last issue. I am keeping one back until next time.",
        "Dear Editor, somebody in this house says that a tomato is a berry. Please print something to make it stop.",
        "Dear Editor, who is ringing that bell? It is me. I have found out it is me. Please disregard.",
        "Dear Editor, I have read your newspaper from front to back and then from back to front. It is better in that direction.",
        "Dear Editor, the duck is back. You will remember the duck.",
    ];
}

/// Under the births, weddings and deaths of the season.
pub const REGISTER_BORN: &[&str] = &[
    "Born this season: {n}. All of them loud.",
    "Born this season: {n}. Mothers well, fathers sitting down.",
    "Born this season: {n}. The cradle maker has taken on help.",
    "Born this season: {n}. Everybody has been told whose nose it is.",
    "Born this season: {n}. Please walk quietly on Second Street.",
];
pub const REGISTER_WED: &[&str] = &[
    "Married: {n} couples. Rice is running low.",
    "Married: {n} couples. The fiddler has bought a horse.",
    "Married: {n} couples. There is a shortage of borrowed shoes.",
    "Married: {n} couples, and most of the cake survived.",
];
/// For seasons with only one of them.
pub const REGISTER_ONE_BORN: &[&str] = &[
    "Born this season: one, and loud enough for several.",
    "Born this season: one. Everybody has been to look.",
    "Born this season: one. The whole street is walking on tiptoe.",
];
pub const REGISTER_ONE_DIED: &[&str] = &[
    "Gone from us: one. The bench by the pump has a gap in it.",
    "Gone from us: one. Please look in on the house with the single lamp.",
];
pub const REGISTER_ONE_CAME: &[&str] = &[
    "Arrived by road: one, with a bag and a good many questions.",
    "Arrived by road: one. Do say hello.",
];
pub const REGISTER_ONE_WED: &[&str] = &[
    "Married: one couple. They did not see anybody else in the room.",
    "Married: one couple. The fiddler was free that day.",
];
pub const REGISTER_DIED: &[&str] = &[
    "Gone from us: {n}. We are fewer, and we have their recipes.",
    "Gone from us: {n}. Please look in on the houses with one lamp.",
    "Gone from us: {n}. The benches seem longer.",
    "Gone from us: {n}. We are keeping their jokes.",
];
pub const REGISTER_CAME: &[&str] = &[
    "Arrived by road: {n}. Do say hello.",
    "Arrived by road: {n}. They have been told about the goose.",
    "Arrived by road: {n}. The kettle has been moved to the big stove.",
    "Arrived by road: {n}. Some of them brought chairs, which was thoughtful.",
];
pub const REGISTER_NOBODY: &str = "Births, weddings, deaths: none. Everybody stayed exactly as they were.";

/// Tells the realm that there is a new issue.
pub const GAZETTE_OUT: &str = "{name} is out: \"{thing}\".";
