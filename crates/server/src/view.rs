//! Replication: what each civ can see, and what each player has already been told.
//!
//! [`CivView`] is computed once per civ and stamps everything that changes with a revision. A player only
//! remembers the revisions it was sent, so several players can share a civ cheaply, and a player on a slow
//! line simply skips updates: the next one it takes contains the newest state of whatever it missed.

use crate::net::Outbox;
use hm_protocol::*;
use hm_sim::Sim;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, hash_map::Entry},
    hash::Hash,
};

/// Tiles per `Tiles` frame (about 30 kB).
const TILES_PER_FRAME: usize = 4096;
/// Tiles sent to one player per update, so that a big map does not delay everything else.
const TILES_PER_UPDATE: usize = 4 * TILES_PER_FRAME;
/// The same for somebody on a slow line, who still wants to see something of the map.
const TILES_AT_LEAST: usize = 512;
/// About.
const BYTES_PER_TILE: usize = 8;
const ENTITIES_PER_FRAME: usize = 256;

/// One replicated thing: the newest version, the rounded version that was last considered a change, and when.
struct Tracked<T> {
    view: T,
    key: T,
    rev: u32,
}

struct Table<K, T>(HashMap<K, Tracked<T>>);

impl<K, T> Default for Table<K, T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<K: Copy + Eq + Hash, T: PartialEq + Clone> Table<K, T> {
    fn put(&mut self, id: K, view: T, round: impl Fn(&mut T), rev: u32) {
        let mut key = view.clone();
        round(&mut key);
        match self.0.entry(id) {
            Entry::Occupied(mut e) => {
                let t = e.get_mut();
                if t.key != key {
                    *t = Tracked { view, key, rev };
                }
            }
            Entry::Vacant(e) => {
                e.insert(Tracked { view, key, rev });
            }
        }
    }

    /// Everything the player lacks or has an old version of, and everything it has that no longer exists.
    fn diff(&self, sent: &mut HashMap<K, u32>) -> (Vec<T>, Vec<K>) {
        let mut gone = Vec::new();
        sent.retain(|id, _| {
            let keep = self.0.contains_key(id);
            if !keep {
                gone.push(*id);
            }
            keep
        });
        let mut changed = Vec::new();
        for (id, t) in &self.0 {
            if sent.insert(*id, t.rev) != Some(t.rev) {
                changed.push(t.view.clone());
            }
        }
        (changed, gone)
    }
}

/// Rounds to `steps` per unit.
fn round(v: &mut f32, steps: f32) {
    *v = (*v * steps).round() / steps;
}

fn round_hp(hp: &mut f32, max: f32) {
    if *hp < max && max > 0.0 {
        // Never let a scratch look like full health.
        *hp = (*hp / max * 32.0).floor();
    }
}

fn round_building(b: &mut BuildingView) {
    round_hp(&mut b.hp, b.max_hp);
    if let BuildingState::Constructing(p) = &mut b.state {
        round(p, 20.0);
    }
    if let Some(d) = &mut b.detail {
        round(&mut d.efficiency, 20.0);
        round(&mut d.progress, 4.0);
        round(&mut d.train_progress, 20.0);
        d.flows.iter_mut().for_each(|(_, f)| round(f, 5.0));
    }
}

fn round_unit(u: &mut UnitView) {
    round_hp(&mut u.hp, u.max_hp);
    for p in [Some(&mut u.pos), u.target.as_mut()].into_iter().flatten() {
        round(&mut p.x, 16.0);
        round(&mut p.y, 16.0);
    }
}

