//! What a realm knows about the moods of the land and the beasts in it. See `nature` in the simulation.

use crate::*;
use hm_content::*;
use serde::{Deserialize, Serialize};

/// How far along a danger is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HazardStage {
    /// The signs are there. Time to prepare.
    Omen,
    Raging,
    /// It is over, and help is still welcome.
    Aftermath,
}

/// A neighbour in the path of a danger, who could use help.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AidView {
    pub to: CivId,
    pub cost: Vec<(Resource, f32)>,
    /// We have sent some already.
    pub sent: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HazardView {
    pub id: u32,
    pub kind: Hazard,
    pub at: TilePos,
    pub radius: f32,
    pub stage: HazardStage,
    /// Until the next stage.
    pub ticks_left: u32,
    /// How hard it hits, 1 (mild) to 3 (hard).
    pub force: u8,
    /// How many of our buildings are in its path, and how many of them are protected.
    pub exposed: u16,
    pub ready: u16,
    /// Whether any of our land is in its path.
    pub ours: bool,
    pub aid: Vec<AidView>,
}

/// Whether a danger centred on `at` reaches a place. Its edge is a little ragged. The client uses this only for looks.
pub fn hazard_reaches(at: TilePos, radius: f32, p: Pos) -> bool {
    let c = at.center();
    let (dx, dy) = (p.x - c.x, p.y - c.y);
    let bend = (dy.atan2(dx) * 5.0 + f32::from(at.x)).sin() + (dy.atan2(dx) * 3.0 - f32::from(at.y)).sin();
    dx.hypot(dy) <= radius * (0.93 + 0.035 * bend)
}

/// A stroll in a straight line that began at tick `since`. Whoever knows it knows where the walker is at any time, so
/// nothing needs to be sent while it lasts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Walk {
    pub from: TilePos,
    pub to: TilePos,
    pub since: u64,
    /// Tiles per second.
    pub speed: f32,
}

impl Walk {
    pub fn resting(at: TilePos) -> Self {
        Self {
            from: at,
            to: at,
            since: 0,
            speed: 1.0,
        }
    }
    /// How far along it is at a tick, 0..1.
    pub fn part(&self, tick: f64) -> f32 {
        let far = self.from.center().dist(self.to.center());
        let gone = self.speed * (tick - self.since as f64).max(0.0) as f32 / TICKS_PER_SECOND as f32;
        if far <= gone { 1.0 } else { gone / far }
    }
    pub fn pos(&self, tick: f64) -> Pos {
        let (a, b, t) = (self.from.center(), self.to.center(), self.part(tick));
        Pos::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
    }
}

/// A herd in sight.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HerdView {
    pub id: u32,
    pub kind: Beast,
    pub heads: u8,
    pub walk: Walk,
    /// Hungry wolves on the prowl.
    pub bold: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LegendView {
    pub legend: Legend,
    pub fate: LegendFate,
    /// Who settled it.
    pub by: Option<CivId>,
    /// How often we have seen it, up to [`SIGHTINGS`].
    pub seen: u8,
    /// Where it was last seen by us.
    pub last: Option<TilePos>,
    /// Where it is, while it is in sight.
    pub walk: Option<Walk>,
    /// Tracks in land we know, oldest first.
    pub trail: Vec<TilePos>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NatureView {
    /// `None` in worlds where nature keeps quiet.
    pub wildness: Option<Wildness>,
    /// Where the wind blows to, in radians. 0 is east, a quarter turn is south.
    pub wind: f32,
    pub hazards: Vec<HazardView>,
    pub herds: Vec<HerdView>,
    /// Those we have heard of.
    pub legends: Vec<LegendView>,
    /// How many dangers our realm has come through, and how often we have sent help.
    pub weathered: u32,
    pub helped: u32,
}
