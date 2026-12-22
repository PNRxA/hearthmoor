//! Faiths and agents, as the client sees them.

use crate::*;
use hm_content::*;
use serde::{Deserialize, Serialize};

/// A faith that somebody has founded. How far it has come is no secret.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreedView {
    pub faith: Faith,
    pub tenets: [Tenet; TENETS],
    /// Who founded it, alive or not.
    pub founder: CivId,
    /// Who holds the place where it was founded, and gets its letters.
    pub keeper: Option<CivId>,
    /// The name of that place, if we have met its owner.
    pub cradle: String,
    /// Towns that keep it, and people everywhere who do.
    pub towns: u16,
    pub followers: u32,
}

/// What people in one of our towns believe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlockView {
    pub town: BuildingId,
    /// The faith the town keeps.
    pub keeps: Option<Faith>,
    /// In percent, largest first. The rest have not made up their minds.
    pub shares: Vec<(Faith, u8)>,
    /// How loud each faith is heard, loudest first.
    pub voices: Vec<(Faith, f32)>,
}

/// Part of [`OwnCiv`].
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct FaithView {
    /// Of the whole world, in the order they were founded.
    pub creeds: Vec<CreedView>,
    pub towns: Vec<FlockView>,
    /// What most of our people believe.
    pub ours: Option<Faith>,
    /// The one we founded ourselves.
    pub founded: Option<Faith>,
    pub stance: Option<FaithStance>,
    /// Ticks until it may be changed again.
    pub stance_wait: u32,
    /// Culture and gold it takes to found a faith now.
    pub need_culture: u32,
    pub fee: u32,
    /// What stands in the way of founding one.
    pub refusal: Option<CommandError>,
    /// Followers in other realms of the faiths we keep, and the gold and culture they send each minute.
    pub abroad: u32,
    pub letters: (f32, f32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AgentState {
    /// Learning the trade.
    Learning,
    /// At home with nothing to do.
    Home,
    /// On the way to an errand.
    Away,
    /// Busy with it.
    Working,
    /// Keeping watch or standing guard until called home.
    Settled,
    /// In place, but everybody there is on their guard. Goes to work as soon as it is their turn.
    Waiting,
    Returning,
    /// Held by another realm, which wants this much gold.
    Captive {
        by: CivId,
        ransom: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentView {
    pub id: u32,
    pub name: String,
    /// `portrait/agent_<face>`
    pub face: u8,
    pub quirk: String,
    /// 1..=3
    pub level: u8,
    /// Errands that went well, and how many more it takes to the next level.
    pub done: u32,
    pub lessons: u32,
    pub state: AgentState,
    /// Until the present state ends. 0 if that is open.
    pub ticks_left: u32,
    pub mission: Option<Mission>,
    pub town: Option<BuildingId>,
    pub place: String,
}

/// A town an agent could be sent to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TargetView {
    pub town: BuildingId,
    pub name: String,
    pub owner: CivId,
    /// In percent, by mission, for agents of each level. The last mission is not for abroad.
    pub odds: Vec<[u8; AGENT_LEVELS]>,
    /// Chance of ending up in a cell, in percent, likewise.
    pub risk: Vec<[u8; AGENT_LEVELS]>,
    /// What makes it easier or harder than usual, in percent.
    pub factors: Vec<(String, i8)>,
    /// Why nobody may be sent there at all, or not on a harmful errand.
    pub refusal: Option<CommandError>,
    pub harm_refusal: Option<CommandError>,
    /// We have eyes on the town. Otherwise its name and towers are as last seen, and what cannot be known from afar is
    /// left out of the factors and the odds.
    pub fresh: bool,
    /// Ticks a harmful errand would have to wait there, as far as we can tell.
    pub wait: u32,
}

/// Somebody else's agent in one of our cells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CaptiveView {
    pub agent: u32,
    pub name: String,
    pub face: u8,
    pub from: CivId,
    pub ransom: u32,
    /// Until they are let go, because they are eating too much.
    pub ticks_left: u32,
}

/// Part of [`OwnCiv`].
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct AgentsView {
    pub agents: Vec<AgentView>,
    pub captives: Vec<CaptiveView>,
    pub targets: Vec<TargetView>,
    /// How many agents we may have, and what the next one costs.
    pub most: u8,
    pub fee: u32,
    /// What stands in the way of taking on another.
    pub refusal: Option<CommandError>,
    /// Ticks in which nobody can do us harm, because somebody just did.
    pub peace: u32,
}
