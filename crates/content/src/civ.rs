use crate::{Age, Effect, Effect as E, Legend, Season, book};

kinds! {
    /// A people with their own banner, roof style and strengths.
    Culture in "people" {
        Aldermoor = "aldermoor", "Aldermoor";
        Sunhaven = "sunhaven", "Sunhaven";
        Frostvale = "frostvale", "Frostvale";
        Rivermark = "rivermark", "Rivermark";
        Ironhold = "ironhold", "Ironhold";
        Starfall = "starfall", "Starfall";
    }
}

pub struct CultureDef {
    pub motto: &'static str,
    pub desc: &'static str,
    pub effects: &'static [Effect],
    pub leader: &'static str,
    pub town_names: &'static [&'static str],
}

impl Culture {
    pub const fn def(self) -> &'static CultureDef {
        const T: &[CultureDef; Culture::COUNT] = &[
            CultureDef {
                motto: "Root and branch.",
                desc: "Patient folk of the old woods who build well and eat better.",
                effects: &[E::FoodOutput(0.10), E::BuildSpeed(0.10)],
                leader: "Reeve Maud",
                town_names: &[
                    "Oakhearth",
                    "Thornwick",
                    "Mossgate",
                    "Elderford",
                    "Bramblecote",
                    "Ashby Green",
                    "Fernhollow",
                    "Wychwood",
                ],
            },
            CultureDef {
                motto: "Every road leads to coin.",
                desc: "Golden-domed traders who can smell a bargain across a desert.",
                effects: &[E::GoldIncome(0.10), E::TradeIncome(0.20)],
                leader: "Emira Sahl",
                town_names: &[
                    "Qasr Alba",
                    "Dunemere",
                    "Saffron Gate",
                    "Tel Amar",
                    "Oasis Lune",
                    "Marrow Wells",
                    "Zahira",
                    "Cinder Bazaar",
                ],
            },
            CultureDef {
                motto: "Winter is a teacher.",
                desc: "Hardy northerners whose warriors shrug off cold and steel alike.",
                effects: &[E::UnitHp(0.12), E::Health(6.0)],
                leader: "Jarl Eydis",
                town_names: &[
                    "Hrafnvik", "Isgard", "Skelldal", "Norrheim", "Kaldur", "Vetrholm", "Fjallby", "Ulfstead",
                ],
            },
            CultureDef {
                motto: "The river remembers.",
                desc: "Scholars and poets of the terraced valleys.",
                effects: &[E::Knowledge(0.10), E::Culture(0.10)],
                leader: "Chancellor Wen",
                town_names: &[
                    "Jadewater",
                    "Linhe",
                    "Lotus Ford",
                    "Seven Terraces",
                    "Heron Bend",
                    "Mistbridge",
                    "Baiyun",
                    "Willow Court",
                ],
            },
            CultureDef {
                motto: "Hammer first.",
                desc: "Miners and smiths from the high passes. Their walls do not fall.",
                effects: &[E::GatherOutput(0.10), E::IndustryOutput(0.08)],
                leader: "Forgemaster Brann",
                town_names: &[
                    "Deepanvil",
                    "Cragmar",
                    "Slaghold",
                    "Orefast",
                    "Stonewake",
                    "Highbellows",
                    "Emberdeep",
                    "Kragstad",
                ],
            },
            CultureDef {
                motto: "Look up.",
                desc: "Stargazers whose festivals are famous in every realm.",
                effects: &[E::Happiness(5.0), E::PopGrowth(0.12)],
                leader: "Oracle Itzel",
                town_names: &[
                    "Xochitl",
                    "Nightmarket",
                    "Tlalli",
                    "Comet's Rest",
                    "Yaxha",
                    "Moonwell",
                    "Citlali",
                    "Obsidian Steps",
                ],
            },
        ];
        &T[self as usize]
    }
}