fn round_own(o: &mut OwnCiv) {
    o.stock.iter_mut().for_each(|v| *v = v.floor());
    o.rates.iter_mut().for_each(|v| round(v, 5.0));
    for v in [&mut o.happiness, &mut o.health, &mut o.culture, &mut o.research_points] {
        *v = v.floor();
    }
    for v in [&mut o.growth, &mut o.knowledge_rate, &mut o.culture_rate, &mut o.upkeep] {
        round(v, 10.0);
    }
    for g in o.life.governors.iter_mut().chain(&mut o.life.candidates) {
        round(&mut g.progress, 20.0);
        if let Some((_, t)) = &mut g.plea {
            *t = t.div_ceil(50);
        }
    }
    for t in &mut o.life.towns {
        round(&mut t.renown, 2.0);
        round(&mut t.share, 50.0);
        if let Some((_, done)) = &mut t.work {
            round(done, 20.0);
        }
    }
    for (_, v) in o.happiness_factors.iter_mut().chain(&mut o.health_factors) {
        round(v, 5.0);
    }
    o.routes.iter_mut().for_each(|r| round(&mut r.gold_per_minute, 5.0));
    let ticks = [
        &mut o.life.candidates_ticks,
        &mut o.festival_ticks,
        &mut o.festival_cooldown,
        &mut o.protected_ticks,
        &mut o.agents.peace,
        &mut o.faith.stance_wait,
    ];
    let ticks = ticks.into_iter().chain(o.modifiers.iter_mut().map(|m| &mut m.1));
    let ticks = ticks.chain(o.offers.iter_mut().map(|f| &mut f.ticks_left));
    let ticks = ticks.chain(o.agents.agents.iter_mut().map(|a| &mut a.ticks_left));
    let ticks = ticks.chain(o.agents.captives.iter_mut().map(|a| &mut a.ticks_left));
    let ticks = ticks.chain(o.agents.targets.iter_mut().map(|t| &mut t.wait));
    // The client counts down by itself; a correction every five seconds is plenty.
    for t in ticks.chain(o.dilemma.iter_mut().map(|d| &mut d.ticks_left)) {
        *t = t.div_ceil(50);
    }
    for t in &mut o.agents.targets {
        if let Some(CommandError::OnGuard(secs)) = &mut t.harm_refusal {
            *secs = secs.div_ceil(5);
        }
    }
}

/// The client counts down by itself here too.
fn round_nature(n: &mut NatureView) {
    for h in &mut n.hazards {
        h.ticks_left = h.ticks_left.div_ceil(50);
    }
}

/// Persistent part of a [`CivView`]. Tiles are run-length encoded.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct SavedMemory {
    tiles: Vec<(u32, Option<Tile>)>,
    buildings: Vec<BuildingView>,
}

/// Everything the rulers of one civ know.
pub struct CivView {
    civ: CivId,
    size: (u16, u16),
    /// Bumped by every refresh; stamps whatever changed in it.
    rev: u32,
    /// Last known state of each tile, and when that changed.
    tiles: Vec<Option<Tile>>,
    tile_revs: Vec<u32>,
    tiles_rev: u32,
    /// `Sim::tiles_revision` as of the last look.
    sim_tiles: Option<u64>,
    sight: Vec<Sight>,
    sight_rev: u32,
    /// Includes buildings remembered in the fog.
    buildings: Table<BuildingId, BuildingView>,
    units: Table<UnitId, UnitView>,
    pois: Table<PoiId, PoiView>,
    own: Table<(), OwnCiv>,
    nature: Table<(), NatureView>,
    folk: Table<(), FolkView>,
    heroes: Table<(), HeroesView>,
    parties: Table<(), Vec<PartyView>>,
    pub civs: Vec<CivPublic>,
    civs_rev: u32,
    chronicle: ChronicleView,
    chronicle_rev: u32,
    /// `Sim::chronicle_revision` as of the last look.
    sim_chronicle: Option<(u32, usize)>,
}

