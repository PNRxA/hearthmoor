use crate::{Age, Effect, Effect as E};

kinds! {
    /// A people with their own banner, roof style and strengths.
    Culture {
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
    Policy {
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
        ];
        &T[self as usize]
    }
}

kinds! {
    TaxRate {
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

kinds! {
    /// Choices put to the ruler. Each has two or three options; see the simulation for outcomes.
    Dilemma {
        Refugees = "refugees", "Strangers at the Gate";
        HarvestFestival = "harvest_festival", "The Harvest Festival";
        Plague = "plague", "A Creeping Sickness";
        WanderingScholar = "wandering_scholar", "The Wandering Scholar";
        MerchantOffer = "merchant_offer", "The Merchant's Offer";
        Fire = "fire", "Fire in the Night";
        BanditToll = "bandit_toll", "A Toll on the Road";
        OldTree = "old_tree", "The Old Tree";
    }
}

pub struct DilemmaDef {
    pub text: &'static str,
    /// (button label, consequence hint)
    pub options: &'static [(&'static str, &'static str)],
}

impl Dilemma {
    pub const fn def(self) -> &'static DilemmaDef {
        const T: &[DilemmaDef; Dilemma::COUNT] = &[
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
        ];
        &T[self as usize]
    }
}
