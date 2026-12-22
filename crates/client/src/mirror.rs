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
        self.sight
            .get(p.y as usize * self.map_w as usize + p.x as usize)
            .copied()
            .unwrap_or_default()
    }
    pub fn civ(&self, id: CivId) -> Option<&CivPublic> {
        self.civs.iter().find(|c| c.id == id)
    }
}

/// Time between server updates, over which units glide.
pub const UPDATE_SECS: f32 = 0.2;
/// A unit that moved further than this in one update did not walk there.
const TELEPORT_TILES: f32 = 4.0;
/// One-shot effects kept for a renderer that is not draining them.
const MAX_FX: usize = 256;

impl UnitTrack {
    /// Where to draw the unit at `now`.
    pub fn at(&self, now: Instant) -> Pos {
        let t = (now.saturating_duration_since(self.updated).as_secs_f32() / UPDATE_SECS).min(1.0);
        Pos {
            x: self.prev.x + (self.view.pos.x - self.prev.x) * t,
            y: self.prev.y + (self.view.pos.y - self.prev.y) * t,
        }
    }
}

/// Changes to the world as they come in from the server.
impl Mirror {
    /// Forgets everything, as at the start.
    pub fn clear(&mut self) {
        *self = Self {
            session: self.session + 1,
            sight_revision: self.sight_revision + 1,
            buildings_revision: self.buildings_revision + 1,
            ..Self::default()
        };
    }

    /// Starts a fresh view of a `map_w` by `map_h` world. Returning to the civ we were just playing keeps what
    /// we know of the realm itself, so that the interface does not flicker.
    pub fn begin(&mut self, civ: CivId, map_w: u16, map_h: u16, start: TilePos) {
        let old = std::mem::take(self);
        let tiles = map_w as usize * map_h as usize;
        *self = Self {
            session: old.session + 1,
            sight_revision: old.sight_revision + 1,
            buildings_revision: old.buildings_revision + 1,
            map_w,
            map_h,
            start,
            my_civ: Some(civ),
            tiles: vec![None; tiles],
            sight: vec![Sight::Unknown; tiles],
            ..Self::default()
        };
        if old.my_civ == Some(civ) {
            self.own = old.own;
            self.civs = old.civs;
            self.world = old.world;
        }
    }

    pub fn apply_tiles(&mut self, changed: Vec<(u32, Tile)>) {
        for (i, tile) in changed {
            if let Some(slot) = self.tiles.get_mut(i as usize) {
                *slot = Some(tile);
                self.dirty_tiles.push(i);
            }
        }
        if self.dirty_tiles.len() > 2 * self.tiles.len() {
            self.dirty_tiles.sort_unstable();
            self.dirty_tiles.dedup();
        }
    }

    pub fn apply_sight(&mut self, packed: &[u8]) {
        self.sight = unpack_sight(packed, self.tiles.len());
        self.sight_revision += 1;
    }

    pub fn apply_buildings(&mut self, changed: Vec<BuildingView>, gone: Vec<BuildingId>) {
        let mut looks_changed = false;
        for id in gone {
            looks_changed |= self.buildings.remove(&id).is_some();
        }
        for b in changed {
            let looks = |b: &BuildingView| (b.kind, b.owner, b.at, b.tier, b.state);
            let new = looks(&b);
            let old = self.buildings.insert(b.id, b);
            looks_changed |= old.as_ref().map(looks) != Some(new);
        }
        self.buildings_revision += looks_changed as u32;
    }

    pub fn apply_units(&mut self, changed: Vec<UnitView>, gone: Vec<UnitId>, now: Instant) {
        for id in gone {
            self.units.remove(&id);
        }
        for view in changed {
            // Glide on from where the unit is drawn right now, so that late or early updates do not make it jump.
            let prev = self.units.get(&view.id).map(|u| u.at(now));
            let prev = prev.filter(|p| p.dist(view.pos) < TELEPORT_TILES).unwrap_or(view.pos);
            let updated = now;
            self.units.insert(view.id, UnitTrack { view, prev, updated });
        }
    }

