//! What goes through people's heads. The simulation decides which of these is true for somebody right now; the lines only
//! say it. Everyone speaks for themselves here, so everything is in the first person.

use super::Nature;

macro_rules! cues {
    ($($(#[$m:meta])* $var:ident => [$($line:literal,)+];)+) => {
        /// Something in somebody's life that is worth a thought.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Cue { $($(#[$m])* $var),+ }

        impl Cue {
            pub const ALL: &'static [Cue] = &[$(Cue::$var),+];
            pub const fn lines(self) -> &'static [&'static str] {
                match self { $(Cue::$var => &[$($line),+]),+ }
            }
        }
    };
}

cues! {
    Hunger => [
        "I dreamt about bread. Just bread, sitting there, not in any hurry.",
        "Supper was hot water with an opinion.",
        "We are saving the last onion. We take turns looking at it.",
        "The children have stopped asking what is for supper. I preferred it when they asked.",
        "I boiled the belt. It was a good belt, too.",
        "Somebody said the word cheese in the street and four of us stopped walking.",
    ];
    Homeless => [
        "I sleep behind the hall. It has a good roof, about nine feet to my left.",
        "They say a house is being built. I have started being very nice to the builders.",
        "My bed is a cart. If anyone needs the cart I am in trouble.",
        "There is a dry spot under the market awning, and there are six of us who know about it.",
        "I would like a door. I would not even need to shut it.",
    ];
    HarshTaxes => [
        "The collector took the coin, and then looked at the purse as well.",
        "I sneezed, and somebody wrote it down.",
        "We used to have two candlesticks. Now we have a receipt.",
        "They say the taxes are for our own good. My own good used to be in a jar on the shelf.",
        "I have started hiding things from myself, in case I am asked.",
        "If they tax the chairs we will stand. We have talked about it.",
    ];
    HighTaxes => [
        "One for me, one for the hall, one for the hall. I think I see the trouble.",
        "I do not mind paying. I mind that they whistle while they count.",
        "The hall has a new carpet, I hear. I expect I know some of it.",
        "I worked until noon today for the collector. It was a pleasure to meet myself after lunch.",
    ];
    NoTaxes => [
        "The collector came by, had a cup of something and went away again. I keep checking my pockets.",
        "No taxes! I am not saying anything. I do not want to draw attention to it.",
        "I found a coin and it was still mine in the evening.",
        "Somebody up there has forgotten to charge us. Walk softly.",
    ];
    NewHouseOfWorship => [
        "They have finished the {thing}. I went in to look and came out an hour later, feeling folded properly.",
        "I can hear the bell from the {thing} now. It makes the washing-up feel important.",
        "The new {thing} smells of beeswax and wet paint. I like it. I sat at the back.",
        "The new {thing} has a step just where you do not expect it. We are all very humble by the time we sit down.",
    ];
    NewTavern => [
        "A tavern, at last. I only went in to look at the ceiling. It is a very good ceiling.",
        "There is somewhere to be in the evenings now. I have been there every evening, to make sure.",
        "They have opened the tavern. My neighbour has already told three stories, and two were mine.",
    ];
    NewWell => [
        "There is a well at the end of the street. My shoulders have written it a letter of thanks.",
        "I had four baths' worth of water before breakfast, and did not walk a mile for any of it.",
        "The new well is lovely. You hear everything there. Oh, and there is water.",
    ];
    NewMarket => [
        "The market is open. I went for eggs and came back with a bell, a rope and no eggs.",
        "You can buy a pineapple now. Nobody knows what to do with it, but you can buy one.",
        "I haggled for an hour over a spoon. I have never felt so alive.",
    ];
    NewSchoolhouse => [
        "They have built a {thing}. My youngest corrected my spelling, and I did not know I had any.",
        "I have been to the new {thing}. I only touched the outsides of the books, but it is a start.",
        "Since the {thing} opened the children ask why. I used to know everything.",
    ];
    NewPlayhouse => [
        "I went to see a play. Everyone died, and then they all came out and bowed. I was so relieved.",
        "The new theatre is marvellous. I cried at the sad one and at the price of the nuts.",
    ];
    NewHealer => [
        "We have a healer now. I went about my knee and learnt about my whole leg.",
        "There is a healer down the road. I feel better just knowing which door it is.",
    ];
    NewBaths => [
        "I have been to the baths. I had no idea I was that colour.",
        "There is a bathhouse now. After eleven years of marriage we have found out that we both have freckles.",
    ];
    NewWonder => [
        "I walked past {thing} on the way to work, and then I walked past it again, and was late.",
        "People will come from miles away to look at {thing}. I look at it while I hang out the washing.",
        "I helped to carry one of the stones of {thing}. I will not tell you which. I will hint.",
        "My grandchildren will be bored by {thing}. That is how you know it is finished.",
    ];
    Spring => [
        "Everything is coming up at once, including my in-laws.",
        "There is blossom on the path. I went around it. It took a while.",
        "The windows are open and you can hear what everybody thinks.",
        "I have put the winter blankets away. It will snow tomorrow, and you may blame me.",
    ];
    Summer => [
        "Too hot to argue. We have agreed to pick it up again in the autumn.",
        "I sat in the shade for a moment, and it is now evening.",
        "The nights are so light that the cockerel has given up guessing.",
        "Everyone is outside. I had forgotten we had this many people.",
    ];
    Autumn => [
        "The apples are in. So is the one with the worm. We are all friends now.",
        "I like the smell of it. Smoke and leaves, and somebody's jam catching.",
        "The geese went over this morning, complaining. I know how they feel, but I am staying.",
        "I have stacked the wood. It is the most beautiful thing I have ever made, and I am going to burn it.",
    ];
    Winter => [
        "I went outside. It was a mistake, and I have come back in to tell you.",
        "We are down to the wide end of the woodpile.",
        "The bucket has frozen to the step, and the step has frozen to the dog's dish. The dog is watching to see how it ends.",
        "It gets dark so early that I have had supper twice.",
        "There is nothing to do but mend things and tell stories, and we have run out of things to mend.",
        "My breath got to the market before I did.",
    ];
    Rain => [
        "It is raining. I know, because it is raining on me.",
        "There is a drip in the corner. We have put a bowl under it, and named the bowl.",
        "The ducks have taken over the lane. They are better at it.",
    ];
    Storm => [
        "The shutters are banging. One of us will have to get up, and I have decided that I am asleep.",
        "That was thunder. The cat says it was the end of the world, and has gone under the bed to wait.",
    ];
    War => [
        "They say {realm} started it. I expect that in {realm} they say the same about us.",
        "Every time somebody knocks I look at the coat on the hook, and then I open the door.",
        "I do not know anyone in {realm}. It seems an odd way to be introduced.",
        "The young ones are singing marching songs. I remember the tune. I remember the last verse, too.",
        "We are at war with {realm}. I still have a very good pan from there, and I am not giving it back.",
    ];
    WarWeary => [
        "I would like this war to end before I have to learn any more place names.",
        "There used to be five at that table in the tavern. They still keep the chairs.",
        "It has gone on so long that the children play at peace.",
        "Every bell I hear, I count.",
    ];
    ChildAway => [
        "{name} is out there with the {thing}. I leave the lamp on. It is a waste of oil, and I leave it on.",
        "{name} writes that the food is terrible. That means things are all right. It is when they praise the food that you worry.",
        "I have knitted {name} a scarf. By the time it gets there it will be summer, but it is a long scarf.",
    ];
    PartnerAway => [
        "{name} is away with the {thing}. I have the whole bed now and I sleep on the edge of it.",
        "I told {name} to be careful. It was a silly thing to say to somebody holding a spear, but I said it twice.",
        "I still make too much soup. {name} always had seconds.",
    ];
    Raided => [
        "They came over the hill shouting. I have never shut a door so politely and so fast.",
        "The raiders took the good pan. They left the bad one. That was the part that hurt.",
        "We are mending the fence again. It is mostly mends by now.",
        "I hid in the cellar with the pickles. We have both come up a little sour.",
    ];
    /// `{thing}` is a danger from the wild, in lower case and possibly several.
    WildComing => [
        "They are talking of the {thing} at the pump. I have carried the good chair upstairs, and there is no upstairs.",
        "The birds have gone quiet. My aunt says it is because of the {thing}. My aunt says that about most things, but she has packed.",
        "We are getting ready for the {thing}. I have filled every bucket, and then I drank one, out of nerves.",
        "I am not worried about the {thing}. I am just standing in this doorway because I like it.",
    ];
    WildHere => [
        "My hat went with the {thing}. I would like the hat back, but I am not going to ask.",
        "I had never seen the {thing} up close. I have now, and I do not need to again.",
        "Everyone is helping everyone. It took the {thing} to find out who has a spare rope.",
        "We are sitting out the {thing} in the kitchen, singing. It is not helping, but it is louder.",
    ];
    Governor => [
        "{name} runs the town now. I voted for the goose, but nobody asked me either way.",
        "I met {name} in the street. We nodded. I have been thinking about that nod all day.",
        "They say {name} works late. The lamp is on, at any rate.",
        "{name} asked me how I was, and then waited for the answer. I had nothing prepared.",
        "Whatever you think of {name}, the potholes have stopped getting bigger.",
    ];
    NoGovernor => [
        "Nobody is running {town}. It is going rather well.",
        "They say we are to have a governor one of these days. We have dusted the chair.",
        "Who is in charge here? I ask because I have a complaint, and it is getting stale.",
    ];
    Faithful => [
        "I went to sit with {faith} this morning. Nothing happened. That is what I go for.",
        "We follow {faith} in this house. It is mostly a matter of lighting things and being kind.",
        "I said a few words to the ceiling last night. I had the feeling it was {faith} listening, or the lodger.",
        "People ask why I follow {faith}. I say, have you tried the buns?",
    ];
    OddOneOut => [
        "Most of the street follows {other}. I follow {faith}. We all still borrow the same ladder.",
        "I am the only one on this side of the road who keeps to {faith}. It is very quiet, and I get all the candles.",
        "They keep telling me about {other}. I nod. I tell them about {faith}. They nod. It is a very restful quarrel.",
    ];
    Faithless => [
        "I do not follow anything in particular. If it follows me, that is its own business.",
        "People have started singing on the hill. I do not know what about, but they are in tune.",
    ];
    Fervour => [
        "They are quite firm about {faith} in the hall these days. I liked it better when it was only a nice idea.",
        "There is a list now of who came and who did not. I came. I also saw the list.",
    ];
    Sickness => [
        "Do not come any closer. I am being considerate.",
        "Half the street is coughing, and the other half is holding its breath.",
        "I have had the soup, and the other soup, and the thing they said was not soup.",
        "We leave bread on the step and knock and run. I have never been so glad to be so rude.",
    ];
    Festival => [
        "I danced. I would like you to hear it from me first.",
        "I have ribbon in places I will be finding ribbon until autumn.",
        "The fiddler has not stopped since yesterday. I do not think anyone has told the fiddler.",
        "I won a pie. I came second, but the winner is asleep.",
    ];
    NoWell => [
        "It is a long way to clean water. I am very strong in one arm.",
        "We drink from the ditch and call it the stream.",
    ];
    NoTavern => [
        "In the evenings we look at the fire. Last week somebody turned it over, and we talked about that for days.",
        "There is nowhere to go of an evening. We go there anyway, and stand about.",
    ];
    NoHealer => [
        "There is no healer near here, so when something hurts we give it a name and wait.",
        "My tooth hurts. My neighbour has offered a string and a door. I am trying to like my tooth.",
    ];
    NoShrine => [
        "I should like somewhere quiet to say thank you. At the moment I say it to the well.",
        "There is nowhere to light a candle for anybody. I put one in the window.",
    ];
    Grand => [
        "We have seven windows. I go from one to the next. It takes the whole morning, if I do it properly.",
        "The house has a room we do not know what to do with. We have put a chair in it and are waiting.",
        "My mother was born in a hut. I am standing on a rug, talking to you about it.",
    ];
    Hut => [
        "It is one room, so I always know where everything is, and everyone.",
        "The roof leaks, but only in the one place, and we have grown fond of it.",
        "It is a small house. You have to go outside to change your mind.",
    ];
    WaitingFor => [
        "There is no {thing} to work with. We have swept the floor. We have swept it again. It is beginning to wear.",
        "We are waiting for {thing}. I have learnt to juggle.",
        "No {thing}, no work. The boss has started telling us about their childhood.",
    ];
    StoresFull => [
        "The stores are full, so we have stopped. I have never been told off for working too well before.",
        "There is so much {thing} that nobody knows where to put it. I offered my kitchen, and wish I had not.",
    ];
    Treasury => [
        "They say the treasury is empty. I said, have you looked under the cushions? They had.",
        "The clerk asked if I could be paid in gratitude. I asked if the baker takes it.",
    ];
    Merry => [
        "I woke up, and nothing was wrong. I lay there for a while, checking.",
        "It is a good time to live here. I would not say so out loud, or somebody will write it down.",
        "I hummed all the way home. Two people asked me what I had done.",
        "If this is what it is like, I will have some more of it.",
        "I would not live anywhere else. I have thought about it, and it was a very short thought.",
    ];
    Miserable => [
        "I am not one to complain. I have a cousin for that, and we are both at it full time.",
        "Nobody sings at the pump any more. They just pump.",
        "I have started looking at the road. Only looking.",
        "It used to be better. I have been saying so for years, but now it is true.",
    ];
    Newcomer => [
        "I have only just come. I have learnt four names, and I am using them on everyone.",
        "Where I come from we did it the other way round. I have stopped saying so, because of the faces.",
        "I still turn left out of the door. There used to be a river there.",
        "It is a nice town. Nobody has shouted at me yet. I may have to go first.",
    ];
    Newlywed => [
        "{name} and I have been married for a fortnight, and have already had the argument about the window.",
        "I said good morning to {name}, and then I remembered that I get to do it tomorrow as well.",
        "{name} hums when cooking. I knew that before. I did not know how much.",
    ];
    LongMarried => [
        "{name} and I have run out of things to say. It is lovely. We just sit there.",
        "I asked {name} for the salt before I had opened my mouth. That is all I know about love.",
        "{name} still thinks I do not know about the good biscuits.",
    ];
    Widowed => [
        "I turned round to tell {name} something. I do that.",
        "I still sleep on my own side. {name} would only complain.",
        "I kept the hat. {name} hated that hat. I wear it when I want to be told off.",
    ];
    LostSomeone => [
        "I went past {name}'s door this morning. Somebody has watered the flowers. I do not know who.",
        "People have stopped lowering their voices about {name}. I am glad, and I am not.",
        "I found one of {name}'s gloves behind the chest. I have not decided where it goes.",
    ];
    NewParent => [
        "{name} is here! Very small, very loud, and in charge of everything.",
        "I have not slept since {name} was born. I am so happy that I put the bread in the cradle.",
        "{name} has my nose. I had hoped somebody would take it.",
    ];
    Parent => [
        "{name} asked me where the sun goes. I said it goes to bed. {name} said, whose bed? So that was my evening.",
        "{name} has outgrown those boots again. I am thinking of buying the next pair as boats.",
        "I said no, and {name} asked the wall, and the wall apparently said yes.",
        "{name} can write a whole name now. It is somebody else's name, but still.",
    ];
    ParentOfGrown => [
        "{name} came round and fixed the gate. I had broken it on purpose. It had been a week.",
        "{name} is taller than me now, and still asks where the spoons are.",
        "I told {name} exactly what to do. {name} did something else, and it worked. I am not going to say anything.",
    ];
    Friends => [
        "The {family} lot next door brought round a pie. We are bringing round a bigger one. I do not know where this ends.",
        "We have the {family} household over on rest days. It is loud, and somebody always sits on the cat.",
        "If you want to know who your friends are, move a wardrobe. It was the {family} people who came.",
    ];
    Feud => [
        "I have nothing to say about the {family} family. Sit down, this will take a while.",
        "The {family} lot looked at our hedge again. Looked at it.",
        "Our families have not spoken since the business with the ladder. I do not remember the business. I remember the ladder.",
        "I crossed the road so as not to meet anyone called {family}. So did they. We met in the middle.",
    ];
    Famous => [
        "People point me out to visitors. I have started to walk as if I were being pointed out.",
        "Somebody named a pig after me. It is a very good pig, so I have let it go.",
        "They want me to say a few words. I only have the few, and I need them.",
    ];
    Followed => [
        "I have the odd feeling that somebody in the hall takes an interest in me. I have combed my hair.",
        "The ruler asked after me by name. I have been standing up straight ever since. It is exhausting.",
    ];
    Taken => [
        "There is a new flag on the hall. The washing goes out just the same.",
        "Yesterday we were the enemy. Today we have been asked to queue on the left.",
        "They have renamed nothing so far. We are all rather touched.",
    ];
    LostHome => [
        "I still have the key to a house that is not there. It is a good key.",
        "Everything smelled of smoke for a week. Then only I did, and then only the kettle.",
    ];
    NewHome => [
        "We have moved! There is a cupboard I cannot find the back of.",
        "I woke up and did not know the ceiling. Then I remembered that it was ours.",
    ];
    OldSoldier => [
        "I was a soldier once. I still wake up early. There is nobody to tell me to, but I do.",
        "The rain gets into the shoulder. The other shoulder thinks that is very funny.",
    ];
    Elder => [
        "I remember when this was all fields. I never liked it. There was nowhere to sit down.",
        "They offered me a seat. I took two, for later.",
        "I am the age my mother was when I thought she was old. She was not old. I should have asked her more questions.",
        "Everything aches, but in a friendly way, like a house settling.",
        "The young people walk so fast. I let them. Somebody has to arrive afterwards and hear how it was.",
    ];
    Child => [
        "I found a frog and it is my best friend and it lives in the good bowl.",
        "When I am big I am going to be a horse.",
        "I can count to a hundred, but I have not needed to yet.",
        "I am not lost. I know exactly where I am. I do not know where everyone else is.",
        "I ate a beetle for a bet. It was a small bet. It was not a small beetle.",
        "Nobody will tell me what the clouds are for.",
    ];
    LittleHelper => [
        "I am helping. They said I could help if I stood over there. I am standing over there very hard.",
        "They let me carry the small one. I dropped it, but I dropped it in the right place.",
        "I have a job, like a grown-up. I am already looking forward to when I can stop.",
    ];
    Baby => [
        "Ba.",
        "(A long look, a small sneeze, and then sleep.)",
        "Da! Da. Goose.",
    ];
}

impl Nature {
    /// What they think about when nothing in particular is going on.
    pub const fn lines(self) -> &'static [&'static str] {
        match self {
            Nature::Cheerful => &[
                "I said good morning to eleven people and nine said it back. The other two are for tomorrow.",
                "It might rain, and then there will be puddles. It might not, and then it will be dry. You cannot lose.",
                "I like this town. I even like the smell by the tannery. It is our smell.",
                "Somebody told me to cheer up. I said I could not get any further up.",
            ],
            Nature::Gloomy => &[
                "It is a fine day. We will pay for that.",
                "People say things could be worse, as though that were good news.",
                "I have been expecting something dreadful all week. It is late, and I call that rude.",
                "The glass is half full. Of something. I would not drink it.",
            ],
            Nature::Stubborn => &[
                "They told me the short way is quicker. I have been taking the long way for nine years, to prove a point.",
                "I am willing to be persuaded. Nobody has managed it yet, but I am willing.",
                "I said I would not move, and the queue has gone around me. I call that a victory.",
                "I was wrong once. I went back and changed the thing.",
            ],
            Nature::Nosy => &[
                "I do not listen at doors. I stand near them, thinking.",
                "They have new curtains across the way. New. On what they earn.",
                "I only asked where they were going, with whom, and whether it was allowed.",
                "I know something about the cobbler. I would never repeat it more than once to each person.",
            ],
            Nature::Dreamy => &[
                "I was going somewhere. It will come to me. I like it here, meanwhile.",
                "There was a cloud like a ladle this morning. Nobody else saw it. I feel I have to look after it.",
                "I put salt in the tea and tea in the soup. It was nearly an idea.",
                "What if the river is standing still, and it is us?",
            ],
            Nature::Thrifty => &[
                "I have mended this shirt so often that the first shirt has left.",
                "A candle has two ends. I have been thinking about that.",
                "I got a good price on a hat. I do not need a hat. I need the price.",
                "There is a drawer in our house for string that is too short to use. It is nearly full.",
            ],
            Nature::Proud => &[
                "I do not wish to boast, but I do wish that somebody would.",
                "I had my boots polished and then it rained. I walked home on the inside of my feet.",
                "I was asked for my opinion. I had brought several.",
                "My family has lived here since before it was here.",
            ],
            Nature::Gentle => &[
                "There was a bee on the sill. We waited for it to finish.",
                "I said sorry to the door. It seemed upset.",
                "I left the last piece. Somebody will come in who needs it to be there.",
                "The old dog cannot do the step any more, so I have moved the step.",
            ],
            Nature::Prickly => &[
                "I am perfectly friendly. People just will not be told.",
                "Somebody smiled at me. I am trying to find out why.",
                "If you want to know what I think, you will have to ask. If you ask, I am busy.",
                "I do not hold grudges. I have a shelf for them.",
            ],
            Nature::Curious => &[
                "I wanted to know what was inside it. Now everybody knows.",
                "If you drop a turnip and a hat off the hall at once, somebody shouts at you.",
                "Why is it called a town hall, if the town will not fit?",
                "I followed an ant for an hour. It was very well organised, and then it was not.",
            ],
            Nature::Shy => &[
                "Somebody waved. I waved back. It was for the person behind me. I have to move house.",
                "I had a very good answer. I had it on the way home.",
                "I like the market best just before it opens.",
                "I did say something. I said it quite loudly, for me.",
            ],
            Nature::Loud => &[
                "I TOLD them it was a secret.",
                "They have asked me to stand at the back of the choir. The back of the hill, actually.",
                "I only whispered it! It is not my fault if the harbour has ears.",
                "People say they always know when I am home. I say, good!",
            ],
            Nature::Patient => &[
                "It will be along. Things generally are.",
                "I planted a walnut. I shall want that in about twenty years.",
                "The queue moved. Then it moved back. I met some nice people.",
                "My uncle has been telling the same story since spring. I think I know where it is going.",
            ],
            Nature::Reckless => &[
                "It was only a small roof, and I nearly made it.",
                "They said nobody had ever done it. Now I know why, and my ankle knows too.",
                "You do not know how deep a pond is until you have been told not to.",
                "I bet I could carry that. I bet you your lunch.",
            ],
            Nature::Tidy => &[
                "The woodpile was a disgrace. I have done ours, and then I did next door's, before they woke up.",
                "I put my tools in order of size. Then in order of merit.",
                "There is one crooked shingle on the hall. One. I walk past with my eyes shut.",
                "I like it when it snows. For one morning it all matches.",
            ],
            Nature::Hungry => &[
                "Is that bread? I smell bread. If it is not bread, do not tell me.",
                "I have had breakfast, and the other breakfast, and now I am waiting for lunch to make up its mind.",
                "I am not fat. I am ready for winter.",
                "They asked what I would save from a fire. I said the ham. They said I have children. I said, they can carry the ham.",
            ],
        }
    }
}