impl CivView {
    pub fn new(civ: CivId, size: (u16, u16), memory: Option<&SavedMemory>) -> Self {
        let n = size.0 as usize * size.1 as usize;
        let mut v = Self {
            civ,
            size,
            rev: 1,
            tiles: Vec::with_capacity(n),
            tile_revs: vec![0; n],
            tiles_rev: 0,
            sim_tiles: None,
            sight: Vec::new(),
            sight_rev: 0,
            buildings: Table::default(),
            units: Table::default(),
            pois: Table::default(),
            own: Table::default(),
            nature: Table::default(),
            folk: Table::default(),
            heroes: Table::default(),
            parties: Table::default(),
            civs: Vec::new(),
            civs_rev: 0,
            chronicle: ChronicleView::default(),
            chronicle_rev: 0,
            sim_chronicle: None,
        };
        for &(run, tile) in memory.iter().flat_map(|m| &m.tiles) {
            v.tiles
                .extend(std::iter::repeat_n(tile, (run as usize).min(n - v.tiles.len())));
        }
        v.tiles.resize(n, None);
        for (rev, t) in v.tile_revs.iter_mut().zip(&v.tiles) {
            *rev = t.is_some() as u32;
        }
        for b in memory.iter().flat_map(|m| &m.buildings) {
            v.buildings.put(b.id, b.clone(), round_building, 1);
        }
        v
    }

    pub fn save(&self) -> SavedMemory {
        let mut tiles: Vec<(u32, Option<Tile>)> = Vec::new();
        for &t in &self.tiles {
            match tiles.last_mut() {
                Some((run, last)) if *last == t => *run += 1,
                _ => tiles.push((1, t)),
            }
        }
        let buildings = self.buildings.0.values().map(|t| t.view.clone()).collect();
        SavedMemory { tiles, buildings }
    }

    pub fn refresh(&mut self, sim: &Sim) {
        self.rev += 1;
        let rev = self.rev;

        let sight = sim.sight(self.civ);
        let sight_changed = self.sight != sight;
        if sight_changed {
            self.sight.clear();
            self.sight.extend_from_slice(sight);
            self.sight_rev = rev;
        }
        if sight_changed || self.sim_tiles != Some(sim.tiles_revision()) {
            self.sim_tiles = Some(sim.tiles_revision());
            self.refresh_tiles(|p| sim.tile(p));
        }

        self.refresh_buildings(sim.buildings_for(self.civ));
        let units = sim.units_for(self.civ);
        retain_listed(&mut self.units, units.iter().map(|u| u.id));
        for u in units {
            self.units.put(u.id, u, round_unit, rev);
        }
        let pois = sim.pois_for(self.civ);
        retain_listed(&mut self.pois, pois.iter().map(|p| p.id));
        for p in pois {
            self.pois.put(p.id, p, |_| {}, rev);
        }
        self.own.put((), sim.own(self.civ), round_own, rev);
        self.heroes.put((), sim.heroes_for(self.civ), |_| {}, rev);
        self.parties.put((), sim.parties_for(self.civ), |_| {}, rev);
        self.nature.put((), sim.nature_for(self.civ), round_nature, rev);
        // People take their time, and so may word of them.
        if rev.is_multiple_of(5) || self.folk.0.is_empty() {
            self.folk.put((), sim.folk_view(self.civ), |_| {}, rev);
        }
        let written = Some(sim.chronicle_revision(self.civ));
        if self.sim_chronicle != written {
            self.sim_chronicle = written;
            self.chronicle = sim.chronicle_for(self.civ);
            self.chronicle_rev = rev;
        }
    }

    fn refresh_tiles(&mut self, tile: impl Fn(TilePos) -> Tile) {
        let w = self.size.0 as usize;
        for (i, (known, sight)) in self.tiles.iter_mut().zip(&self.sight).enumerate() {
            // Explored but not remembered: seen while nobody was here to be told.
            let look = *sight == Sight::Visible || *sight == Sight::Explored && known.is_none();
            if !look {
                continue;
            }
            let now = Some(tile(TilePos::new((i % w) as u16, (i / w) as u16)));
            if *known != now {
                *known = now;
                self.tile_revs[i] = self.rev;
                self.tiles_rev = self.rev;
            }
        }
    }

