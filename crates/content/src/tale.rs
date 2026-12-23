//! The small vocabulary in which mods and scenarios say when something happens and what it does. The simulation carries it out in
//! its own `tale.rs`. What players read about an outcome is written here, from the outcome itself, so it always matches.

use crate::{Age, Amount, BuildingKind, Cost, Dilemma, Hazard, Medal, Resource, Season, Tech, UnitKind, book::Book};

/// Something that has to be true.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trigger {
    /// Minutes since the realm was founded, or since the clock of the scenario started.
    After(f32),
    PeopleAtLeast(u32),
    PeopleAtMost(u32),
    Has(Resource, f32),
    Lacks(Resource, f32),
    /// Finished ones.
    Owns(BuildingKind, u32),
    Troops(u32),
    /// This age or a later one.
    Age(Age),
    Knows(Tech),
    Season(Season),
    HappinessAtLeast(f32),
    HappinessAtMost(f32),
    /// Whether another realm is at war with this one.
    AtWar(bool),
    /// Whether it has met anybody.
    HasMet(bool),
    CampsCleared(u32),
    SitesExplored(u32),
    /// What the scenario counts. Never true elsewhere.
    TallyAtLeast(u32),
}

/// Something that happens to a realm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// As much as the stores hold, or as much as there is.
    Goods(Resource, f32),
    /// They come, or they leave. A town never loses its last few.
    People(i32),
    /// The number of a [`crate::Mood`], and minutes.
    Mood(u16, f32),
    Knowledge(f32),
    Culture(f32),
    Learn(Tech),
    /// The land around the capital, in tiles.
    Reveal(f32),
    /// Warbands that come for the capital.
    Raid(u32),
    /// Only in worlds with a wild nature.
    Danger(Hazard),
    Troops(UnitKind, u32),
    /// What every realm that has met this one thinks of it.
    Opinion(f32),
    /// Another story, after so many minutes.
    Later(Dilemma, f32),
    /// One of two lists, by chance in percent.
    Chance(u8, &'static [Outcome], &'static [Outcome]),
    /// Ends the scenario for this realm. Nothing elsewhere.
    End(Option<Medal>),
}

/// One answer to an added story.
#[derive(Clone, Copy, Debug)]
pub struct Answer {
    /// Has to be there, and is gone.
    pub price: Cost,
    pub outcomes: &'static [Outcome],
    /// What people say about it.
    pub result: &'static str,
}

/// When an added story comes up, and what its answers do. Its texts are in the [`crate::DilemmaDef`].
#[derive(Clone, Copy, Debug)]
pub struct Tale {
    /// All of them.
    pub when: &'static [Trigger],
    /// Only ever told because an earlier answer leads to it.
    pub sequel: bool,
    pub answers: &'static [Answer],
}

/// Something a scenario has in store. It happens once to each realm that takes part, or again and again.
#[derive(Clone, Copy, Debug)]
pub struct Happening {
    pub when: &'static [Trigger],
    /// 0 is never again.
    pub again_minutes: f32,
    /// Bad news is shown in another colour.
    pub bad: bool,
    pub text: &'static str,
    pub outcomes: &'static [Outcome],
}

fn minutes(m: f32) -> String {
    let m = (m * 10.0).round() / 10.0;
    if m == 1.0 {
        "1 minute".into()
    } else {
        format!("{m} minutes")
    }
}

impl Outcome {
    /// As it stands under an answer. The book is the one it belongs to, which need not be open yet.
    pub fn describe(self, book: &Book) -> String {
        match self {
            Outcome::Goods(r, n) => format!("{n:+.0} {}", r.name().to_lowercase()),
            Outcome::People(n) if n.abs() == 1 => format!("{n:+} citizen"),
            Outcome::People(n) => format!("{n:+} citizens"),
            Outcome::Mood(m, t) => {
                let effects = book.moods.get(usize::from(m)).map_or(&[][..], |m| m.effects);
                let effects: Vec<_> = effects.iter().map(|e| e.describe()).collect();
                format!("{} for {}", effects.join(", "), minutes(t))
            }
            Outcome::Knowledge(n) => format!("{n:+.0} knowledge"),
            Outcome::Culture(n) => format!("{n:+.0} culture"),
            Outcome::Learn(t) => format!("Your people learn {}", t.name()),
            Outcome::Reveal(_) => "Reveals land around you".into(),
            Outcome::Raid(1) => "Raiders come for you".into(),
            Outcome::Raid(n) => format!("{n} bands of raiders come for you"),
            Outcome::Danger(h) => format!("{}, where nature is wild", h.name()),
            Outcome::Troops(k, n) => format!("{n} x {}", book.units[k.index()].0),
            Outcome::Opinion(n) if n > 0.0 => "Realms you have met like you better".into(),
            Outcome::Opinion(_) => "Realms you have met like you less".into(),
            Outcome::Later(..) => "This may have a sequel".into(),
            Outcome::Chance(p, yes, no) => {
                let (yes, no) = (describe(&[], yes, book), describe(&[], no, book));
                format!("{p}% chance: {yes}. Otherwise: {no}")
            }
            Outcome::End(Some(m)) => format!("Ends the scenario with {}", m.name().to_lowercase()),
            Outcome::End(None) => "Ends the scenario without a medal".into(),
        }
    }
}

/// Everything an answer costs and does, in one line.
pub fn describe(price: &[Amount], outcomes: &[Outcome], book: &Book) -> String {
    let price = price.iter().map(|(r, n)| Outcome::Goods(*r, -n).describe(book));
    let all: Vec<_> = price.chain(outcomes.iter().map(|o| o.describe(book))).collect();
    if all.is_empty() {
        "Nothing changes".into()
    } else {
        all.join(", ")
    }
}
