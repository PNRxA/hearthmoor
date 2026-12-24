//! The client's copy of everything the server has told it. Written by `GameClient`, read by `WorldView`.

use hm_content::{BuildingKind, TICKS_PER_SECOND};
use hm_protocol::*;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Instant,
};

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
    /// Seconds to get from `prev` to `view.pos`.
    pub glide: f32,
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
    /// Bumped whenever any building appears, changes kind, tier, state or faith, or goes.
    pub buildings_revision: u32,
    pub units: HashMap<UnitId, UnitTrack>,
    pub pois: HashMap<PoiId, PoiView>,
    pub own: OwnCiv,
    pub civs: Vec<CivPublic>,
    pub chronicle: ChronicleView,
    /// Our notables, stones and gazettes.
    pub folk: FolkView,
    /// Who lives or works where, for places somebody has looked at.
    pub casts: HashMap<BuildingId, Vec<PasserBy>>,
    /// Whoever was asked about last, or that they are gone.
    pub person: Option<(PersonId, Option<PersonView>)>,
    /// Questions about people, sent by `GameClient` on its next frame.
    pub ask_out: Vec<FolkQuery>,
    pub world: WorldInfo,
    pub nature: NatureView,
    pub heroes: HeroesView,
    /// Everybody on the road that we can see.
    pub parties: Vec<PartyView>,
    /// Drained by the renderer each frame.
    pub fx: Vec<Fx>,
    pub cursors: Vec<(PlayerId, String, Pos)>,
    /// Orders from the renderer, sent by `GameClient` on its next frame.
    pub outbox: Vec<Command>,
    pub cursor_out: Option<Pos>,
    /// Arrival and world time of the last update, and by how many seconds updates are usually early or late.
    pub(crate) last_update: Option<(Instant, u64)>,
    pub(crate) jitter: f32,
    /// Since a reconnect: what the server has not mentioned yet and may be gone.
    pub(crate) unconfirmed: Option<Unconfirmed>,
}

pub(crate) struct Unconfirmed {
    buildings: HashSet<BuildingId>,
    units: HashSet<UnitId>,
    pois: HashSet<PoiId>,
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
/// Gliding for longer hides an unsteady line, but shows units further behind where they are.
const MAX_GLIDE_SECS: f32 = 0.6;
/// Ids from here on belong to buildings we ordered and the server has not answered about yet.
const PLANNED: u32 = 0x7000_0000;
/// More units, places to discover or people in buildings than any world has: the most that one realm saw in long games were 261 units.
const TOO_MANY: usize = 16_000;
/// The same for buildings, of which it saw 2,036.
const TOO_MANY_BUILDINGS: usize = 32_000;
/// One-shot effects kept for a renderer that is not draining them.
const MAX_FX: usize = 256;

impl UnitTrack {
    /// Where to draw the unit at `now`.
    pub fn at(&self, now: Instant) -> Pos {
        let t = (now.saturating_duration_since(self.updated).as_secs_f32() / self.glide).min(1.0);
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

    /// Starts a view of a `map_w` by `map_h` world. Returning to the realm we were just playing keeps everything we
    /// know, so that a reconnect shows neither on the map nor in the interface; see [`Self::confirm`].
    pub fn begin(&mut self, civ: CivId, map_w: u16, map_h: u16, start: TilePos) {
        if (self.my_civ, self.map_w, self.map_h, self.start) == (Some(civ), map_w, map_h, start) {
            self.unconfirmed = Some(Unconfirmed {
                buildings: self.buildings.keys().copied().collect(),
                units: self.units.keys().copied().collect(),
                pois: self.pois.keys().copied().collect(),
            });
            self.cursors.clear();
            return;
        }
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
            self.chronicle = old.chronicle;
            self.folk = old.folk;
            self.world = old.world;
            self.nature = old.nature;
            self.heroes = old.heroes;
            self.parties = old.parties;
        }
    }