    fn refresh_buildings(&mut self, visible: Vec<BuildingView>) {
        let listed: std::collections::HashSet<_> = visible.iter().map(|b| b.id).collect();
        let (sight, (w, h), civ) = (&self.sight, self.size, self.civ);
        self.buildings.0.retain(|id, t| {
            // Unlisted means out of sight, or gone. Its rulers know at once; others when they look again.
            // The simulation lists a building as soon as any of its tiles is visible.
            listed.contains(id)
                || t.view.owner != civ && {
                    let (at, side) = (t.view.at, t.view.kind.def().size as u16);
                    let mut footprint = (at.y..at.y.saturating_add(side).min(h))
                        .flat_map(|y| (at.x..at.x.saturating_add(side).min(w)).map(move |x| (x, y)));
                    !footprint.any(|(x, y)| sight[y as usize * w as usize + x as usize] == Sight::Visible)
                }
        });
        for b in visible {
            self.buildings.put(b.id, b, round_building, self.rev);
        }
    }

    /// `rulers` must be filled in already.
    pub fn set_civs(&mut self, civs: Vec<CivPublic>) {
        if self.civs != civs {
            self.civs = civs;
            self.civs_rev = self.rev;
        }
    }

    pub fn is_allied(&self, civ: CivId) -> bool {
        civ == self.civ || self.civs.iter().any(|c| c.id == civ && c.relation == Relation::Allied)
    }
}

fn retain_listed<K: Copy + Eq + Hash, T>(table: &mut Table<K, T>, ids: impl Iterator<Item = K>) {
    let listed: std::collections::HashSet<K> = ids.collect();
    table.0.retain(|id, _| listed.contains(id));
}

/// What one player has been sent so far.
#[derive(Default)]
pub struct PlayerSync {
    start: TilePos,
    tiles_rev: u32,
    /// Tiles still to send, next one last.
    backlog: Vec<u32>,
    sight_rev: u32,
    buildings: HashMap<BuildingId, u32>,
    units: HashMap<UnitId, u32>,
    pois: HashMap<PoiId, u32>,
    own_rev: u32,
    nature_rev: u32,
    folk_rev: u32,
    heroes_rev: u32,
    parties_rev: u32,
    civs_rev: u32,
    chronicle_rev: u32,
}

impl PlayerSync {
    pub fn new(start: TilePos) -> Self {
        Self {
            start,
            ..Self::default()
        }
    }

    /// Sends everything that changed since this player's last update.
    pub fn send(&mut self, view: &CivView, tick: u64, out: &Outbox) {
        let tiles = (out.room() / BYTES_PER_TILE).clamp(TILES_AT_LEAST, TILES_PER_UPDATE);
        self.diff(view, tick, tiles, |m| out.send(&m));
    }

