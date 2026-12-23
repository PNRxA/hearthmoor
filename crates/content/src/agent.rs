//! Agents: a handful of discreet people and the errands they run in other realms.

kinds! {
    /// What an agent can be sent to do. The last is done at home.
    Mission in "errand of an agent" {
        Watch = "watch", "Keep Watch";
        Borrow = "borrow", "Borrow an Idea";
        Purse = "purse", "Lift a Purse";
        Unrest = "unrest", "Start a Rumour";
        Sabotage = "sabotage", "Loosen a Cog";
        Guard = "guard", "Stand Guard";
    }
}

pub struct MissionDef {
    pub desc: &'static str,
    /// What comes of it, in plain words.
    pub gain: &'static str,
    /// Chance for a beginner in a town where nobody is looking.
    pub odds: f32,
    /// Seconds of work once there. 0 for those that go on until the agent is called home.
    pub secs: u32,
    /// Gold for the road.
    pub cost: f32,
    /// Somebody loses by it. Such errands are held back by truces, and by how lately the victim was visited.
    pub harmful: bool,
}

impl Mission {
    pub const fn def(self) -> &'static MissionDef {
        const T: &[MissionDef; Mission::COUNT] = &[
            MissionDef {
                desc: "Take a room with a view, order soup, and stay for weeks.",
                gain: "The town stays in sight until the agent is called home or found out",
                odds: 0.85,
                secs: 0,
                cost: 10.0,
                harmful: false,
            },
            MissionDef {
                desc: "Sit at the back of the lecture. Nod. Write everything down.",
                gain: "Knowledge towards something they know and you do not. They keep theirs",
                odds: 0.62,
                secs: 60,
                cost: 25.0,
                harmful: false,
            },
            MissionDef {
                desc: "The treasury has a back door, and the back door has a cat flap.",
                gain: "A twelfth of their gold, up to a limit that grows with their age",
                odds: 0.55,
                secs: 45,
                cost: 25.0,
                harmful: true,
            },
            MissionDef {
                desc: "Tell one person, in confidence, and ask them to keep it to themselves.",
                gain: "-5 happiness in their realm for a day",
                odds: 0.52,
                secs: 60,
                cost: 25.0,
                harmful: true,
            },
            MissionDef {
                desc: "Every machine has a pin that does nothing. This is not that pin.",
                gain: "One workshop needs mending, and their workshops make 12% less for a day",
                odds: 0.48,
                secs: 75,
                cost: 30.0,
                harmful: true,
            },
            MissionDef {
                desc: "Lean on a wall at home and notice who else is leaning on it.",
                gain: "Foreign agents have a harder time in this town, and a somewhat harder one in the others",
                odds: 1.0,
                secs: 0,
                cost: 0.0,
                harmful: false,
            },
        ];
        &T[self as usize]
    }
    /// Done in towns of other realms.
    pub const fn abroad(self) -> bool {
        !matches!(self, Mission::Guard)
    }
}

/// Levels an agent can reach, and the errands that must have gone well for each beyond the first.
pub const AGENT_LEVELS: usize = 3;
pub const AGENT_LESSONS: [u32; AGENT_LEVELS - 1] = [2, 6];
/// Gold to win somebody over to this line of work, for each age reached.
pub const AGENT_FEE: f32 = 40.0;
/// Seconds it takes them to learn it.
pub const AGENT_SECS: u32 = 45;
/// Agents a realm can have from the Bronze Age on, and the most it can ever have.
pub const AGENTS_MOST: usize = 4;
/// Seconds after an errand that did harm in which its victim is left alone by everyone.
pub const AGENT_PEACE_SECS: u32 = 480;
/// Seconds before a realm may try to harm the same one again, whatever came of it.
pub const AGENT_GRUDGE_SECS: u32 = 600;

/// How many faces there are: `portrait/agent_<n>`.
pub const AGENT_FACES: u8 = 8;

pub const AGENT_NAMES: &[&str] = &[
    "Wren Nobody",
    "The Other Osric",
    "Mild Tamsin",
    "Hob Underlamp",
    "Aunt Whisper",
    "Pim the Draper",
    "Corvin Slate",
    "Madam Teacup",
    "Nettie Shade",
    "Old Coat Barnaby",
    "Sorrel Quick",
    "The Plain Baker",
    "Jessamy Locke",
    "Ned Backstairs",
    "Ottoline Fogg",
    "Cousin Thistle",
    "Percy Hush",
    "The Third Musician",
    "Isolde Keyhole",
    "Gil Ordinary",
    "Merrily Dusk",
    "Tobias Hedge",
    "Quiet Ingram",
    "Dora of the Stairs",
];

/// What they are known for among those who know.
pub const AGENT_QUIRKS: &[&str] = &[
    "Has been to every party and was never once invited.",
    "Is described by witnesses as \"medium\".",
    "Can fold a map correctly the first time.",
    "Owns nine hats and is never seen in one.",
    "Writes home every week in a code nobody else has.",
    "Has the same alibi as four other people.",
    "Knows which stair creaks, in most buildings.",
    "Tips well, in other people's coins.",
    "Once hid behind a curtain for a season, and hemmed it.",
    "Leaves by the window even when leaving.",
    "Is on good terms with every dog in the realm.",
    "Cannot remember being introduced to you, and says so.",
];