kinds! {
    /// Laws of the realm. One slot per age reached.
    Policy in "policy" {
        OpenGranaries = "open_granaries", "Open Granaries";
        Corvee = "corvee", "Corvée Labour";
        FreeMarkets = "free_markets", "Free Markets";
        Conscription = "conscription", "Conscription";
        Patronage = "patronage", "Royal Patronage";
        Meritocracy = "meritocracy", "Meritocracy";
        Pilgrimage = "pilgrimage", "Pilgrimage";
        Frugality = "frugality", "Frugality";
        Homesteading = "homesteading", "Homesteading";
        GuildCharters = "guild_charters", "Guild Charters";
        StandingArmy = "standing_army", "Standing Army";
        PublicHealth = "public_health", "Public Health";
        WildWardens = "wild_wardens", "Wardens of the Wild";
    }
}

pub struct PolicyDef {
    pub age: Age,
    pub desc: &'static str,
    pub effects: &'static [Effect],
}

impl Policy {
    pub const fn def(self) -> &'static PolicyDef {
        const T: &[PolicyDef; Policy::COUNT] = &[
            PolicyDef {
                age: Age::Hearth,
                desc: "Nobody goes hungry, but the clerks grumble.",
                effects: &[E::Happiness(6.0), E::GoldIncome(-0.10)],
            },
            PolicyDef {
                age: Age::Hearth,
                desc: "Everyone builds, whether they like it or not.",
                effects: &[E::BuildSpeed(0.35), E::Happiness(-5.0)],
            },
            PolicyDef {
                age: Age::Bronze,
                desc: "Fewer rules, fuller stalls.",
                effects: &[E::TradeIncome(0.25), E::GoldIncome(0.08), E::Knowledge(-0.05)],
            },
            PolicyDef {
                age: Age::Bronze,
                desc: "Every household owes a spear.",
                effects: &[E::TrainSpeed(0.50), E::IndustryOutput(-0.08)],
            },
            PolicyDef {
                age: Age::Bronze,
                desc: "Poets eat well at court.",
                effects: &[E::Culture(0.30), E::Upkeep(0.10)],
            },
            PolicyDef {
                age: Age::Iron,
                desc: "Examinations for every office.",
                effects: &[E::Knowledge(0.20), E::PopGrowth(-0.10)],
            },
            PolicyDef {
                age: Age::Iron,
                desc: "Roads full of singing strangers.",
                effects: &[E::Happiness(4.0), E::TradeIncome(0.10), E::BuildSpeed(-0.10)],
            },
            PolicyDef {
                age: Age::Iron,
                desc: "Mend it. Mend it again.",
                effects: &[E::Upkeep(-0.25), E::Happiness(-3.0)],
            },
            PolicyDef {
                age: Age::Hearth,
                desc: "Land to those who till it.",
                effects: &[E::PopGrowth(0.25), E::FoodOutput(0.05), E::Knowledge(-0.10)],
            },
            PolicyDef {
                age: Age::Crown,
                desc: "Masters set the standard and the price.",
                effects: &[E::IndustryOutput(0.20), E::GoldIncome(-0.08)],
            },
            PolicyDef {
                age: Age::Crown,
                desc: "Professional soldiers, professionally paid.",
                effects: &[E::UnitAttack(0.12), E::UnitHp(0.12), E::Upkeep(0.20)],
            },
            PolicyDef {
                age: Age::Reason,
                desc: "Clean streets, clean water, long lives.",
                effects: &[E::Health(15.0), E::PopGrowth(0.15), E::Upkeep(0.10)],
            },
            PolicyDef {
                age: Age::Bronze,
                desc: "People paid to look at rivers, woods and clouds, and to say something in time.",
                effects: &[E::Prepared(0.35), E::GatherOutput(0.05), E::Upkeep(0.08)],
            },
        ];
        &T[self as usize]
    }
}

kinds! {
    TaxRate in "taxes" {
        None = "none", "No Taxes";
        Low = "low", "Low Taxes";
        Normal = "normal", "Fair Taxes";
        High = "high", "High Taxes";
        Harsh = "harsh", "Harsh Taxes";
    }
}

impl TaxRate {
    pub const fn income_mult(self) -> f32 {
        match self {
            TaxRate::None => 0.0,
            TaxRate::Low => 0.6,
            TaxRate::Normal => 1.0,
            TaxRate::High => 1.45,
            TaxRate::Harsh => 1.9,
        }
    }
    pub const fn happiness(self) -> f32 {
        match self {
            TaxRate::None => 10.0,
            TaxRate::Low => 5.0,
            TaxRate::Normal => 0.0,
            TaxRate::High => -9.0,
            TaxRate::Harsh => -20.0,
        }
    }
}

