//! Short games with a setup, a goal and a twist. What is not in this table is in `scenario.rs` of the simulation.

use crate::{
    Age, Amount, BuildingKind, Culture, Happening, MapKind, Pace, RaiderMight, Resource, Resource::*, Tech,
    Temperament, Wildness, book,
};

kinds_with_room! {
    Scenario in "scenario" {
        LongWinter = "long_winter", "The Long Winter";
        GoldenIsles = "golden_isles", "The Golden Isles";
        HighWalls = "high_walls", "High Walls";
        Ploughless = "ploughless", "The Ploughless";
        TwoHearths = "two_hearths", "Two Hearths";
        LastEmber = "last_ember", "The Last Ember";
        FirstHearth = "first_hearth", "First Hearth";
    }
    + spare {
        Added = "added_scenario";
    }
}

kinds! {
    Medal in "medal" {
        Bronze = "bronze", "Bronze";
        Silver = "silver", "Silver";
        Gold = "gold", "Gold";
    }
}

/// What a scenario counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tally {
    /// Citizens of the realm.
    People,
    /// Citizens of the smallest realm in the league. A fallen one has none.
    LeastPeople,
    /// Gold earned by caravans and ships from trade with other realms.
    TradeGold,
    /// Place among all realms by score, the best being 1.
    Rank,
    /// Attacks seen off.
    Waves,
    /// Of one resource in the stores.
    Stock(Resource),
    /// Finished buildings of one kind.
    Buildings(BuildingKind),
    /// Technologies known.
    Techs,
    /// Tiles inside the borders.
    Land,
    /// Raider camps cleared.
    Camps,
    /// Ruins, shrines and the like that have been explored.
    Sites,
    /// Points of the realm's score.
    Score,
}

/// How a scenario is won. Marks are for bronze, silver and gold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contest {
    /// The tally when the time is up.
    AtTheBell([u32; 3]),
    /// Reach the tally within so many minutes. In a `contested` one, a rival who gets there first costs a medal.
    Race {
        goal: u32,
        minutes: [u32; 3],
        contested: bool,
    },
    /// Attacks wiped out before the town hall is sacked for the first time.
    Siege([u32; 3]),
}

