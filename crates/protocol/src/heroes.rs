//! Heroes, relics and expeditions as one realm knows them. Times are ticks since the beginning of the world, so that a view
//! that only grows older is not news. See `heroes` in the simulation.

use crate::*;
use hm_content::*;
use serde::{Deserialize, Serialize};

/// What a hero is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeroPost {
    Home,
    /// At the head of a squad.
    Leading(UnitId),
    /// With the expedition of this number.
    Away(u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeroView {
    pub id: PersonId,
    pub name: String,
    /// Index into [`LOOKS`].
    pub look: u8,
    pub age: u8,
    pub calling: Calling,
    pub level: u8,
    pub xp: u32,
    /// Experience the next level takes, or 0 at the last.
    pub next: u32,
    /// With everything they know and carry.
    pub crafts: [u8; Craft::COUNT],
    pub knacks: Vec<Knack>,
    /// To choose from, if a new level has been reached.
    pub offer: Option<[Knack; 2]>,
    /// One for each [`Slot`].
    pub gear: [Option<Relic>; Slot::COUNT],
    pub post: HeroPost,
    /// Hurt until then, or 0.
    pub hurt_until: u64,
    /// How they came to take to the road.
    pub story: String,
    pub trips: u16,
    pub since: u64,
}

/// Somebody who would like to be a hero.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AskingView {
    /// If they are one of our own.
    pub person: Option<PersonId>,
    pub name: String,
    pub look: u8,
    pub age: u8,
    pub calling: Calling,
    pub story: String,
    pub fee: u32,
    pub until: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelicPlace {
    Stored,
    Carried(PersonId),
    Shown(BuildingId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelicView {
    pub relic: Relic,
    pub place: RelicPlace,
    /// On display, and one of those that do something for the realm.
    pub works: bool,
}

/// A place on the map as this realm last knew it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SiteView {
    pub id: u32,
    pub quest: Quest,
    pub at: TilePos,
    /// 1 to 3. Further is harder, and pays better.
    pub depth: u8,
    /// Nothing is left there.
    pub spent: bool,
    /// Ticks to get there at a walk.
    pub way: u32,
    /// What still stands in the way, or "".
    pub needs: String,
}

/// An expedition that leaves the map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WayView {
    pub quest: Quest,
    pub depth: u8,
    pub way: u32,
    /// What still stands in the way, or "".
    pub needs: String,
    /// Closed until then, or 0.
    pub rests_until: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TripStage {
    /// Waiting for friends to join.
    Gathering,
    Walking,
    /// Somebody has to decide.
    Deciding,
    /// Between two scenes.
    Resting,
    Returning,
}

/// How likely a choice is to go well, and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OddsView {
    /// 0 to 100.
    pub chance: u8,
    /// Who would try it.
    pub who: String,
    pub why: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TripPage {
    pub scene: Scene,
    pub choice: u8,
    pub won: bool,
    /// What happened, and what it brought.
    pub text: String,
    pub finds: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TripMember {
    pub civ: CivId,
    pub id: PersonId,
    pub name: String,
    pub look: u8,
    pub age: u8,
    pub calling: Calling,
    pub level: u8,
    pub hurt: bool,
}

/// An expedition that people of ours are on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TripView {
    pub id: u32,
    /// Whose it is. Only they decide.
    pub civ: CivId,
    pub ally: Option<CivId>,
    pub quest: Quest,
    pub depth: u8,
    pub party: Vec<TripMember>,
    pub kit: Vec<Kit>,
    pub stage: TripStage,
    pub since: u64,
    /// When this stage ends by itself.
    pub until: u64,
    /// Counts the scenes, so that an answer cannot hit the wrong one.
    pub step: u8,
    pub steps: u8,
    pub scene: Option<Scene>,
    /// The other realm in the scene, if there is one.
    pub other: String,
    pub odds: Vec<OddsView>,
    /// What our friends would do.
    pub advice: Option<u8>,
    pub pages: Vec<TripPage>,
    /// What they carry home so far.
    pub haul: String,
}

/// An ally's expedition that we could still join.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InviteView {
    pub id: u32,
    pub civ: CivId,
    pub quest: Quest,
    pub depth: u8,
    pub party: Vec<TripMember>,
    pub until: u64,
}

/// People on the road, as anyone sees them who can see where they are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PartyView {
    pub id: u32,
    pub civ: CivId,
    pub walk: Walk,
    /// Index into [`LOOKS`] and age of each of them.
    pub looks: Vec<[u8; 2]>,
}

/// An expedition that is over.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PastTrip {
    /// The number it had as a [`TripView`].
    pub id: u32,
    pub quest: Quest,
    pub tick: u64,
    pub names: String,
    pub haul: String,
    pub pages: Vec<TripPage>,
    /// Nobody came back from it.
    pub lost: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HeroesView {
    /// Whether there are heroes in this world at all.
    pub on: bool,
    /// How many heroes the realm can have.
    pub most: u8,
    pub heroes: Vec<HeroView>,
    pub asking: Option<AskingView>,
    pub relics: Vec<RelicView>,
    /// Buildings of ours with room to show a relic.
    pub shelves: Vec<BuildingId>,
    pub sites: Vec<SiteView>,
    pub ways: Vec<WayView>,
    pub trips: Vec<TripView>,
    pub invites: Vec<InviteView>,
    /// Pieces of the old map.
    pub pieces: u8,
    pub past: Vec<PastTrip>,
    /// Who was first at the first fire, if anybody was.
    pub fire: String,
    /// Expeditions of ours that came home.
    pub done: u32,
}
