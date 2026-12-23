//! People, as the client sees them. Who lives and works where is only sent when somebody looks; see `folk` in the
//! simulation.

use crate::*;
use hm_content::*;
use serde::{Deserialize, Serialize};

/// Places one [`FolkQuery`] may ask about.
pub const MAX_PLACES: usize = 48;

/// Somebody who may be seen in the street.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasserBy {
    pub id: PersonId,
    pub name: String,
    /// Index into [`LOOKS`].
    pub look: u8,
    pub age: u8,
    /// Where they work and live. Only sent to their own rulers.
    pub work: Option<BuildingId>,
    pub home: Option<BuildingId>,
}

/// Those who live in a home, or work anywhere else.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceView {
    pub place: BuildingId,
    pub people: Vec<PasserBy>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FolkQuery {
    /// Who is to be found there: at most [`MAX_PLACES`]. Places out of sight are left out of the answer.
    Places(Vec<BuildingId>),
    Person(PersonId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tie {
    Partner,
    Parent,
    Child,
    Sibling,
    /// Under the same roof, and no relation.
    Housemate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KinView {
    pub id: PersonId,
    pub name: String,
    pub look: u8,
    pub age: u8,
    pub tie: Tie,
}

/// What two families have to do with each other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BondView {
    pub feud: bool,
    /// Family names, and somebody from each.
    pub families: [String; 2],
    pub heads: [PersonId; 2],
    pub cause: String,
    pub since: u64,
}

/// An entry in the story of a life.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageView {
    pub tick: u64,
    pub text: String,
}

/// The part of somebody's life that only their own rulers get to hear about.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PersonDetail {
    pub nature: Nature,
    /// "Smith", or whatever takes the place of a trade.
    pub job: String,
    pub work: Option<BuildingId>,
    /// "Cottage in Oakhearth"
    pub address: String,
    pub home: Option<BuildingId>,
    /// The squad they are with.
    pub unit: Option<UnitId>,
    pub faith: Option<Faith>,
    pub thought: String,
    pub kin: Vec<KinView>,
    pub bonds: Vec<BondView>,
    /// Oldest first.
    pub tale: Vec<PageView>,
    pub fame: Vec<Fame>,
    /// The titles among them that help the realm. Only so many do at a time.
    pub helps: Vec<Fame>,
    pub pinned: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PersonView {
    pub id: PersonId,
    pub civ: CivId,
    pub name: String,
    pub look: u8,
    pub age: u8,
    pub detail: Option<Box<PersonDetail>>,
}

/// One of the few a realm talks about.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NotableView {
    pub id: PersonId,
    pub name: String,
    pub look: u8,
    pub age: u8,
    pub fame: Vec<Fame>,
    /// The titles among them that help the realm.
    pub helps: Vec<Fame>,
    /// Where they live.
    pub at: Option<TilePos>,
    /// The squad they are with, or the ship it is aboard.
    pub unit: Option<UnitId>,
    /// The latest page of their story.
    pub latest: String,
    pub pinned: bool,
}

/// A grave or a statue. Stands on open ground and is in nobody's way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoneView {
    pub id: PersonId,
    pub at: TilePos,
    pub statue: bool,
    pub name: String,
    pub look: u8,
    /// What they were known for, or "".
    pub title: String,
    pub words: String,
    pub age: u8,
    pub tick: u64,
    /// In a realm of ours, or of somebody else.
    pub ours: bool,
}

/// One issue of the town gazette.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GazetteView {
    pub issue: u16,
    pub tick: u64,
    pub name: String,
    pub motto: String,
    /// Headline and body, the most important first. Never empty.
    pub stories: Vec<(String, String)>,
    pub small: Vec<String>,
    pub register: Vec<String>,
    pub letter: String,
    pub ads: Vec<String>,
    pub weather: String,
}

/// What a realm knows about its people without asking. Sent when it changes.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct FolkView {
    pub notables: Vec<NotableView>,
    /// Those whose lives we follow, famous or not.
    pub pins: Vec<NotableView>,
    /// Those in sight, and the others as we last saw them.
    pub stones: Vec<StoneView>,
    pub bonds: Vec<BondView>,
    /// Latest last.
    pub gazettes: Vec<GazetteView>,
    pub children: u32,
    pub elders: u32,
    pub couples: u32,
    /// With a squad or at sea.
    pub away: u32,
}
