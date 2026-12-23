//! What people do all day, and what they think of it.

use crate::{BuildingKind, BuildingKind as B};

pub struct JobDef {
    pub title: &'static str,
    /// Thoughts of those who work there.
    pub lines: &'static [&'static str],
}

impl JobDef {
    /// For players to read.
    pub fn word(&self) -> String {
        hm_words::known_in(crate::texts::JOB, self.title, &[])
    }
}

const fn job(title: &'static str, lines: &'static [&'static str]) -> JobDef {
    JobDef { title, lines }
}

/// Those who raise and mend buildings, and those who are looking for something to do.
pub const BUILDER: JobDef = job(
    "Builder",
    &[
        "They gave me a plan and half the nails. It is going to be half a house.",
        "You start with the walls. People get upset if you start with the roof.",
        "I carried that stone up. If they move it I am going home.",
        "The scaffold is holding, which is more than I can say for my knees.",
        "One day I will show my children this wall, and they will ask if there is lunch.",
        "The foreman says it leans. I say it is looking at the view.",
    ],
);
pub const GOVERNOR: JobDef = job(
    "Governor",
    &[
        "I moved here to be somebody, and now everybody is somebody at me.",
        "There were nine people waiting outside this morning. Eight wanted something, and one wanted to watch.",
        "I signed forty papers before noon. I think one of them was a menu.",
        "The chair is very comfortable. That is how they get you.",
        "They used to call me by my name. Now they stand up. I stood up as well, and we were all standing.",
        "I fixed the step outside the hall myself. It is the only thing all week that stayed fixed.",
    ],
);
pub const AGENT: JobDef = job(
    "Works late, will not say where",
    &[
        "I was at home all evening. Ask anybody. I have written down whom.",
        "This? This is an ordinary umbrella.",
        "I would tell you what I do, but you know what I do. The whole street brings me hats.",
        "It is mostly waiting. People think it is ropes and windows. It is waiting, near ropes and windows.",
        "I have learnt to say good morning so that nobody remembers it.",
    ],
);
/// `title` is only for those whose calling is not known.
pub const HERO: JobDef = job(
    "Hero",
    &[
        "People ask what it was like. It was wet.",
        "Children follow me about. So does a duck. I have not told the children that I am afraid of the duck.",
        "The song has me fighting a bear. It was a goose. The goose was worse.",
        "I can sleep anywhere now, except in a bed.",
        "Somebody asked me to sign a turnip today. I signed it.",
        "One hears that it calls to you, the road. It does. Mostly it calls you names.",
    ],
);
/// Those who are away with a squad or a ship.
pub const MARCHER: JobDef = job(
    "Away",
    &[
        "We have walked for two days and it is exactly the same hill.",
        "The tent leaks on my side. We tossed a coin for sides. It was my coin.",
        "I think about our door. Not even the house. Just the door, and how it sticks.",
        "Somebody in the squad can do bird calls. We have asked for fewer.",
        "My boots and I have reached an understanding. My left foot was not consulted.",
        "You would not believe how loud the quiet is, just before.",
        "I am keeping a list of everything I will eat when I am home. I am on the second sheet.",
    ],
);
pub const JOBLESS: JobDef = job(
    "Between jobs",
    &[
        "I am between jobs. It is roomy in here.",
        "I went round the workshops again. They all have my name now, and no use for it.",
        "I have tidied the shed twice. The shed has asked me to stop.",
        "Somebody has to watch the road. Nobody has said so, but somebody has to.",
        "I picked some berries. It is not a career, but it is a bowl.",
        "Other people complain about Mondays. I would like to try one.",
    ],
);

/// The trade practised in a building. Those without one fall back on something polite.
pub const fn job_in(k: BuildingKind) -> &'static JobDef {
    match k {
        B::Market => {
            const J: JobDef = job(
                "Stallholder",
                &[
                    "Three people picked up the same turnip today. I am thinking of charging for the turnip experience.",
                    "I shout the prices. If I whispered them people would think something was wrong.",
                    "The scales are honest. My thumb and I have had a talk.",
                    "Somebody paid in buttons. Good buttons, though.",
                    "The secret is to look as if you do not need to sell it.",
                ],
            );
            &J
        }
        B::Temple => {
            const J: JobDef = job(
                "Temple keeper",
                &[
                    "I light the lamps, sweep the step and listen. The step takes longest.",
                    "Someone came in to get out of the rain and stayed for an hour. That counts.",
                    "The choir has asked for a second song. We are discussing it.",
                    "People leave all sorts here. Flowers, coins, one boot.",
                    "It is very quiet in there before dawn. I would not swap it.",
                ],
            );
            &J
        }
        B::Tavern => {
            const J: JobDef = job(
                "Tavern keeper",
                &[
                    "You learn a great deal by wiping a table slowly.",
                    "I water the flowers, not the ale. I want that written down somewhere.",
                    "Everybody's last one was two ago.",
                    "Somebody left a goat here on Tuesday. It has a tab.",
                    "They sing the same song every night, and every night it has more verses.",
                ],
            );
            &J
        }
        B::Library => {
            const J: JobDef = job(
                "Scribe",
                &[
                    "I copied out a whole book about patience, and lost my temper on page nine.",
                    "Someone has been folding the corners. I will find them.",
                    "It is very quiet here. You can hear people pretending to read.",
                    "My hand hurts and I know a great deal about drainage.",
                    "A child asked for a book with everything in it. We are working on it.",
                ],
            );
            &J
        }
        B::University => {
            const J: JobDef = job(
                "Scholar",
                &[
                    "I have proved something. I am going to check it before anybody congratulates me.",
                    "My students ask why. I used to encourage it.",
                    "We argued about the moon until it came up, and then we argued with it.",
                    "I am nearly certain, which in my line of work is showing off.",
                    "I have forgotten my own hat inside a book.",
                ],
            );
            &J
        }
        B::Theatre => {
            const J: JobDef = job(
                "Player",
                &[
                    "I am the third tree. It is a better part than it sounds.",
                    "I died very well last night. My mother cried, and she knows how it ends.",
                    "They threw a tomato. It was ripe. I choose to take that as a compliment.",
                    "The crown is tin, the throne is a barrel, and for two hours nobody minds.",
                    "I know every line. The trouble is knowing which play.",
                ],
            );
            &J
        }
        B::Bathhouse => {
            const J: JobDef = job(
                "Bath keeper",
                &[
                    "Without their hats on you cannot tell a judge from a cobbler. It is good for both.",
                    "The water is hot, the towels are dry, and somebody is singing in the steam again.",
                    "I have the wrinkliest fingers in the realm.",
                    "People tell you things in hot water. I pour more hot water.",
                ],
            );
            &J
        }
        B::Healer => {
            const J: JobDef = job(
                "Healer",
                &[
                    "Most things get better by themselves. I make soup so that they feel hurried.",
                    "I prescribed rest. My patient rested on a ladder.",
                    "It tastes dreadful because it works. Also because of the nettles.",
                    "I washed my hands again. People laugh, and then they do not get ill.",
                    "Nobody comes to tell me they feel fine. I should like that, once.",
                ],
            );
            &J
        }
        B::Forager => {
            const J: JobDef = job(
                "Forager",
                &[
                    "The red ones you eat, the other red ones you do not. That is most of the job.",
                    "I know a place for mushrooms. No, I am not going to tell you.",
                    "A squirrel and I have come to an arrangement.",
                    "I went out for berries and came back with berries. It was a good day.",
                    "My basket is full and so, I am sorry to say, am I.",
                ],
            );
            &J
        }
        B::HuntingLodge => {
            const J: JobDef = job(
                "Hunter",
                &[
                    "I sat behind a bush for nine hours. The deer sat behind the next one. We both had sandwiches.",
                    "You learn to walk without making a sound. My family has asked me to stop doing it indoors.",
                    "There is an old stag up there. We have looked at each other twice now. I waved.",
                    "The dog does the smelling, I do the remembering, and nobody does the talking. Lovely.",
                ],
            );
            &J
        }
        B::ForesterLodge => {
            const J: JobDef = job(
                "Forester",
                &[
                    "I plant them, and the woodcutters cut them. We have lunch together, but we do not discuss it.",
                    "That oak is mine. It is as high as my knee. I will not be here for the good part, and I do not mind.",
                    "You have to talk to them while they are small. After that they have heard it all.",
                    "Forty saplings this morning. I gave them names until I got to Kevin.",
                ],
            );
            &J
        }
        B::FireWatch => {
            const J: JobDef = job(
                "Fire watcher",
                &[
                    "I look at everything until it is not on fire. So far, so good.",
                    "Three false alarms, and two of them were sunsets.",
                    "People only remember us when it is hot. I polish the bell anyway.",
                ],
            );
            &J
        }
        B::Fishery => {
            const J: JobDef = job(
                "Fisher",
                &[
                    "It was this big. My arms are not long enough to tell you properly.",
                    "You sit very still and think of nothing. I have a gift for it.",
                    "The cat meets me at the door now. It used to be the children.",
                    "I smell of fish. In here everyone smells of fish. It is called company.",
                    "The one that got away has a family by now, I expect.",
                ],
            );
            &J
        }
        B::Farm => {
            const J: JobDef = job(
                "Farmhand",
                &[
                    "The barley is up to my knee. I have started standing next to it with some pride.",
                    "Turnips do not thank you. I have made my peace with that.",
                    "I had a word with the crows. They had several words back.",
                    "There is a right time to plant beans, and four people who each know when it is.",
                    "The scarecrow has a better coat than I have.",
                    "It is honest work. I have looked for the dishonest kind, but it is all the same field.",
                ],
            );
            &J
        }
        B::Pasture => {
            const J: JobDef = job(
                "Shepherd",
                &[
                    "One of the sheep looks at me as though I owe it something.",
                    "I count them to stay awake. It does not work the way you would hope.",
                    "The dog does the running, I do the leaning. We are a good team.",
                    "Forty went up the hill and forty-one came down. I have decided not to ask.",
                    "You would be surprised how much a sheep can say with one ear.",
                ],
            );
            &J
        }
        B::LumberCamp => {
            const J: JobDef = job(
                "Woodcutter",
                &[
                    "I tell the tree first. It seems only polite.",
                    "You shout when it falls, and then you find out who was listening.",
                    "There is always one branch that waits until you look up.",
                    "I planted two for the one I took. My grandchildren can argue with them.",
                    "My axe has had two new heads and three new handles. Good axe. Had it for years.",
                ],
            );
            &J
        }
        B::Quarry => {
            const J: JobDef = job(
                "Quarrier",
                &[
                    "We make big stones into small ones. Then somebody else makes them big again. It is a living.",
                    "There was a shell in the rock today, a long way from any beach. I put it in my pocket.",
                    "I have not seen my own boots since spring. I assume they are under the dust.",
                    "The trick is to listen to it. Mostly it says no.",
                    "I hit that rock four hundred times. On the last one it pretended it had been ready all along.",
                ],
            );
            &J
        }
        B::ClayPit => {
            const J: JobDef = job(
                "Clay digger",
                &[
                    "It gets in the ears. Nobody tells you that when you start.",
                    "I made a small clay horse at noon. It is drying behind the shed. Do not tell the foreman.",
                    "My boots weigh twice as much going home.",
                    "People say it is only mud. It takes offence.",
                ],
            );
            &J
        }
        B::Mine => {
            const J: JobDef = job(
                "Miner",
                &[
                    "I know what the weather was this morning. After that I am guessing.",
                    "The canary and I both like to be out by six.",
                    "Somebody carved a name down there before any of us were born. We leave it alone.",
                    "It is warm in winter and cool in summer, and dark in both.",
                    "I found something shiny. It was my own lamp, in a puddle.",
                ],
            );
            &J
        }
        B::Windmill => {
            const J: JobDef = job(
                "Miller",
                &[
                    "When it blows I work, and when it does not I look at the sky and am rude to it.",
                    "I have been white since breakfast. Children think I am old.",
                    "The stones are singing nicely today. If they stop, run.",
                    "Everyone thinks the miller cheats. I have the honest sort of thumb.",
                ],
            );
            &J
        }
        B::Sawmill => {
            const J: JobDef = job(
                "Sawyer",
                &[
                    "I still have ten fingers. In this trade that is a boast.",
                    "Planks. In the end it is all planks.",
                    "There is sawdust in my bed, and I have never once taken the saw to bed.",
                    "I can tell you what kind of tree it was with my eyes shut. I would rather not work with my eyes shut.",
                ],
            );
            &J
        }
        B::Brickworks => {
            const J: JobDef = job(
                "Brickmaker",
                &[
                    "Every one of them is the same. I am rather proud of that, and rather tired of it.",
                    "I put my thumbprint in one. Somebody will live behind it and never know.",
                    "The kiln has moods. Today it is sulking.",
                    "I dreamt of bricks. They were very well stacked.",
                ],
            );
            &J
        }
        B::Smelter => {
            const J: JobDef = job(
                "Smelter",
                &[
                    "When it runs, it runs like the sun has sprung a leak. I never get tired of it.",
                    "My eyebrows come and go.",
                    "It is hot. You will want me to say more, but that is most of it.",
                    "You can tell when it is ready by the colour. You can tell when it is too ready by the shouting.",
                ],
            );
            &J
        }
        B::Toolsmith => {
            const J: JobDef = job(
                "Smith",
                &[
                    "I made a hammer today, with a hammer. Somebody must have made the first one with a rock and an attitude.",
                    "They come back when it breaks. So far nobody has come back.",
                    "It is all in the wrist, and then it is all in the shoulder, and then it is bedtime.",
                    "I like the sound of it. My neighbours like the sound of it from further away.",
                    "Everyone wants a tool. Nobody wants to hold the other end.",
                ],
            );
            &J
        }
        B::Weaver => {
            const J: JobDef = job(
                "Weaver",
                &[
                    "Over, under, over, under. If I stop to think about it I forget how.",
                    "That is my cloth going past on somebody I do not even like.",
                    "I put one red thread in every bolt. Nobody has noticed. I will know them when they do.",
                    "The loom is older than I am, and creaks in the same places.",
                ],
            );
            &J
        }
        B::Brewery => {
            const J: JobDef = job(
                "Brewer",
                &[
                    "It has to be tasted. People think that is the good part. It is at six in the morning.",
                    "I sing to the barrels. The ones by the door get the better songs.",
                    "It will be ready when it is ready. I have said so to eleven people today.",
                    "Everybody is my friend on the last day of the week.",
                ],
            );
            &J
        }
        B::Armory => {
            const J: JobDef = job(
                "Armourer",
                &[
                    "I make them well, and I hope they are never needed. It is an odd way to feel about your work.",
                    "They want it sharper. I want them to want a nice gate.",
                    "I made a sword today. My youngest asked if it was for cheese.",
                    "Somebody I know will be carrying that. I went over it twice more.",
                ],
            );
            &J
        }
        B::Mint => {
            const J: JobDef = job(
                "Coiner",
                &[
                    "I make a thousand coins a day and take home six.",
                    "They count us in and they count us out, and they look at our shoes.",
                    "The face on it is supposed to be our ruler. I did my best with the chin.",
                    "After a while it is just small round metal. Then you go shopping, and it all comes back to you.",
                ],
            );
            &J
        }
        B::Dock => {
            const J: JobDef = job(
                "Docker",
                &[
                    "Today it was crates of something that sneezed.",
                    "I have never been to sea. I have carried most of it, though.",
                    "The captains all say the same thing: careful with that. It is always the heavy one.",
                    "Gulls have my lunch. It is an arrangement they made.",
                ],
            );
            &J
        }
        B::TradingPost => {
            const J: JobDef = job(
                "Factor",
                &[
                    "I can say good morning in five languages and too expensive in nine.",
                    "Someone walked for twenty days to sell me a spoon. I bought the spoon.",
                    "The road brings everything here sooner or later. Mostly later, and slightly bent.",
                    "I keep the ledger. The ledger keeps me up.",
                ],
            );
            &J
        }
        B::GrandCathedral => {
            const J: JobDef = job(
                "Verger",
                &[
                    "It takes a whole morning to dust the front half.",
                    "I dropped a spoon in there last week. It is still echoing.",
                ],
            );
            &J
        }
        B::Barracks | B::ArcheryRange | B::Stable | B::SiegeWorkshop => {
            const J: JobDef = job(
                "Drill hand",
                &[
                    "I hold the target. People are very careful to thank me.",
                    "They march up and they march down. The grass has given up.",
                ],
            );
            &J
        }
        _ => {
            const J: JobDef = job(
                "Keeper",
                &[
                    "Somebody has to look after it. It turns out to be me.",
                    "I sweep it, I lock it, I unlock it. It has been very patient with me.",
                    "People ask what I do. I say I keep it. They ask from what.",
                ],
            );
            &J
        }
    }
}

/// What stands in place of a trade for those who have none.
pub const TODDLER: &str = "Very small and very busy";
pub const SCHOOL_AGE: &str = "Child, fully occupied";
pub const HELPER: &str = "Helping hand";
pub const RETIRED: &str = "Retired, more or less";
/// `{thing}` is the kind of squad.
pub const MARCHING: &str = "Away with the {thing}";
/// Younger ones do not help out anywhere.
pub const HELPING_AGE: u32 = 9;
/// `{thing}` is the kind of house.
pub const LIVES_IN: &str = "{thing} in {town}";
pub const LODGES: &str = "A bed at the hall of {town}";
pub const SLEEPS_ROUGH: &str = "No roof at the moment";
pub const ON_THE_ROAD: &str = "Under canvas";
