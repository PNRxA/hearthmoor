//! Governors, towns, deeds and the chronicle, as the client sees them.

use crate::*;
use hm_content::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernorView {
    /// For candidates, their place in the list instead.
    pub id: u32,
    pub name: String,
    /// `portrait/governor_<face>`
    pub face: u8,
    pub character: GovernorTrait,
    pub quirk: String,
    pub level: u8,
    /// 0..1 of the way to the next level.
    pub progress: f32,
    pub town: Option<BuildingId>,
    /// 0..100. Those who fall to 0 leave.
    pub loyalty: u8,
    /// What they are asking for, and for how many ticks more.
    pub plea: Option<(Plea, u32)>,
    pub days_served: u32,
}

/// What a town hall is busy with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TownWork {
    /// The next better hall.
    Hall,
    Project(Project),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TownView {
    pub town: BuildingId,
    pub focus: Option<Focus>,
    /// 0..=5
    pub rank: u8,
    pub renown: f32,
    /// Of fitting buildings that are at work, which is also the renown gained per minute.
    pub weight: u32,
    /// Level of the hall, 1..=4.
    pub hall: u8,
    pub done: Vec<Project>,
    /// What is going on, and how far it is, 0..1.
    pub work: Option<(TownWork, f32)>,
    /// Share of the realm's people who live here, 0..1.
    pub share: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeedView {
    pub deed: Deed,
    /// Whoever did it first in this era, or ever, if it can be done only once.
    pub holder: Option<CivId>,
    pub progress: u32,
    pub goal: u32,
}

/// Everything about a realm that this module is for. Part of [`OwnCiv`].
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct LifeView {
    pub governors: Vec<GovernorView>,
    /// Those who offer their service, and for how many ticks more.
    pub candidates: Vec<GovernorView>,
    pub candidates_ticks: u32,
    /// How many governors there is work for.
    pub seats: u8,
    /// Gold paid on arrival.
    pub fee: u32,
    pub towns: Vec<TownView>,
    /// Finished chapters of the [`SAGA`], and how far the current one is.
    pub saga: u8,
    pub saga_progress: u32,
    pub deeds: Vec<DeedView>,
    /// Who the open dilemma is about, if it is anyone in particular.
    pub about: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChronicleKind {
    Founded,
    Town,
    Age,
    Wonder,
    War,
    Peace,
    Conquest,
    Fallen,
    Deed,
    Governor,
    Feast,
    Era,
    Faith,
    Agent,
    /// Floods, fires and beasts.
    Wild,
    /// Those who became known, and those who are missed.
    People,
    /// Heroes, and where they went.
    Heroes,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChronicleEvent {
    pub tick: u64,
    pub civ: Option<CivId>,
    pub kind: ChronicleKind,
    pub text: String,
}

/// How one realm fared, measured every [`ChronicleView::every`] ticks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChronicleLine {
    pub civ: CivId,
    /// Measurements before it was founded.
    pub skip: u16,
    /// Score and population.
    pub points: Vec<(u32, u32)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EraView {
    /// The first is 1.
    pub era: u32,
    pub winner: CivId,
    pub winner_name: String,
    pub ended: u64,
}

/// The story of the world as a realm knows it: its own and that of those it has met. Everything becomes known to all
/// when an era ends.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct ChronicleView {
    /// Of the present, the first being 1.
    pub era: u32,
    pub past: Vec<EraView>,
    pub every: u32,
    pub lines: Vec<ChronicleLine>,
    /// Oldest first.
    pub events: Vec<ChronicleEvent>,
}