/// A realm that is there from the beginning, or the one kept for the player. Only in scenarios made by players.
#[derive(Clone, Copy, Debug)]
pub struct RealmDef {
    pub name: &'static str,
    pub culture: Culture,
    /// Which of the starting places of the map.
    pub start: Option<u16>,
    /// On top of what everybody starts with.
    pub gifts: &'static [Amount],
    pub lore: &'static [Tech],
    /// What it thinks of the founder at first, -100 to 100.
    pub opinion: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ScenarioDef {
    /// One line for the card.
    pub tagline: &'static str,
    pub setup: &'static str,
    pub goal: &'static str,
    pub twist: &'static str,
    /// Something to try first, for those who ask.
    pub hint: &'static str,
    /// What is said at the end: without a medal, then for bronze, silver and gold.
    pub endings: [&'static str; 4],
    pub tally: Tally,
    /// `None`: nothing is measured.
    pub contest: Option<Contest>,
    /// When the clock runs out. 0 is never.
    pub minutes: u32,

    // The world
    pub seed: u64,
    pub size: u16,
    pub map: MapKind,
    pub rivals: u16,
    pub temperament: Temperament,
    pub raiders: Option<RaiderMight>,
    pub age: Age,
    pub pace: Pace,
    /// `None`: no floods, fires or herds, and woods that never run out.
    pub wildness: Option<Wildness>,
    pub protection_minutes: u32,

    // The founder
    /// On top of what everybody starts with.
    pub gifts: &'static [Amount],
    /// Known from the start, by everyone.
    pub lore: &'static [Tech],
    /// Standing from the start, near the town hall.
    pub works: &'static [(BuildingKind, u32)],
    /// Buildings the founder has sworn off.
    pub banned: &'static [BuildingKind],
    pub winter: bool,

    // Only in scenarios made by players
    /// Rivals by name. If there are fewer than `rivals`, the rest are left to chance.
    pub realms: &'static [RealmDef],
    /// The starting place kept for the first founder.
    pub start: Option<u16>,
    pub happenings: &'static [Happening],
}

impl ScenarioDef {
    /// Marks as the player reads them: a tally, or minutes in a race.
    pub const fn marks(&self) -> [u32; 3] {
        match self.contest {
            Some(Contest::AtTheBell(m) | Contest::Siege(m) | Contest::Race { minutes: m, .. }) => m,
            None => [0; 3],
        }
    }
    pub const fn is_race(&self) -> bool {
        matches!(self.contest, Some(Contest::Race { .. }))
    }
}

/// Also what a player's scenario starts from.
pub const PLAIN_SCENARIO: ScenarioDef = ScenarioDef {
    tagline: "",
    setup: "",
    goal: "",
    twist: "",
    hint: "",
    endings: [""; 4],
    tally: Tally::People,
    contest: None,
    minutes: 0,
    seed: 1,
    size: 160,
    map: MapKind::Continent,
    rivals: 2,
    temperament: Temperament::Mixed,
    raiders: Some(RaiderMight::Usual),
    age: Age::Hearth,
    pace: Pace::Normal,
    wildness: None,
    protection_minutes: 10,
    gifts: &[],
    lore: &[],
    works: &[],
    banned: &[],
    winter: false,
    realms: &[],
    start: None,
    happenings: &[],
};

impl Scenario {
    /// The guided first game is started from its own button and gives no medals.
    pub const fn is_lesson(self) -> bool {
        matches!(self, Scenario::FirstHearth)
    }

    /// As this world has it: the open book first, and the table below if there is none.
    pub fn def(self) -> &'static ScenarioDef {
        match book::open() {
            Some(b) => &b.scenarios[self.index()].1,
            None => self.usual(),
        }
    }
    pub fn name(self) -> &'static str {
        match book::open() {
            Some(b) => b.scenarios[self.index()].0,
            None => self.usual_name(),
        }
    }
    /// As it is in the game as it comes.
    pub const fn usual(self) -> &'static ScenarioDef {
        use BuildingKind as B;
        const T: &[ScenarioDef; Scenario::ALL.len()] = &[
            ScenarioDef {
                tagline: "The snow came early and forgot to leave.",
                setup: "A young village, a decent store of food and a sky the colour of old pewter. The elders say spring \
                        is late. They have been saying it for a while.",
                goal: "Have as many people as you can when the thaw comes, half an hour from now.",
                twist: "It is winter from the first day to the last. Farms give a third of what they should, and nobody \
                        is cheerful about it.",
                hint: "Woods and water do not care about the frost: foragers and fisheries work as well as ever.",
                endings: [
                    "The thaw found more chimneys than smoke. Next time, count the turnips first.",
                    "The thaw found you thin, cold and alive. Two of those can be mended.",
                    "The thaw found a village that had learnt to like soup. It will never go hungry again, or eat soup again.",
                    "The thaw found a town so snug that several people asked whether spring was strictly necessary.",
                ],
                tally: Tally::People,
                contest: Some(Contest::AtTheBell([45, 75, 105])),
                minutes: 30,
                gifts: &[(Food, 150.0), (Wood, 80.0)],
                seed: 12,
                raiders: Some(RaiderMight::Timid),
                winter: true,
                ..PLAIN_SCENARIO
            },
            ScenarioDef {
                tagline: "Five harbours, one very large chest.",
                setup: "Everyone here knows how to sail, and everyone has heard that money lies on the other side of the \
                        water. The harbour master has started a ledger.",
                goal: "Earn 1,000 gold from trade with other realms before anybody else does.",
                twist: "Your rivals are in the same race. If one of them fills a chest first, your gold is silver and your silver is bronze.",
                hint: "A Trading Dock and a trade ship pay better the further they sail. Build the second ship from what \
                       the first one earns.",
                endings: [
                    "The chest is still mostly chest. The gulls, at least, were impressed.",
                    "The ledger balances, the ships float, and nobody asked where the third crate went.",
                    "Merchants in four harbours now lower their voices when your sails come in. It is a good sign.",
                    "The harbour master closed the ledger, because there was no page left for the others.",
                ],
                tally: Tally::TradeGold,
                contest: Some(Contest::Race {
                    goal: 1000,
                    minutes: [50, 36, 26],
                    contested: true,
                }),
                minutes: 50,
                seed: 4,
                size: 192,
                map: MapKind::Islands,
                rivals: 4,
                temperament: Temperament::Gentle,
                raiders: Some(RaiderMight::Timid),
                age: Age::Bronze,
                lore: &[Tech::Trade, Tech::Weaving, Tech::Sailing],
                gifts: &[(Planks, 120.0), (Cloth, 20.0), (Gold, 80.0)],
                ..PLAIN_SCENARIO
            },
            ScenarioDef {
                tagline: "They are coming. They have brought friends.",
                setup: "A garrison town at the end of a bad road, with a good wall and a nervous council. Scouts report \
                        twelve warbands in the hills, and that they are not getting along with anybody.",
                goal: "Keep the raiders out of your town hall. Every attack you see off counts.",
                twist: "Twelve attacks, each larger than the last. The first time they sack the hall, it is over.",
                hint: "Archers behind a wall are worth three in front of it. The wall only buys time: somebody has to use it.",
                endings: [
                    "The gate had one job. In fairness, nobody had told it about the ladders.",
                    "The wall held for a while, which is more than most walls and all of the council can say.",
                    "The raiders have begun to tell each other stories about your town. You do not come off as nice.",
                    "All twelve came and all twelve went home shorter. The hills are to let.",
                ],
                tally: Tally::Waves,
                contest: Some(Contest::Siege([8, 10, 12])),
                minutes: 0,
                size: 128,
                rivals: 0,
                age: Age::Bronze,
                protection_minutes: 0,
                lore: &[Tech::Archery, Tech::Masonry, Tech::BronzeWorking],
                gifts: &[
                    (Food, 250.0),
                    (Wood, 260.0),
                    (Stone, 260.0),
                    (Gold, 220.0),
                    (Planks, 60.0),
                ],
                works: &[
                    (B::Barracks, 1),
                    (B::ArcheryRange, 1),
                    (B::House, 3),
                    (B::Quarry, 1),
                    (B::Storehouse, 1),
                ],
                ..PLAIN_SCENARIO
            },
            ScenarioDef {
                tagline: "Your grandmother swore an oath. It covers turnips.",
                setup: "Your people have promised never to break the earth again. Nobody remembers what the earth did, \
                        but a promise is a promise.",
                goal: "Reach 100 people, the sooner the better.",
                twist: "You may not build farms or pastures. Your neighbours may, and will tell you all about it.",
                hint: "Fish, berries and the market never swore to anything. Sell what you dig up and buy bread.",
                endings: [
                    "The oath is intact. So are the turnips, wherever they are.",
                    "A hundred people and not one furrow. The mushrooms are starting to look worried.",
                    "Your cooks can now do eleven things to a fish. Four of them are legal elsewhere.",
                    "The ploughmakers' guild has written to complain, which you have had framed.",
                ],
                tally: Tally::People,
                contest: Some(Contest::Race {
                    goal: 100,
                    minutes: [45, 34, 25],
                    contested: false,
                }),
                minutes: 45,
                banned: &[B::Farm, B::Pasture],
                gifts: &[(Gold, 60.0)],
                ..PLAIN_SCENARIO
            },
            ScenarioDef {
                tagline: "A chain of two links, and one of them is damp.",
                setup: "Two old friends founded two towns in one valley. Then the river came up and took one of them for \
                        a swim. A friend who joins your game rules the wet one, until then it is minded for them.",
                goal: "Bring both towns through the next 35 minutes in good health.",
                twist: "Only the smaller of the two is counted. The wet one stands in mud and works at half its \
                        strength, but gifts travel for nothing.",
                hint: "Send food and wood early, while they still do some good. Open the game to friends from the pause \
                       menu.",
                endings: [
                    "One hearth went cold. It is hard to toast a friendship across an empty table.",
                    "Both hearths are lit. One of them is lit with your furniture, but that is what friends are for.",
                    "Two towns, one road worn smooth between them, and an ongoing argument about who saved whom.",
                    "Travellers can no longer tell which town the river took. Neither, on feast days, can the towns.",
                ],
                tally: Tally::LeastPeople,
                contest: Some(Contest::AtTheBell([45, 70, 95])),
                minutes: 35,
                rivals: 1,
                temperament: Temperament::Gentle,
                gifts: &[(Food, 150.0), (Wood, 150.0), (Stone, 60.0)],
                ..PLAIN_SCENARIO
            },
            ScenarioDef {
                tagline: "There was a realm here. There could be again.",
                setup: "Your grandfather lost a kingdom, mostly by accident. What is left is a scorched hall, a handful \
                        of loyal people and four neighbours who divided the good silver.",
                goal: "Climb as high as you can among the five realms in 45 minutes.",
                twist: "You have nothing left to lose. Until you have overtaken two of your neighbours, everyone in \
                        your realm works a third harder.",
                hint: "Repair the hall, fill the beds, and learn quickly: knowledge counts, and nobody can carry it off.",
                endings: [
                    "The ember is still an ember. It has, however, been a very good ember.",
                    "You are no longer last, and somebody else is finding out what that is like.",
                    "The neighbours have started to return the silver, one spoon at a time, without a note.",
                    "Your grandfather's portrait has been cleaned, straightened and moved somewhere less prominent.",
                ],
                tally: Tally::Rank,
                contest: Some(Contest::AtTheBell([4, 2, 1])),
                minutes: 45,
                seed: 4,
                size: 192,
                rivals: 4,
                age: Age::Bronze,
                protection_minutes: 15,
                ..PLAIN_SCENARIO
            },
            ScenarioDef {
                tagline: "A quiet valley, a kind neighbour and somebody to explain it all.",
                setup: "A small, friendly world to learn the ropes in. When the lesson is over it simply goes on.",
                goal: "Found a village and keep it warm.",
                twist: "None. This once.",
                contest: None,
                seed: 101,
                size: 128,
                rivals: 1,
                temperament: Temperament::Gentle,
                raiders: Some(RaiderMight::Timid),
                protection_minutes: 60,
                gifts: &[(Wood, 60.0), (Stone, 45.0), (Planks, 26.0), (Food, 60.0), (Gold, 20.0)],
                ..PLAIN_SCENARIO
            },
        ];
        if self.is_spare() {
            return &PLAIN_SCENARIO;
        }
        &T[self as usize]
    }
}