    fn diff(&mut self, view: &CivView, tick: u64, most_tiles: usize, mut out: impl FnMut(ServerMsg)) {
        if self.civs_rev != view.civs_rev {
            self.civs_rev = view.civs_rev;
            out(ServerMsg::Civs(view.civs.clone()));
        }
        if let Some(own) = view.own.0.get(&()).filter(|o| o.rev != self.own_rev) {
            self.own_rev = own.rev;
            out(ServerMsg::Own(Box::new(own.view.clone())));
        }
        if let Some(n) = view.nature.0.get(&()).filter(|n| n.rev != self.nature_rev) {
            self.nature_rev = n.rev;
            out(ServerMsg::Nature(Box::new(n.view.clone())));
        }
        if let Some(h) = view.heroes.0.get(&()).filter(|h| h.rev != self.heroes_rev) {
            self.heroes_rev = h.rev;
            out(ServerMsg::Heroes(Box::new(h.view.clone())));
        }
        if let Some(p) = view.parties.0.get(&()).filter(|p| p.rev != self.parties_rev) {
            self.parties_rev = p.rev;
            out(ServerMsg::Parties(p.view.clone()));
        }
        if let Some(f) = view.folk.0.get(&()).filter(|f| f.rev != self.folk_rev) {
            self.folk_rev = f.rev;
            out(ServerMsg::Folk(Box::new(f.view.clone())));
        }
        if self.chronicle_rev != view.chronicle_rev {
            self.chronicle_rev = view.chronicle_rev;
            out(ServerMsg::Chronicle(Box::new(view.chronicle.clone())));
        }
        if self.sight_rev != view.sight_rev {
            self.sight_rev = view.sight_rev;
            out(ServerMsg::Sight(pack_sight(&view.sight)));
        }

        if self.backlog.is_empty() && self.tiles_rev < view.tiles_rev.max(1) {
            let newer = view.tile_revs.iter().enumerate().filter(|(_, r)| **r > self.tiles_rev);
            self.backlog = newer.map(|(i, _)| i as u32).collect();
            self.tiles_rev = view.tiles_rev.max(1);
            if self.backlog.len() > TILES_PER_FRAME {
                let (w, s) = (view.size.0 as u32, self.start);
                self.backlog.sort_by_cached_key(|i| {
                    let (dx, dy) = ((i % w).abs_diff(s.x as u32), (i / w).abs_diff(s.y as u32));
                    std::cmp::Reverse(dx * dx + dy * dy)
                });
            }
        }
        let now = self.backlog.split_off(self.backlog.len().saturating_sub(most_tiles));
        for chunk in now.rchunks(TILES_PER_FRAME) {
            let tiles = chunk
                .iter()
                .rev()
                .filter_map(|&i| Some((i, view.tiles[i as usize]?)))
                .collect();
            out(ServerMsg::Tiles(tiles));
        }

        let (mut buildings, mut buildings_gone) = view.buildings.diff(&mut self.buildings);
        let (mut units, mut units_gone) = view.units.diff(&mut self.units);
        let (mut pois, mut pois_gone) = view.pois.diff(&mut self.pois);
        loop {
            let msg = ServerMsg::Entities {
                tick,
                buildings: take_tail(&mut buildings),
                buildings_gone: std::mem::take(&mut buildings_gone),
                units: take_tail(&mut units),
                units_gone: std::mem::take(&mut units_gone),
                pois: take_tail(&mut pois),
                pois_gone: std::mem::take(&mut pois_gone),
            };
            if let ServerMsg::Entities {
                buildings: b,
                buildings_gone: bg,
                units: u,
                units_gone: ug,
                pois: p,
                pois_gone: pg,
                ..
            } = &msg
                && b.is_empty()
                && bg.is_empty()
                && u.is_empty()
                && ug.is_empty()
                && p.is_empty()
                && pg.is_empty()
            {
                break;
            }
            out(msg);
        }
    }
}