    /// The server has shown us everything there is after a reconnect: whatever it left out is gone.
    pub fn confirm(&mut self) {
        if let Some(old) = self.unconfirmed.take() {
            self.apply_buildings(vec![], old.buildings.into_iter().collect());
            self.apply_units(vec![], old.units.into_iter().collect(), Instant::now());
            self.apply_pois(vec![], old.pois.into_iter().collect());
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

    /// Learns how steady the line is from an update that shows the world at `tick`.
    pub fn arrived(&mut self, tick: u64, now: Instant) {
        if let Some((then, old)) = self.last_update.replace((now, tick)) {
            let pace = pace_of(self.world.speed.max(1));
            let world = tick.saturating_sub(old) as f32 / (TICKS_PER_SECOND as f32 * pace);
            let late = (now.saturating_duration_since(then).as_secs_f32() - world).abs();
            // More than that is a pause or a reconnect.
            if late < 2.0 {
                let weight = if late > self.jitter { 0.2 } else { 0.03 };
                self.jitter += (late - self.jitter) * weight;
            }
        }
    }

    /// Shows a building at once, before the server has agreed. `order` identifies it for [`Self::settle`].
    pub fn plan(&mut self, order: u32, kind: BuildingKind, at: TilePos) {
        let Some(owner) = self.my_civ else { return };
        let max_hp = kind.def().hp;
        let plan = BuildingView {
            id: planned_id(order),
            kind,
            owner,
            at,
            tier: 1,
            hp: max_hp,
            max_hp,
            state: BuildingState::Constructing(0.0),
            name: None,
            focus: None,
            faith: None,
            detail: None,
        };
        self.apply_buildings(vec![plan], vec![]);
    }

    /// The server has answered an order. A building it agreed to stays until the real one arrives.
    pub fn settle(&mut self, order: u32, agreed: bool) {
        if !agreed {
            self.apply_buildings(vec![], vec![planned_id(order)]);
        }
    }

    /// Forgets plans nobody will answer for any more.
    pub fn drop_plans(&mut self) {
        let plans = self.buildings.keys().copied().filter(|id| is_planned(*id)).collect();
        self.apply_buildings(vec![], plans);
    }

    pub fn apply_buildings(&mut self, changed: Vec<BuildingView>, gone: Vec<BuildingId>) {
        let mut looks_changed = false;
        for id in gone {
            looks_changed |= self.buildings.remove(&id).is_some();
            self.casts.remove(&id);
        }
        // Found once: looking through everything for each of them takes forever in a huge realm.
        let plans: Vec<_> = (self.buildings.values().filter(|b| is_planned(b.id)))
            .map(|b| (b.id, b.at))
            .collect();
        for b in changed {
            if let Some(old) = &mut self.unconfirmed {
                old.buildings.remove(&b.id);
            }
            // The real thing takes the place of our plan.
            if !is_planned(b.id) && Some(b.owner) == self.my_civ {
                for (id, _) in plans.iter().filter(|p| p.1 == b.at) {
                    self.buildings.remove(id);
                }
            }
            let looks = |b: &BuildingView| (b.kind, b.owner, b.at, b.tier, b.state, b.faith);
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
        let glide = (UPDATE_SECS + 2.0 * self.jitter).min(MAX_GLIDE_SECS);
        for view in changed {
            if let Some(old) = &mut self.unconfirmed {
                old.units.remove(&view.id);
            }
            // Glide on from where the unit is drawn right now, so that late or early updates do not make it jump.
            let prev = self.units.get(&view.id).map(|u| u.at(now));
            let prev = prev.filter(|p| p.dist(view.pos) < TELEPORT_TILES).unwrap_or(view.pos);
            let track = UnitTrack {
                view,
                prev,
                updated: now,
                glide,
            };
            self.units.insert(track.view.id, track);
        }
    }

    pub fn apply_pois(&mut self, changed: Vec<PoiView>, gone: Vec<PoiId>) {
        for id in gone {
            self.pois.remove(&id);
        }
        if let Some(old) = &mut self.unconfirmed {
            for p in &changed {
                old.pois.remove(&p.id);
            }
        }
        self.pois.extend(changed.into_iter().map(|p| (p.id, p)));
    }

    /// Whether a server has shown us more than there can be in a world. It could go on until nothing moves any more.
    pub fn is_overfull(&self) -> bool {
        self.units.len() > TOO_MANY || self.pois.len() > TOO_MANY || self.buildings.len() > TOO_MANY_BUILDINGS
    }

    /// Remembers who is where. Whether that can be, see [`Self::is_overfull`].
    #[must_use]
    pub fn apply_places(&mut self, places: Vec<PlaceView>) -> bool {
        self.casts.extend(places.into_iter().map(|p| (p.place, p.people)));
        self.casts.values().map(|people| people.len() + 1).sum::<usize>() <= TOO_MANY
    }

    pub fn push_fx(&mut self, fx: &[Fx]) {
        self.fx.extend_from_slice(fx);
        let excess = self.fx.len().saturating_sub(MAX_FX);
        self.fx.drain(..excess);
    }
}

fn planned_id(order: u32) -> BuildingId {
    BuildingId(PLANNED | (order & 0xff_ffff))
}

/// Whether this building exists only in our plans so far.
pub fn is_planned(id: BuildingId) -> bool {
    id.0 >= PLANNED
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
            cover: Cover::None,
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
            cargo: vec![],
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
    fn an_unsteady_line_glides_longer() {
        let mut m = world();
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        for i in 0..50 {
            m.arrived(i * 2, t0 + ms(200) * i as u32);
        }
        assert!(m.jitter < 1e-3, "{}", m.jitter);
        // Every other update is 120 ms late. Skipped ones do not count as late.
        for i in (50..100).filter(|i| i % 7 != 0) {
            m.arrived(i * 2, t0 + ms(200) * i as u32 + ms(i % 2 * 120));
        }
        assert!((0.08..0.13).contains(&m.jitter), "{}", m.jitter);
        // An hour of nothing teaches nothing.
        let before = m.jitter;
        m.arrived(200, t0 + ms(3_600_000));
        assert_eq!(m.jitter, before);
    }

    #[test]
    fn units_keep_walking_on_an_unsteady_line() {
        // A walk at two tiles a second, updates every 200 ms that arrive 50 to 150 ms later, drawn at 60 Hz.
        let mut m = world();
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let (mut sent, mut last, mut still, mut frames) = (0u64, None, 0, 0);
        for frame in 0..1800u64 {
            let now = frame * 1000 / 60;
            while sent * 200 + 50 + sent * 7919 % 101 <= now {
                m.arrived(sent * 2, t0 + ms(now));
                let view = UnitView {
                    id: UnitId(1),
                    kind: UnitKind::Scout,
                    owner: None,
                    pos: Pos::new(sent as f32 * 0.4, 0.0),
                    hp: 1.0,
                    max_hp: 1.0,
                    activity: UnitActivity::Moving,
                    target: None,
                    stance: Stance::Defensive,
                    rank: 0,
                    cargo: vec![],
                };
                m.apply_units(vec![view], vec![], t0 + ms(now));
                sent += 1;
            }
            let x = m.units.values().next().map(|u| u.at(t0 + ms(now)).x);
            // Give it five seconds to get to know the line.
            if frame > 300
                && let (Some(x), Some(old)) = (x, last)
            {
                frames += 1;
                still += (x - old < 0.001) as u32;
            }
            last = x;
        }
        assert!(still * 50 < frames, "stood still in {still} of {frames} frames");
        assert!(sent as f32 * 0.4 - last.unwrap() < 2.0, "not too far behind");
    }

    #[test]
    fn plans_show_until_the_server_answers() {
        let mut m = world();
        let at = TilePos::new(2, 2);
        m.plan(7, BuildingKind::House, at);
        m.plan(8, BuildingKind::House, TilePos::new(0, 0));
        assert_eq!(m.buildings.len(), 2);
        m.settle(8, false);
        m.settle(7, true);
        assert_eq!(m.buildings.values().map(|b| b.at).collect::<Vec<_>>(), [at]);
        assert!(m.buildings.keys().all(|id| is_planned(*id)));
        let real = BuildingView {
            id: BuildingId(1),
            ..m.buildings.values().next().unwrap().clone()
        };
        m.apply_buildings(vec![real], vec![]);
        assert_eq!(m.buildings.keys().collect::<Vec<_>>(), [&BuildingId(1)]);
        m.plan(9, BuildingKind::Well, at);
        m.drop_plans();
        assert_eq!(m.buildings.len(), 1);
    }

    #[test]
    fn no_world_is_that_full() {
        let mut m = world();
        let poi = |id| PoiView {
            id: PoiId(id),
            kind: PoiKind::Ruins,
            at: TilePos::new(0, 0),
            spent: false,
        };
        let most = TOO_MANY as u32;
        // Again and again the same, or others while the old ones go, is what every server does.
        for _ in 0..3 {
            m.apply_pois((0..most).map(poi).collect(), vec![]);
        }
        m.apply_pois(vec![poi(most)], vec![PoiId(0)]);
        assert!(!m.is_overfull());
        m.apply_pois(vec![poi(most + 1)], vec![]);
        assert!(m.is_overfull());

        let place = |id, people| PlaceView {
            place: BuildingId(id),
            people: vec![
                PasserBy {
                    id: PersonId(0),
                    name: String::new(),
                    look: Default::default(),
                    age: 0,
                    work: None,
                    home: None,
                };
                people
            ],
        };
        assert!((0..50).all(|_| m.apply_places((0..100).map(|id| place(id, 128)).collect())));
        assert!(!m.apply_places((100..most).map(|id| place(id, 0)).collect()));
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
            focus: None,
            faith: None,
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
    fn a_reconnect_does_not_show() {
        let mut m = world();
        let poi = |id| PoiView {
            id: PoiId(id),
            kind: PoiKind::Ruins,
            at: TilePos::new(0, 0),
            spent: false,
        };
        m.apply_pois(vec![poi(1), poi(2)], vec![]);
        let session = m.session;
        m.begin(CivId(1), 4, 3, TilePos::new(1, 1));
        assert_eq!((m.session, m.pois.len()), (session, 2));
        m.apply_pois(vec![poi(2), poi(3)], vec![]);
        m.confirm();
        let mut left: Vec<_> = m.pois.keys().map(|p| p.0).collect();
        left.sort();
        assert_eq!(left, [2, 3]);
        // Only once, and nothing to do at any other time.
        m.confirm();
        assert_eq!(m.pois.len(), 2);
        m.begin(CivId(1), 5, 3, TilePos::new(1, 1));
        assert!(m.session > session && m.pois.is_empty(), "another world");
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