    pub fn apply_pois(&mut self, changed: Vec<PoiView>, gone: Vec<PoiId>) {
        for id in gone {
            self.pois.remove(&id);
        }
        self.pois.extend(changed.into_iter().map(|p| (p.id, p)));
    }

    pub fn push_fx(&mut self, fx: &[Fx]) {
        self.fx.extend_from_slice(fx);
        let excess = self.fx.len().saturating_sub(MAX_FX);
        self.fx.drain(..excess);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hm_content::*;
    use std::time::Duration;

    fn world() -> Mirror {
        let mut m = Mirror::default();
        m.begin(CivId(1), 4, 3, TilePos::new(1, 1));
        m
    }

    #[test]
    fn tiles_and_sight() {
        let mut m = world();
        let tile = Tile {
            terrain: Terrain::Grass,
            feature: Feature::None,
            road: false,
            owner: None,
        };
        m.apply_tiles(vec![(5, tile), (99, tile)]);
        assert_eq!(m.tile(TilePos::new(1, 1)), Some(tile));
        assert_eq!(m.dirty_tiles, [5]);
        let rev = m.sight_revision;
        m.apply_sight(&[0b10]);
        assert_eq!(m.sight_at(TilePos::new(0, 0)), Sight::Visible);
        assert_eq!(m.sight.len(), 12);
        assert_ne!(m.sight_revision, rev);
    }

    #[test]
    fn units_glide() {
        let mut m = world();
        let unit = |x| UnitView {
            id: UnitId(1),
            kind: UnitKind::Scout,
            owner: None,
            pos: Pos::new(x, 0.0),
            hp: 1.0,
            max_hp: 1.0,
            activity: UnitActivity::Moving,
            target: None,
            stance: Stance::Defensive,
            rank: 0,
        };
        let t0 = Instant::now();
        let step = Duration::from_millis(100);
        let x = |m: &Mirror, t| m.units[&UnitId(1)].at(t).x;
        m.apply_units(vec![unit(0.0)], vec![], t0);
        assert_eq!(x(&m, t0), 0.0);
        m.apply_units(vec![unit(1.0)], vec![], t0 + step);
        assert!((x(&m, t0 + step * 2) - 0.5).abs() < 1e-3);
        // An early update continues from the drawn position.
        m.apply_units(vec![unit(2.0)], vec![], t0 + step * 2);
        assert!((x(&m, t0 + step * 2) - 0.5).abs() < 1e-3);
        assert_eq!(x(&m, t0 + step * 9), 2.0);
        m.apply_units(vec![unit(50.0)], vec![], t0 + step * 9);
        assert_eq!(x(&m, t0 + step * 9), 50.0);
        m.apply_units(vec![], vec![UnitId(1)], t0);
        assert!(m.units.is_empty());
    }

    #[test]
    fn building_revision_ignores_invisible_changes() {
        let mut m = world();
        let mut b = BuildingView {
            id: BuildingId(1),
            kind: BuildingKind::House,
            owner: CivId(1),
            at: TilePos::new(0, 0),
            tier: 1,
            hp: 9.0,
            max_hp: 9.0,
            state: BuildingState::Passive,
            name: None,
            detail: None,
        };
        let mut changed = |b: &BuildingView, gone: Vec<BuildingId>| {
            let old = m.buildings_revision;
            m.apply_buildings(if gone.is_empty() { vec![b.clone()] } else { vec![] }, gone);
            m.buildings_revision != old
        };
        assert!(changed(&b, vec![]));
        b.hp = 5.0;
        assert!(!changed(&b, vec![]));
        b.tier = 2;
        assert!(changed(&b, vec![]));
        assert!(changed(&b, vec![b.id]));
        assert!(!changed(&b, vec![b.id]));
    }

    #[test]
    fn realm_survives_a_reconnect_only() {
        let mut m = world();
        m.own.population = 9;
        m.begin(CivId(1), 4, 3, TilePos::default());
        assert_eq!(m.own.population, 9);
        m.begin(CivId(2), 4, 3, TilePos::default());
        assert_eq!(m.own.population, 0);
        let session = m.session;
        m.clear();
        assert!(m.session > session && m.my_civ.is_none() && m.tiles.is_empty());
    }
}