kinds_with_room! {
    /// Choices put to the ruler. Each has two or three options; see the simulation for outcomes.
    Dilemma in "story" {
        Refugees = "refugees", "Strangers at the Gate";
        HarvestFestival = "harvest_festival", "The Harvest Festival";
        Plague = "plague", "A Creeping Sickness";
        WanderingScholar = "wandering_scholar", "The Wandering Scholar";
        MerchantOffer = "merchant_offer", "The Merchant's Offer";
        Fire = "fire", "Fire in the Night";
        BanditToll = "bandit_toll", "A Toll on the Road";
        OldTree = "old_tree", "The Old Tree";
        Foundling = "foundling", "A Basket on the Steps";
        FoundlingGrown = "foundling_grown", "The Child From the Basket";
        TwinInventors = "twin_inventors", "Two Inventors, One Idea";
        RightfulOwner = "rightful_owner", "The Rightful Owner";
        DebtRepaid = "debt_repaid", "A Debt Repaid";
        WeddingOak = "wedding_oak", "A Wedding Under the Oak";
        SameRope = "same_rope", "The Same Rope";
        BearInMarket = "bear_in_market", "A Bear in the Market";
        LongTailedStar = "long_tailed_star", "The Long-Tailed Star";
        SitDown = "sit_down", "The Quarrymen Sit Down";
        FrostFair = "frost_fair", "The River Holds";
        LowWells = "low_wells", "The Wells Run Low";
        GoatBorder = "goat_border", "A Goat Crosses the Border";
        GiftThatEats = "gift_that_eats", "A Gift That Eats";
        Prisoner = "prisoner", "The Prisoner";
        LongList = "long_list", "The Long List";
        TwoChairs = "two_chairs", "Two Chairs";
        MissingSilver = "missing_silver", "The Missing Silver";
        MillersThumb = "millers_thumb", "The Miller's Thumb";
        SingingWell = "singing_well", "The Singing Well";
        Wolves = "wolves", "Wolves at the Treeline";
        Pamphlets = "pamphlets", "Pamphlets";
        PaintersBill = "painters_bill", "The Painter's Bill";
        TwoHymns = "two_hymns", "Two Hymns, One Hall";
        FortyPilgrims = "forty_pilgrims", "Forty Pilgrims and One Kettle";
        HonestSpy = "honest_spy", "The Honest Spy";
        LooseTalk = "loose_talk", "Loose Talk";
        TwoFences = "two_fences", "The Matter of the Ladder";
        AcrossTheFence = "across_the_fence", "Married Across the Fence";
        EmptyPlinth = "empty_plinth", "The Empty Plinth";
        LongestMemory = "longest_memory", "The Longest Memory";
        MudBill = "mud_bill", "What the River Left";
        GreenShoots = "green_shoots", "Green Shoots";
        ColdHearths = "cold_hearths", "Cold Hearths";
        DamAcrossTheStream = "dam_across_the_stream", "A Dam Across the Stream";
        MeetStag = "meet_stag", "The Lantern Stag";
        MeetMoss = "meet_moss", "Grandmother Moss";
        MeetWinter = "meet_winter", "Pale Winter";
        MeetAlderman = "meet_alderman", "The Alderman";
        MeetFathom = "meet_fathom", "Auntie Fathom";
        BlossomFair = "blossom_fair", "The Blossom Fair";
        MidsummerFires = "midsummer_fires", "Midsummer Fires";
        HarvestHome = "harvest_home", "Harvest Home";
        WinterLights = "winter_lights", "Winter Lights";
    }
    + spare {
        Added1 = "added_story_1";
        Added2 = "added_story_2";
        Added3 = "added_story_3";
        Added4 = "added_story_4";
        Added5 = "added_story_5";
        Added6 = "added_story_6";
        Added7 = "added_story_7";
        Added8 = "added_story_8";
        Added9 = "added_story_9";
        Added10 = "added_story_10";
        Added11 = "added_story_11";
        Added12 = "added_story_12";
        Added13 = "added_story_13";
        Added14 = "added_story_14";
        Added15 = "added_story_15";
        Added16 = "added_story_16";
        Added17 = "added_story_17";
        Added18 = "added_story_18";
        Added19 = "added_story_19";
        Added20 = "added_story_20";
        Added21 = "added_story_21";
        Added22 = "added_story_22";
        Added23 = "added_story_23";
        Added24 = "added_story_24";
        Added25 = "added_story_25";
        Added26 = "added_story_26";
        Added27 = "added_story_27";
        Added28 = "added_story_28";
        Added29 = "added_story_29";
        Added30 = "added_story_30";
        Added31 = "added_story_31";
        Added32 = "added_story_32";
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DilemmaDef {
    pub text: &'static str,
    /// (button label, consequence hint)
    pub options: &'static [(&'static str, &'static str)],
}

/// What stands in a spare place nobody uses.
const NOTHING: DilemmaDef = DilemmaDef {
    text: "",
    options: &[("Carry on", "Nothing changes")],
};

impl Dilemma {
    /// The yearly festival of a season, which every realm is asked about once.
    pub const fn feast(self) -> Option<Season> {
        match self {
            Dilemma::BlossomFair => Some(Season::Spring),
            Dilemma::MidsummerFires => Some(Season::Summer),
            Dilemma::HarvestHome => Some(Season::Autumn),
            Dilemma::WinterLights => Some(Season::Winter),
            _ => None,
        }
    }
    /// Raised by the wild, not by chance.
    pub const fn is_wild(self) -> bool {
        matches!(
            self,
            Dilemma::MudBill | Dilemma::GreenShoots | Dilemma::ColdHearths | Dilemma::DamAcrossTheStream
        ) || self.legend().is_some()
    }
    /// The legendary beast this is about.
    pub const fn legend(self) -> Option<Legend> {
        match self {
            Dilemma::MeetStag => Some(Legend::LanternStag),
            Dilemma::MeetMoss => Some(Legend::GrandmotherMoss),
            Dilemma::MeetWinter => Some(Legend::PaleWinter),
            Dilemma::MeetAlderman => Some(Legend::TheAlderman),
            Dilemma::MeetFathom => Some(Legend::AuntieFathom),
            _ => None,
        }
    }
    /// As this world has it: the open book first, and the table below if there is none.
    pub fn def(self) -> &'static DilemmaDef {
        match book::open() {
            Some(b) => &b.dilemmas[self.index()].1,
            None => self.usual(),
        }
    }
    pub fn name(self) -> &'static str {
        match book::open() {
            Some(b) => b.dilemmas[self.index()].0,
            None => self.usual_name(),
        }
    }
    /// As it is in the game as it comes.
    pub const fn usual(self) -> &'static DilemmaDef {
        const T: &[DilemmaDef; Dilemma::ALL.len()] = &[
            DilemmaDef {
                text: "Families from a fallen town huddle outside your walls. They have nothing but the clothes they walked in.",
                options: &[
                    ("Welcome them", "+6 citizens, -60 food"),
                    ("Send bread, not beds", "-30 food, +3 happiness for a while"),
                    ("Turn them away", "-4 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "The fields are in and the fiddles are out. The people look to you.",
                options: &[
                    ("Open the stores", "-80 food, -40 gold, +10 happiness for a while"),
                    ("A modest supper", "-30 food, +4 happiness for a while"),
                    ("Back to work", "+10% output for a while, -5 happiness"),
                ],
            },
            DilemmaDef {
                text: "The healer has stopped smiling. Three streets are coughing.",
                options: &[
                    ("Quarantine the quarter", "-15% output for a while, the sickness ends"),
                    ("Buy medicine", "-100 gold, the sickness ends"),
                    ("Trust to luck", "Some may die, or none"),
                ],
            },
            DilemmaDef {
                text: "A dusty traveller offers to teach at your court in exchange for a warm room.",
                options: &[
                    ("Fund a school", "-60 gold, +60 knowledge"),
                    ("Ask about foreign lands", "Reveals land around you"),
                ],
            },
            DilemmaDef {
                text: "A merchant with too many rings offers a crate of tools, no questions asked.",
                options: &[
                    ("Buy the crate", "-70 gold, +20 tools"),
                    ("Haggle", "Even odds: a bargain or a slammed door"),
                    ("Decline", "Nothing happens"),
                ],
            },
            DilemmaDef {
                text: "Sparks from a forge have caught the thatch. The bells are ringing.",
                options: &[
                    (
                        "All hands to the buckets",
                        "Production stops for a moment, the fire dies",
                    ),
                    ("Pull down the row", "Lose one house, save the rest"),
                ],
            },
            DilemmaDef {
                text: "Bandits have strung a rope across your trade road and named a price.",
                options: &[
                    ("Pay the toll", "-50 gold"),
                    ("Send the militia", "A raider band appears near your border"),
                    ("Close the road", "-25% trade income for a while"),
                ],
            },
            DilemmaDef {
                text: "The oldest oak in the valley stands where the new street should go.",
                options: &[
                    ("Build around it", "+40 culture"),
                    ("Timber is timber", "+120 wood, -3 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "Somebody has left a baby on the steps of the town hall, with a blanket, a wooden spoon and no explanation.",
                options: &[
                    ("Raise it at the hall", "-20 food, +2 happiness, and years of questions"),
                    ("Find it a good family", "+2 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "The baby from the basket is now as tall as the door it was left behind, and would like to know what happens next.",
                options: &[
                    ("Pay for an education", "-80 gold, +120 knowledge"),
                    ("Hand over a spear", "A squad of militia with something to prove"),
                    ("Ask what they want", "+60 culture"),
                ],
            },
            DilemmaDef {
                text: "Two inventors have invented the same crank. Each accuses the other of theft, loudly, in the council chamber.",
                options: &[
                    ("Back the careful one", "-50 gold, +8% workshop output for a while"),
                    ("Back the loud one", "Even odds: 25 tools, or a hole in a roof"),
                    ("Make them share", "+30 knowledge, and two people sulking"),
                ],
            },
            DilemmaDef {
                text: "A smith from three valleys over has recognised the tools in your workshops. Every one of them has her initials on it.",
                options: &[
                    ("Give them back", "-20 tools, and your neighbours hear of it"),
                    ("Pay her price", "-60 gold"),
                    ("\"What initials?\"", "-4 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "The families you once took in have done well. They are at the gate again, and this time they are carrying things in.",
                options: &[
                    ("Accept the grain", "+140 food"),
                    ("Ask them to build", "+100 wood, +60 stone"),
                    ("Ask for their songs", "+60 culture"),
                ],
            },
            DilemmaDef {
                text: "The first children to climb the old oak you spared want to be married beneath it. Everyone is invited, which is the problem.",
                options: &[
                    ("Open the cellars", "-60 food, -30 gold, +8 happiness for a while"),
                    ("Lend them the lanterns", "+3 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "The bandits you paid are back, with the same rope and a higher price. One of them remembers your name.",
                options: &[
                    ("Pay again", "-110 gold, and they will not be back"),
                    ("Offer them honest work", "-70 gold, two squads of militia"),
                    ("Cut the rope", "A raider band appears near your border"),
                ],
            },
            DilemmaDef {
                text: "A bear has walked into the market, sat down by the honey stall, and shows no sign of leaving.",
                options: &[
                    ("Buy it the honey", "-25 gold, +6 happiness for a while"),
                    ("Call the hunters", "+90 food, -3 happiness for a while"),
                    ("Close the market", "-8% gold income for a while"),
                ],
            },
            DilemmaDef {
                text: "A star with a tail hangs over the realm. Half the town is packing. The other half is selling them bags.",
                options: &[
                    ("Study it", "-70 gold, +110 knowledge"),
                    ("Call it a blessing", "+70 culture"),
                    ("Say nothing", "-4 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "The quarrymen have put down their picks and sat on them. They have a list. It is quite reasonable.",
                options: &[
                    ("Raise their pay", "-90 gold, +4 happiness for a while"),
                    ("Shorten the day", "-8% output, +6 happiness for a while"),
                    ("Back to work", "-7 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "The ice is a foot thick and the children have already tested it. The innkeepers would like to test it further.",
                options: &[
                    ("Hold a fair on the ice", "-50 gold, +8 happiness for a while"),
                    ("Cut holes and fish", "+110 food"),
                    ("Keep everyone off it", "Nothing happens, slowly"),
                ],
            },
            DilemmaDef {
                text: "It has not rained since anyone last complained about the rain. The buckets come up half full.",
                options: &[
                    ("Dig deeper", "-60 stone, +6 health for a while"),
                    ("Ration the water", "-10% food output for a while"),
                    ("Wait for rain", "-10 health for a while"),
                ],
            },
            DilemmaDef {
                text: "A goat from next door has walked onto your land and eaten the boundary marker. Your neighbour's envoy is calling it an incident.",
                options: &[
                    ("Send it home with a ribbon", "-15 gold, your neighbour is touched"),
                    ("Keep the goat", "+40 food, your neighbour is not"),
                    ("Let the goat decide", "Even odds"),
                ],
            },
            DilemmaDef {
                text: "A neighbouring ruler has sent you an elephant, with compliments. There is no polite way to refuse and no quiet way to feed it.",
                options: &[
                    ("Build it a house", "-80 wood, -60 food, +90 culture"),
                    ("Send it on to someone else", "One neighbour is pleased, another is not"),
                    ("Sell it by night", "+120 gold, and somebody will find out"),
                ],
            },
            DilemmaDef {
                text: "Your patrol has caught an enemy officer asleep in a hay cart. The officer has asked for breakfast.",
                options: &[
                    ("Demand a ransom", "+100 gold"),
                    ("Serve breakfast, and a map", "Reveals land around the enemy capital"),
                    ("Send them home with bread", "War weariness eases"),
                ],
            },
            DilemmaDef {
                text: "The names of those who are not coming back have been read out in the square. It took all morning.",
                options: &[
                    ("Raise a memorial", "-80 stone, +60 culture, war weariness eases"),
                    ("Provide for the families", "-100 gold, +5 happiness for a while"),
                    ("Say a few words", "-3 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "Two of your governors are no longer speaking. Both have written to you about it, at length, on the same day.",
                options: &[
                    ("Back the elder", "One is delighted, one is not"),
                    ("Back the younger", "The other way round"),
                    (
                        "Seat them together at supper",
                        "Even odds: friends, or soup on the ceiling",
                    ),
                ],
            },
            DilemmaDef {
                text: "The accounts of one of your towns are short by a small and very specific amount. The governor says it was the cat.",
                options: &[
                    ("Send an auditor", "-30 gold, and the truth, whatever it is"),
                    ("Blame the cat", "The governor is grateful, -2 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "The miller has the heaviest thumb in the realm, and it has been resting on the scales for years.",
                options: &[
                    ("Fine the miller", "+90 gold, -5% food output for a while"),
                    ("Pay everyone back", "-40 gold, +5 happiness for a while"),
                    ("Look at the ceiling", "-3 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "One of the wells has begun to sing at night. Not well, the neighbours say, but with feeling.",
                options: &[
                    ("Charge admission", "+80 gold, -2 happiness for a while"),
                    ("Let it sing", "+50 culture"),
                ],
            },
            DilemmaDef {
                text: "Eyes at the edge of the wood, more every night. The sheep have stopped going out in groups of fewer than forty.",
                options: &[
                    ("Light fires along the road", "-60 wood, +3 happiness for a while"),
                    ("Go out and meet them", "Even odds: 80 food, or two graves"),
                    ("Bar the doors", "-4 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "Somebody has been printing opinions. They are anonymous, popular, and mostly about your hat.",
                options: &[
                    ("Let them print", "+12% knowledge, -3 happiness for a while"),
                    ("Buy the press", "-150 gold, +120 culture"),
                    ("Burn the lot", "-6 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "Your portrait is finished. The nose is accurate. So is the bill.",
                options: &[
                    ("Pay, and hang it", "-120 gold, +110 culture"),
                    ("Ask for a smaller nose", "-60 gold, +40 culture, +2 happiness"),
                    ("Send it back", "The painter keeps it, and shows people"),
                ],
            },
            DilemmaDef {
                text: "Two congregations have booked the same hall for the same morning. Both have brought a choir.",
                options: &[
                    ("Build a second porch", "-60 wood, -40 gold, +6 happiness for a while"),
                    ("Let them sing at once", "Even odds: +80 culture, or a headache"),
                    ("Toss a coin", "-2 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "Forty pilgrims are at the gate. They would like to know which way is east, and whether that is soup.",
                options: &[
                    ("Soup for everyone", "-70 food, +70 culture"),
                    ("Sell them the soup", "-30 food, +50 gold"),
                    ("Point east", "Nothing happens"),
                ],
            },
            DilemmaDef {
                text: "A stranger has asked to see you, sat down, and explained that they have been spying on you since spring. They feel bad about it.",
                options: &[
                    ("Give them an honest job", "-60 gold, +110 knowledge"),
                    (
                        "Send them back with a letter",
                        "Whoever sent them is embarrassed, and rather impressed",
                    ),
                    ("Thank them, and count the spoons", "Nothing is missing"),
                ],
            },
            DilemmaDef {
                text: "Everything said in your council is known in the tavern by supper. The landlord blames the acoustics.",
                options: &[
                    (
                        "Pay the landlord to listen",
                        "-50 gold, and you hear about a neighbour's land instead",
                    ),
                    (
                        "Say something interesting",
                        "Half the town now believes in a sea monster: +50 culture",
                    ),
                    ("Whisper", "-2 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "Two families have stopped speaking, and the whole street has had to choose a side to walk on. Each of them has brought you the ladder. There are now two ladders.",
                options: &[
                    ("Back the first family", "The feud goes on, +60 gold in fines"),
                    (
                        "Build them a wall to share",
                        "-50 stone, the feud ends, +2 happiness for a while",
                    ),
                    ("Keep both ladders", "-2 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "Two people want to be married. Their families have not spoken for years, and are now both in your hall, not speaking very loudly.",
                options: &[
                    (
                        "Give them the hall, and a feast",
                        "-60 food, -20 gold, the feud ends, +5 happiness for a while",
                    ),
                    ("Marry them quietly at dawn", "The feud ends, +20 culture"),
                    ("Tell them to wait", "-2 happiness for a while, and they do not"),
                ],
            },
            DilemmaDef {
                text: "The town would like to put up a statue to somebody it is proud of. The somebody in question has asked whether it could be a bench instead.",
                options: &[
                    ("A statue, life size", "-70 stone, -40 gold, +90 culture, and it stays"),
                    ("A bench, with a name on it", "-30 wood, +3 happiness for a while"),
                    ("Say it at supper instead", "Nothing happens, warmly"),
                ],
            },
            DilemmaDef {
                text: "The oldest soul in town has offered to tell everything, from the beginning, to anybody who will write it down. It has already started.",
                options: &[
                    ("Send a scribe, and a chair", "-40 gold, +100 knowledge"),
                    ("Let the children listen", "+60 culture"),
                    ("Nod, and edge towards the door", "Nothing happens, for several hours"),
                ],
            },
            DilemmaDef {
                text: "The river has gone home and left eight cartloads of mud, a rowing boat and somebody's front door. All of it is in the street.",
                options: &[
                    ("Cart it to the fields", "-40 gold, +12% food output for a long while"),
                    ("Look through it first", "Even odds: 70 gold, or a very old boot"),
                    ("Let the rain do it", "-3 happiness for a while"),
                ],
            },
            DilemmaDef {
                text: "Where the woods burned it is black, quiet and, if you kneel down, green. The foresters, the shepherds and the berry pickers have all come to ask for it.",
                options: &[
                    ("Plant it", "-50 gold, the burnt woods grow back at once as young trees"),
                    ("Leave it to the berries", "Berry bushes come up in the ash"),
                    ("Let it be", "It will be a wood again, in its own time"),
                ],
            },
            DilemmaDef {
                text: "The snow has reached the lower shutters and some hearths are down to the furniture. A chair has been seen going in.",
                options: &[
                    ("Open the wood stores", "-90 wood, +6 happiness for a while"),
                    ("Everyone into the hall", "-40 food, +50 culture"),
                    ("Wear another coat", "-6 health for a while"),
                ],
            },
            DilemmaDef {
                text: "A family of beavers has built a dam across your stream. It is better than your bridge. The miller has written about it, twice.",
                options: &[
                    ("Leave them to it", "They stay, and floods are smaller"),
                    ("Send them planks", "-30 wood, +40 culture, and they stay for good"),
                    ("Take it down", "+70 wood, and no more beavers"),
                ],
            },
            DilemmaDef {
                text: "Your scouts have followed the lights into the oldest part of the wood. The white stag is standing in a clearing, waiting to hear what you want.",
                options: &[
                    ("Hunt him", "+240 gold, +5% unit attack and -2 happiness, for good"),
                    ("Win him over", "-120 food, +4 happiness for good. He moves in"),
                    ("Leave him his wood", "+8% culture, for good"),
                ],
            },
            DilemmaDef {
                text: "Under the walking birch there is a bear, and the bear is awake. She looks at your people the way one looks at children who have come in without wiping their feet.",
                options: &[
                    ("Hunt her", "+220 food, +5% unit health and -2% wood and ore, for good"),
                    (
                        "Offer honey",
                        "-100 gold, +6% wood, stone and ore for good. She moves in",
                    ),
                    ("Back away politely", "+5 health, for good"),
                ],
            },
            DilemmaDef {
                text: "The white wolf has stopped running. She sits down in the snow in front of your hunters, and yawns, and it is a long yawn with a lot in it.",
                options: &[
                    ("Hunt her", "+200 gold, +4% unit attack and +1 vision, for good"),
                    ("Share the meat", "-140 food, +6% unit speed for good. She moves in"),
                    (
                        "Let her go",
                        "Wolves leave you alone, and you are readier for the worst",
                    ),
                ],
            },
            DilemmaDef {
                text: "The great boar is asleep in a turnip field that used to be larger. He opens one eye. It is the eye of somebody who has sat on many committees.",
                options: &[
                    ("Hunt him", "+300 food, +4% food output for good"),
                    (
                        "Give him an office",
                        "-160 food, +10% construction speed for good. He moves in",
                    ),
                    (
                        "Give him the field",
                        "+5% food output for good. Where he digs, things grow",
                    ),
                ],
            },
            DilemmaDef {
                text: "She has come into the bay at last, white as a church and rather larger. The harbour has gone quiet. She is humming something, and it might be a question.",
                options: &[
                    ("Launch the boats", "+320 gold, +4% gold income for good"),
                    ("Hum back", "-120 gold, +12% trade income for good. She stays near"),
                    ("Wish her a good voyage", "+3% food output and +2 happiness, for good"),
                ],
            },
            DilemmaDef {
                text: "The orchards are pink and the ladders are out. The guilds would like to know whether there will be a fair this year.",
                options: &[
                    (
                        "A fair for the whole realm",
                        "-80 gold, -60 food, +8 happiness, more families settle",
                    ),
                    ("A picnic on the green", "-40 food, +4 happiness for a while"),
                    ("Not this year", "Nothing happens"),
                ],
            },
            DilemmaDef {
                text: "The shortest night of the year is coming, and everyone under twenty has been stacking wood where they think you cannot see it.",
                options: &[
                    (
                        "Bonfires on every hill",
                        "-120 wood, -40 food, +8 happiness, +10% culture",
                    ),
                    ("One fire, well tended", "-50 wood, +4 happiness for a while"),
                    ("Not this year", "Nothing happens"),
                ],
            },
            DilemmaDef {
                text: "The last cart is in and somebody has put a crown on the scarecrow. It would be rude not to do something about it.",
                options: &[
                    (
                        "Long tables in the street",
                        "-150 food, +8 happiness, +5 health for a while",
                    ),
                    ("A basket for every door", "-70 food, +4 happiness for a while"),
                    ("Not this year", "Nothing happens"),
                ],
            },
            DilemmaDef {
                text: "It is dark by four and people have begun to sigh. A chandler has come to see you with a plan and rather a lot of candles.",
                options: &[
                    (
                        "A lantern in every window",
                        "-100 gold, -30 wood, +8 happiness, +10% culture",
                    ),
                    ("Carols and soup", "-50 food, +4 happiness for a while"),
                    ("Not this year", "Nothing happens"),
                ],
            },
        ];
        if self.is_spare() {
            return &NOTHING;
        }
        &T[self as usize]
    }
}