fn take_tail<T>(v: &mut Vec<T>) -> Vec<T> {
    v.split_off(v.len().saturating_sub(ENTITIES_PER_FRAME))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hm_content::{BuildingKind, Cover, Feature, Hazard, TICKS_PER_SECOND, Terrain, UnitKind};
    use hm_sim::SimConfig;

    const ME: CivId = CivId(1);
    const THEM: CivId = CivId(2);
    const W: usize = 100;

    /// A clock that runs is no reason to send everything a realm knows with every update.
    #[test]
    fn running_clocks_are_not_news() {
        let own = |tick: u32| {
            let mut o = OwnCiv::default();
            o.agents.peace = 4800 - tick;
            o.faith.stance_wait = 3000 - tick;
            o.agents.agents.push(AgentView {
                id: 1,
                name: String::new(),
                face: 0,
                quirk: String::new(),
                level: 1,
                done: 0,
                lessons: 2,
                state: AgentState::Working,
                ticks_left: 600 - tick,
                mission: None,
                town: None,
                place: String::new(),
            });
            o.agents.captives.push(CaptiveView {
                agent: 2,
                name: String::new(),
                face: 0,
                from: THEM,
                ransom: 60,
                ticks_left: 4800 - tick,
            });
            o.agents.targets.push(TargetView {
                town: BuildingId(1),
                name: String::new(),
                owner: THEM,
                odds: Vec::new(),
                risk: Vec::new(),
                factors: Vec::new(),
                refusal: None,
                harm_refusal: Some(CommandError::OnGuard((6000 - tick).div_ceil(10))),
                fresh: true,
                wait: 4800 - tick,
            });
            round_own(&mut o);
            o
        };
        assert!((0..50).all(|t| own(t) == own(0)));
        assert_ne!(own(50), own(0));
    }

    fn land(owner: Option<CivId>) -> Tile {
        Tile {
            terrain: Terrain::Grass,
            feature: Feature::None,
            road: false,
            owner,
            cover: Cover::None,
        }
    }

    fn building(id: u32, owner: CivId, x: u16) -> BuildingView {
        BuildingView {
            id: BuildingId(id),
            kind: BuildingKind::House,
            owner,
            at: TilePos::new(x, 50),
            tier: 1,
            hp: 100.0,
            max_hp: 100.0,
            state: BuildingState::Passive,
            name: None,
            focus: None,
            faith: None,
            detail: None,
        }
    }

    /// Looks at the columns in `seen`; everything already explored stays so.
    fn look(v: &mut CivView, seen: std::ops::Range<usize>, tile: Tile, buildings: Vec<BuildingView>) {
        v.rev += 1;
        v.sight.resize(W * W, Sight::Unknown);
        for (i, s) in v.sight.iter_mut().enumerate() {
            *s = match *s {
                _ if seen.contains(&(i % W)) => Sight::Visible,
                Sight::Unknown => Sight::Unknown,
                _ => Sight::Explored,
            };
        }
        v.sight_rev = v.rev;
        v.refresh_tiles(|_| tile);
        v.refresh_buildings(buildings);
    }

    /// What a client would end up with.
    #[derive(Default)]
    struct Mirror {
        tiles: HashMap<u32, Tile>,
        buildings: HashMap<BuildingId, BuildingView>,
        frames: usize,
    }

    impl Mirror {
        fn update(&mut self, sync: &mut PlayerSync, v: &CivView) {
            self.frames = 0;
            sync.diff(v, 0, TILES_PER_UPDATE, |m| {
                self.frames += 1;
                match m {
                    ServerMsg::Tiles(t) => {
                        assert!(t.len() <= TILES_PER_FRAME);
                        self.tiles.extend(t);
                    }
                    ServerMsg::Entities {
                        buildings,
                        buildings_gone,
                        ..
                    } => {
                        buildings_gone.iter().for_each(|id| drop(self.buildings.remove(id)));
                        self.buildings.extend(buildings.into_iter().map(|b| (b.id, b)));
                    }
                    _ => {}
                }
            });
        }
    }

    #[test]
    fn fog_keeps_the_last_known_state() {
        let mut v = CivView::new(ME, (W as u16, W as u16), None);
        let (mut sync, mut m) = (PlayerSync::new(TilePos::new(0, 0)), Mirror::default());
        look(
            &mut v,
            0..20,
            land(None),
            vec![building(1, THEM, 10), building(2, ME, 5)],
        );
        m.update(&mut sync, &v);
        assert_eq!((m.tiles.len(), m.buildings.len()), (20 * W, 2));
        m.update(&mut sync, &v);
        assert_eq!(m.frames, 0, "nothing new, nothing sent");

        // Out of sight, their house burns down and the land changes hands. Mine is lost for good.
        look(&mut v, 40..60, land(Some(THEM)), vec![]);
        m.update(&mut sync, &v);
        assert_eq!(m.tiles[&3], land(None));
        assert_eq!(m.tiles[&45], land(Some(THEM)));
        assert_eq!(m.buildings.keys().collect::<Vec<_>>(), [&BuildingId(1)]);

        // Someone else joining the same realm, even after a restart, knows exactly as much.
        let saved = postcard::from_bytes(&postcard::to_stdvec(&v.save()).unwrap()).unwrap();
        let mut restored = CivView::new(ME, (W as u16, W as u16), Some(&saved));
        look(&mut restored, 40..60, land(Some(THEM)), vec![]);
        let mut other = Mirror::default();
        other.update(&mut PlayerSync::default(), &restored);
        assert_eq!((&other.tiles, &other.buildings), (&m.tiles, &m.buildings));

        look(&mut v, 0..20, land(Some(THEM)), vec![]);
        m.update(&mut sync, &v);
        assert_eq!(m.tiles[&3], land(Some(THEM)));
        assert!(m.buildings.is_empty());
    }

    #[test]
    fn skipped_updates_are_caught_up() {
        let mut v = CivView::new(ME, (W as u16, W as u16), None);
        let mut always = (PlayerSync::default(), Mirror::default());
        let mut rarely = (PlayerSync::default(), Mirror::default());
        for i in 0..40u32 {
            let owner = [None, Some(ME), Some(THEM)][i as usize % 3];
            let from = i as usize * 2;
            let houses = (i..i + 5).map(|n| building(n % 11, THEM, from as u16 + 3)).collect();
            look(&mut v, from..from + 15, land(owner), houses);
            always.1.update(&mut always.0, &v);
            if i % 7 == 0 {
                rarely.1.update(&mut rarely.0, &v);
            }
        }
        rarely.1.update(&mut rarely.0, &v);
        assert_eq!(always.1.tiles, rarely.1.tiles);
        assert_eq!(always.1.buildings, rarely.1.buildings);
    }

    /// Bytes of tiles, the most of them at once, and bytes of news about nature that a player is sent in some seconds.
    fn sent(mut sim: Sim, civ: CivId, secs: u32) -> [usize; 3] {
        let mut v = CivView::new(civ, sim.size(), None);
        let mut sync = PlayerSync::default();
        v.refresh(&sim);
        while !sync.backlog.is_empty() || sync.tiles_rev < v.tiles_rev {
            sync.diff(&v, 0, TILES_PER_UPDATE, |_| {});
        }
        let [mut tiles, mut worst, mut news] = [0; 3];
        for t in 0..secs * TICKS_PER_SECOND {
            sim.step();
            if t % 2 > 0 {
                continue;
            }
            v.refresh(&sim);
            let mut now = 0;
            sync.diff(&v, sim.tick(), TILES_PER_UPDATE, |m| match &m {
                ServerMsg::Tiles(_) => now += encode(&m).len(),
                ServerMsg::Nature(_) => news += encode(&m).len(),
                _ => {}
            });
            tiles += now;
            worst = worst.max(now);
        }
        [tiles, worst, news]
    }

    /// What a flood and a wildfire in the middle of a grown realm cost to send, beside the same minutes without one.
    #[test]
    fn floods_and_fires_are_cheap_to_send() {
        let mut struck = Vec::new();
        for seed in 3..7 {
            let mut sim = Sim::new(SimConfig {
                seed,
                ai_civs: 3,
                ..Default::default()
            });
            for _ in 0..25 * 60 * TICKS_PER_SECOND {
                sim.step();
            }
            let (civ, saved) = (CivId(0), sim.save());
            for kind in [Hazard::Flood, Hazard::Wildfire] {
                let mut sim = Sim::load(&saved).unwrap();
                if !sim.provoke(civ, kind, 1.2) {
                    continue;
                }
                let secs = kind.def().warning + kind.def().lasts + 60;
                let [tiles, worst, news] = sent(sim, civ, secs);
                let quiet = sent(Sim::load(&saved).unwrap(), civ, secs);
                println!(
                    "{kind:?}, seed {seed}, {secs} s: {tiles} bytes of tiles, at most {worst} at once, {news} of news; otherwise {quiet:?}"
                );
                // Towns that grow can send more at once than any flood, and a little more or less if a fire is on when they do.
                let most = (quiet[1] + quiet[1] / 20).max(8_000);
                assert!(tiles < quiet[0] + 30_000 && worst <= most, "{kind:?}: {tiles}, {worst}");
                assert!(
                    news / (secs as usize) < 400,
                    "{kind:?}: {news} bytes of news in {secs} s"
                );
                struck.push(kind);
            }
        }
        assert!(struck.contains(&Hazard::Flood) && struck.contains(&Hazard::Wildfire));
    }

    /// Three quarters of an hour of realms with heroes: nobody is told about the band, the relics or the roads of others, and
    /// clocks that run are not news. Messages with their parts take a third more than finished sentences did.
    #[test]
    fn heroes_are_private_and_cheap_to_send() {
        let mut sim = Sim::new(SimConfig {
            seed: 4,
            ai_civs: 3,
            ..Default::default()
        });
        let realms: Vec<CivId> = sim.lobby().iter().map(|c| c.id).collect();
        let mut views: Vec<(CivView, PlayerSync)> = (realms.iter())
            .map(|c| (CivView::new(*c, sim.size(), None), PlayerSync::default()))
            .collect();
        let minutes = 45;
        let (mut bytes, mut met) = (vec![0; realms.len()], 0);
        for t in 0..minutes * 60 * TICKS_PER_SECOND {
            sim.step();
            if t % 5 > 0 {
                continue;
            }
            let all: Vec<HeroesView> = realms.iter().map(|c| sim.heroes_for(*c)).collect();
            for (i, me) in realms.iter().enumerate() {
                for trip in &all[i].trips {
                    assert!(
                        trip.party.iter().any(|m| m.civ == *me),
                        "a stranger's expedition is told"
                    );
                }
                for r in &all[i].relics {
                    let others = all.iter().enumerate().filter(|(j, _)| *j != i);
                    assert!(
                        others.flat_map(|(_, v)| &v.relics).all(|o| o.relic != r.relic),
                        "one relic in two places"
                    );
                }
                let mine: Vec<u32> = all[i].trips.iter().map(|t| t.id).collect();
                for p in sim.parties_for(*me).iter().filter(|p| !mine.contains(&p.id)) {
                    let at = p.walk.pos(sim.tick() as f64).tile();
                    assert!(sim.can_see(*me, at), "a party out of sight is shown");
                    met += 1;
                }
                let (view, sync) = &mut views[i];
                view.refresh(&sim);
                sync.diff(view, sim.tick(), TILES_PER_UPDATE, |m| {
                    if matches!(m, ServerMsg::Heroes(_) | ServerMsg::Parties(_)) {
                        bytes[i] += encode(&m).len();
                    }
                });
            }
        }
        println!("{bytes:?} bytes in {minutes} minutes, strangers seen on {met} occasions");
        assert!(
            bytes.iter().all(|b| *b > 0 && b / (minutes as usize * 60) < 350),
            "{bytes:?}"
        );
        // Whoever comes back after the world was saved finds everything as it was.
        let again = Sim::load(&sim.save()).unwrap();
        for c in &realms {
            assert_eq!(again.heroes_for(*c), sim.heroes_for(*c));
            assert_eq!(again.parties_for(*c), sim.parties_for(*c));
        }
    }

    #[test]
    fn only_meaningful_changes_count() {
        let mut table = Table::default();
        let mut unit = UnitView {
            id: UnitId(1),
            kind: UnitKind::Scout,
            owner: None,
            pos: Pos::new(1.0, 1.0),
            hp: 50.0,
            max_hp: 50.0,
            activity: UnitActivity::Idle,
            target: None,
            stance: Stance::Defensive,
            rank: 0,
            cargo: vec![],
        };
        let mut rev_after = |u: &UnitView, rev| {
            table.put(u.id, u.clone(), round_unit, rev);
            table.0[&u.id].rev
        };
        assert_eq!(rev_after(&unit, 1), 1);
        unit.pos.x += 0.001;
        assert_eq!(rev_after(&unit, 2), 1);
        unit.pos.x += 0.2;
        assert_eq!(rev_after(&unit, 3), 3);
        unit.hp -= 0.01;
        assert_eq!(rev_after(&unit, 4), 4, "even a scratch ends full health");
        unit.hp -= 0.01;
        assert_eq!(rev_after(&unit, 5), 4);
    }
}
