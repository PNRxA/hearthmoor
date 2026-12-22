//! The client's copy of everything the server has told it. Written by `GameClient`, read by `WorldView`.

use hm_protocol::*;
use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Instant};

pub type SharedMirror = Rc<RefCell<Mirror>>;

thread_local! {
    static MIRROR: SharedMirror = Rc::default();
}

/// The one mirror. Godot calls both node classes on the main thread.
pub fn mirror() -> SharedMirror {
    MIRROR.with(Rc::clone)
}

/// A unit plus what is needed to glide it between 5 Hz updates.
#[derive(Clone, Debug)]
pub struct UnitTrack {
    pub view: UnitView,
    pub prev: Pos,
    pub updated: Instant,
}

#[derive(Default)]
pub struct Mirror {
    /// Bumped on `Welcome`; a renderer seeing a new value starts from scratch.
    pub session: u32,
    pub map_w: u16,
    pub map_h: u16,
    pub start: TilePos,
    pub my_civ: Option<CivId>,
    pub tiles: Vec<Option<Tile>>,
    pub sight: Vec<Sight>,
    /// Bumped whenever `sight` changes.
    pub sight_revision: u32,
    /// Tile indices changed since the renderer last drained them.
    pub dirty_tiles: Vec<u32>,
    pub buildings: HashMap<BuildingId, BuildingView>,
    /// Bumped whenever any building appears, changes kind, tier or state, or goes.
    pub buildings_revision: u32,
    pub units: HashMap<UnitId, UnitTrack>,
    pub pois: HashMap<PoiId, PoiView>,
    pub own: OwnCiv,
    pub civs: Vec<CivPublic>,
    pub world: WorldInfo,
    /// Drained by the renderer each frame.
    pub fx: Vec<Fx>,
    pub cursors: Vec<(PlayerId, String, Pos)>,
    /// Orders from the renderer, sent by `GameClient` on its next frame.
    pub outbox: Vec<Command>,
    pub cursor_out: Option<Pos>,
}

impl Mirror {
    pub fn tile(&self, p: TilePos) -> Option<Tile> {
        (p.x < self.map_w && p.y < self.map_h).then(|| self.tiles[p.y as usize * self.map_w as usize + p.x as usize])?
    }
    pub fn sight_at(&self, p: TilePos) -> Sight {
        if p.x >= self.map_w || p.y >= self.map_h {
            return Sight::Unknown;
        }
        self.sight.get(p.y as usize * self.map_w as usize + p.x as usize).copied().unwrap_or_default()
    }
    pub fn civ(&self, id: CivId) -> Option<&CivPublic> {
        self.civs.iter().find(|c| c.id == id)
    }
    pub fn building_at(&self, p: TilePos) -> Option<&BuildingView> {
        self.buildings.values().find(|b| {
            let s = b.kind.def().size as u16;
            (b.at.x..b.at.x + s).contains(&p.x) && (b.at.y..b.at.y + s).contains(&p.y)
        })
    }
}
