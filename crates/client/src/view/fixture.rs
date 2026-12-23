//! A made-up world for working on the renderer without a server. Built only with `--features fixture`.

use super::{WorldView, perf, util::hashf};
use crate::{
    game_client::GameClient,
    mirror::{Mirror, UnitTrack, mirror},
};
use godot::prelude::*;
use hm_content::{Resource, *};
use hm_protocol::*;
use std::time::Instant;

struct Builder<'a> {
    m: &'a mut Mirror,
    taken: Vec<bool>,
    next: u32,
    civ: CivId,
}

impl Builder<'_> {
    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        let (w, h) = (self.m.map_w as i32, self.m.map_h as i32);
        (x >= 0 && y >= 0 && x < w && y < h).then(|| (y * w + x) as usize)
    }

    fn free(&self, x: i32, y: i32, anywhere: bool) -> bool {
        let Some(i) = self.idx(x, y) else { return false };
        let t = self.m.tiles[i].unwrap();
        !self.taken[i]
            && !t.road
            && (anywhere || t.terrain.buildable())
            && !t.terrain.is_water()
            && t.feature.clearable()
    }

    fn put(&mut self, kind: BuildingKind, x: i32, y: i32, tier: u8, state: BuildingState) -> bool {
        let s = kind.def().size as i32;
        if (0..s * s).any(|i| !self.free(x + i % s, y + i / s, kind == BuildingKind::Wall)) {
            return false;
        }
        for i in 0..s * s {
            let k = self.idx(x + i % s, y + i / s).unwrap();
            self.taken[k] = true;
            self.m.tiles[k].as_mut().unwrap().feature = Feature::None;
        }
        self.next += 1;
        let def = kind.def();
        let id = BuildingId(self.next);
        let hurt = if self.next.is_multiple_of(17) { 0.55 } else { 1.0 };
        let detail = BuildingDetail {
            workers: def.workers as u8,
            workers_wanted: None,
            priority: 1,
            efficiency: 0.9,
            progress: 0.4,
            flows: vec![],
            residents: HOUSE_TIERS[tier as usize - 1].capacity as u8,
            capacity: 20,
            services: vec![],
            trouble: None,
            missing: vec![],
            queue: vec![],
            train_progress: 0.0,
            rally: None,
        };
        let home = matches!(kind, BuildingKind::House | BuildingKind::TownCenter);
        let people = if home { detail.residents.into() } else { def.workers };
        let somebody = |n| PasserBy {
            id: PersonId(id.0 * 32 + n),
            name: "Somebody".into(),
            look: (id.0 * 7 + n) as u8 % LOOKS.len() as u8,
            age: ((id.0 * 13 + n * 17) % 70) as u8,
            work: None,
            home: home.then_some(id),
        };
        self.m.casts.insert(id, (0..people).map(somebody).collect());
        self.m.buildings.insert(
            id,
            BuildingView {
                id,
                kind,
                owner: self.civ,
                at: TilePos::new(x as u16, y as u16),
                tier,
                hp: def.hp * hurt,
                max_hp: def.hp,
                state,
                name: (kind == BuildingKind::TownCenter)
                    .then(|| ["Oakhearth", "Isgard", "Velmora", "Stonewick"][self.civ.0 as usize % 4].into()),
                focus: (kind == BuildingKind::TownCenter).then_some((Focus::Trade, 3)),
                faith: (kind == BuildingKind::TownCenter).then(|| Faith::ALL[self.civ.0 as usize % Faith::COUNT]),
                detail: (Some(self.civ) == self.m.my_civ).then_some(detail),
            },
        );
        true
    }

    /// Tries spots spiralling out from `(cx, cy)`.
    fn near(&mut self, kind: BuildingKind, cx: i32, cy: i32, from: i32, tier: u8, state: BuildingState) -> bool {
        let s = kind.def().size as i32;
        for r in from..from + 14 {
            for k in 0..r * 8 {
                let side = k / (r * 2);
                let o = k % (r * 2) - r;
                let (dx, dy) = [(o, -r), (r, o), (-o, r), (-r, -o)][side as usize];
                let (x, y) = (cx + dx, cy + dy);
                // Keep to the streets, and leave a gap for walking.
                let by_road = (0..s).any(|i| {
                    [(x + i, y + s), (x + i, y - 1), (x - 1, y + i), (x + s, y + i)]
                        .iter()
                        .any(|&(a, b)| self.idx(a, b).is_some_and(|k| self.m.tiles[k].unwrap().road))
                });
                if by_road && self.put(kind, x, y, tier, state) {
                    return true;
                }
            }
        }
        false
    }

    fn road(&mut self, x: i32, y: i32) {
        if let Some(i) = self.idx(x, y) {
            let t = self.m.tiles[i].as_mut().unwrap();
            if !self.taken[i]
                && t.feature.clearable()
                && t.terrain != Terrain::DeepWater
                && t.terrain != Terrain::Mountain
            {
                t.road = true;
                t.feature = Feature::None;
            }
        }
    }

    fn town(&mut self, civ: CivId, cx: i32, cy: i32, r: i32, houses: usize) {
        self.civ = civ;
        for y in cy - r - 3..=cy + r + 3 {
            for x in cx - r - 3..=cx + r + 3 {
                let d = (((x - cx).pow(2) + (y - cy).pow(2)) as f32).sqrt();
                if d < r as f32 + 1.5
                    && let Some(i) = self.idx(x, y)
                {
                    self.m.tiles[i].as_mut().unwrap().owner = Some(civ);
                }
            }
        }
        self.put(BuildingKind::TownCenter, cx - 1, cy - 1, 1, BuildingState::Passive);
        // Streets a few tiles apart, with a square around the hall.
        for d in -r + 1..r {
            for lane in [-9, 3, 12] {
                if lane > -r && lane < r && d * d + lane * lane < r * r {
                    self.road(cx + d, cy + lane);
                    if lane != 12 {
                        self.road(cx + lane, cy + d);
                    }
                }
            }
        }
        use BuildingKind::*;
        let work = BuildingState::Working;
        let civic = [
            (Market, work),
            (Temple, work),
            (Tavern, work),
            (Well, BuildingState::Passive),
            (Library, work),
            (Garden, BuildingState::Passive),
            (Shrine, BuildingState::Passive),
            (Storehouse, BuildingState::Passive),
            (Bathhouse, work),
            (Monument, BuildingState::Passive),
            (Healer, work),
            (Garden, BuildingState::Passive),
            (Well, BuildingState::Passive),
            (Theatre, BuildingState::Constructing(0.55)),
            (Smelter, work),
            (Toolsmith, BuildingState::MissingInput(Resource::Metal)),
            (Brickworks, work),
            (Sawmill, work),
            (Weaver, BuildingState::NoWorkers),
            (Brewery, BuildingState::StorageFull(Resource::Ale)),
            (Barracks, work),
            (ArcheryRange, work),
            (Stable, BuildingState::Paused),
            (House, BuildingState::Constructing(0.3)),
            (House, BuildingState::Burning),
            (GrandCathedral, work),
            (HangingGardens, BuildingState::Constructing(0.6)),
            (Dock, work),
            (TradingPost, work),
            (Armory, work),
        ];
        for (k, s) in civic {
            self.near(k, cx, cy, 3, 1, s);
        }
        for i in 0..houses {
            let tier = 1 + ((hashf(i as i32, civ.0 as i32, 201) * 5.0) as u8).min(3);
            self.near(House, cx, cy, 3, tier, BuildingState::Passive);
        }
        for (i, k) in [Farm, Farm, Pasture, Farm, Windmill, Farm, Pasture, Farm]
            .into_iter()
            .enumerate()
        {
            self.near(k, cx + if i % 2 == 0 { 9 } else { -9 }, cy + 7, 2, 1, work);
        }
        for k in [LumberCamp, Quarry, Mine, LumberCamp, Forager, ClayPit] {
            self.near(k, cx, cy, r - 5, 1, work);
        }
    }

    fn wall_ring(&mut self, cx: i32, cy: i32, r: i32) {
        for d in -r..=r {
            for (x, y) in [(cx + d, cy - r), (cx + d, cy + r), (cx - r, cy + d), (cx + r, cy + d)] {
                let Some(i) = self.idx(x, y) else { continue };
                let t = self.m.tiles[i].as_mut().unwrap();
                let was_road = std::mem::take(&mut t.road);
                let kind = if was_road {
                    BuildingKind::Gate
                } else {
                    BuildingKind::Wall
                };
                self.put(kind, x, y, 1, BuildingState::Passive);
                if was_road {
                    self.m.tiles[i].as_mut().unwrap().road = true;
                }
            }
        }
    }

    fn unit(
        &mut self,
        kind: UnitKind,
        owner: Option<CivId>,
        x: f32,
        y: f32,
        hp: f32,
        activity: UnitActivity,
    ) -> UnitId {
        self.next += 1;
        let id = UnitId(self.next);
        let view = UnitView {
            id,
            kind,
            owner,
            pos: Pos::new(x, y),
            hp: kind.def().hp * hp,
            max_hp: kind.def().hp,
            activity,
            target: None,
            stance: Stance::Defensive,
            rank: if self.next.is_multiple_of(5) { 2 } else { 0 },
            cargo: Vec::new(),
        };
        self.m.units.insert(
            id,
            UnitTrack {
                prev: view.pos,
                view,
                updated: Instant::now(),
                glide: crate::mirror::UPDATE_SECS,
            },
        );
        id
    }
}

fn opt<T: FromGodot>(d: &VarDictionary, key: &str, or: T) -> T {
    d.get(key).and_then(|v| v.try_to::<T>().ok()).unwrap_or(or)
}

impl WorldView {
    fn fill(opts: &VarDictionary) {
        let shared = mirror();
        let mut m = shared.borrow_mut();
        let size = opt(opts, "size", 128i64) as u16;
        let map = hm_sim::worldgen::generate(opt(opts, "seed", 7i64) as u64, size, size);
        let session = m.session + 1;
        *m = Mirror {
            session,
            map_w: map.w,
            map_h: map.h,
            my_civ: Some(CivId(0)),
            ..Default::default()
        };
        m.tiles = map
            .terrain
            .iter()
            .zip(&map.feature)
            .map(|(t, f)| {
                Some(Tile {
                    terrain: *t,
                    feature: *f,
                    road: false,
                    owner: None,
                    cover: Cover::None,
                })
            })
            .collect();
        m.own.stock = vec![500.0; Resource::COUNT];
        m.own.known = Tech::ALL.to_vec();
        let names = [
            ("Oakhearth Realm", 0u8),
            ("Isgard", 1),
            ("Velmora", 4),
            ("Stonewick", 6),
        ];
        m.civs = names
            .iter()
            .enumerate()
            .map(|(i, (n, color))| CivPublic {
                id: CivId(i as u16),
                name: n.to_string(),
                culture: Culture::ALL[i % Culture::COUNT],
                color: *color,
                ruler: Ruler::Ai,
                rulers: vec![],
                age: Age::ALL[0],
                score: 0,
                population: 100,
                capital: None,
                relation: if i == 1 { Relation::War } else { Relation::Neutral },
                trade_pact: false,
                opinion: 0,
                met: true,
                wonders: vec![],
                laurels: 0,
                feast: None,
                faith: Some(Faith::ALL[i % Faith::COUNT]),
                stance: FaithStance::Tolerance,
            })
            .collect();
        for (i, (kind, at)) in map.pois.iter().enumerate() {
            let id = PoiId(i as u32);
            m.pois.insert(
                id,
                PoiView {
                    id,
                    kind: *kind,
                    at: *at,
                    spent: i % 5 == 4,
                },
            );
        }
        let start = map.starts[0];
        m.start = start;
        let stress = opt(opts, "stress", false);
        let taken = vec![false; m.tiles.len()];
        let mut b = Builder {
            m: &mut m,
            taken,
            next: 0,
            civ: CivId(0),
        };
        let want = opt(opts, "buildings", 0i64) as usize;
        for (i, s) in map
            .starts
            .iter()
            .take(if stress || want > 0 { 12 } else { 4 })
            .enumerate()
        {
            let (x, y) = (s.x as i32, s.y as i32);
            if i == 0 {
                b.wall_ring_after_streets(x, y);
            }
            b.town(
                CivId((i % 4) as u16),
                x,
                y,
                17,
                if stress || want > 0 { 70 } else { 34 },
            );
        }
        // Suburbs, until there are enough.
        for k in 0..64 {
            let ring = 1 + k / 8;
            let (dx, dy) = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)][k % 8];
            for (i, s) in map.starts.iter().enumerate() {
                if b.m.buildings.len() < want {
                    let (x, y) = (s.x as i32 + dx * 34 * ring as i32, s.y as i32 + dy * 34 * ring as i32);
                    b.town(CivId((i % 4) as u16), x, y, 17, 70);
                }
            }
        }
        let (sx, sy) = (start.x as f32 + 0.5, start.y as f32 + 0.5);
        use UnitKind::*;
        let kinds = [
            Swordsman,
            Archer,
            Spearman,
            Knight,
            Militia,
            Crossbowman,
            Horseman,
            Catapult,
            Settler,
            Scout,
            Caravan,
            Cannon,
        ];
        for (i, k) in kinds.into_iter().enumerate() {
            let (x, y) = (sx - 7.0 + (i % 6) as f32 * 2.6, sy + 5.0 + (i / 6) as f32 * 2.0);
            b.unit(k, Some(CivId(0)), x, y, 1.0 - 0.06 * i as f32, UnitActivity::Idle);
        }
        for (i, k) in [Raider, RaiderArcher, Warlord].into_iter().enumerate() {
            b.unit(
                k,
                None,
                sx + 1.0 + i as f32 * 2.2,
                sy + 11.5,
                0.8,
                UnitActivity::Fighting,
            );
        }
        if stress {
            for i in 0..285 {
                let s = map.starts[i % map.starts.len().min(12)];
                let (dx, dy) = (
                    hashf(i as i32, 1, 210) * 24.0 - 12.0,
                    hashf(i as i32, 2, 210) * 24.0 - 12.0,
                );
                let k = UnitKind::ALL[i % UnitKind::ALL.len()];
                b.unit(
                    k,
                    Some(CivId((i % 4) as u16)),
                    s.x as f32 + dx,
                    s.y as f32 + dy,
                    1.0,
                    UnitActivity::Moving,
                );
            }
        }
        let squads = opt(opts, "squads", 0i64) as usize;
        for i in 0..squads.saturating_sub(b.m.units.len()) {
            let s = map.starts[i % map.starts.len().min(4)];
            let at = |salt| hashf(i as i32, salt, 210) * 30.0 - 15.0;
            let kinds: Vec<UnitKind> = UnitKind::ALL.iter().copied().filter(|k| !k.is_ship()).collect();
            let owner = Some(CivId((i % 4) as u16));
            let (x, y) = (s.x as f32 + at(1), s.y as f32 + at(2));
            b.unit(kinds[i % kinds.len()], owner, x, y, 1.0, UnitActivity::Moving);
        }
        let water: Vec<usize> = (0..map.terrain.len())
            .filter(|i| map.terrain[*i] == Terrain::Water)
            .collect();
        let ships: Vec<UnitKind> = UnitKind::ALL.iter().copied().filter(|k| k.is_ship()).collect();
        for i in 0..(opt(opts, "ships", 0i64) as usize).min(water.len()) {
            let at = water[(hashf(i as i32, 3, 210) * water.len() as f32) as usize];
            let (x, y) = ((at % map.w as usize) as f32, (at / map.w as usize) as f32);
            let owner = Some(CivId((i % 4) as u16));
            b.unit(ships[i % ships.len()], owner, x, y, 1.0, UnitActivity::Moving);
        }
        let reveal = opt(opts, "reveal", false);
        let mut owned: Vec<TilePos> = (m.buildings.values())
            .filter(|b| b.owner == CivId(0))
            .map(|b| b.at)
            .collect();
        // The map has no order of its own, and every run should see the same.
        owned.sort_by_key(|p| (p.y, p.x));
        let owned: Vec<TilePos> = owned.into_iter().step_by(4).collect();
        let w = m.map_w as usize;
        m.sight = (0..m.tiles.len())
            .map(|i| {
                let p = TilePos::new((i % w) as u16, (i / w) as u16).center();
                let d = owned.iter().map(|o| o.center().dist(p)).fold(f32::MAX, f32::min);
                match d {
                    _ if reveal => Sight::Visible,
                    d if d < 8.0 => Sight::Visible,
                    d if d < 14.0 => Sight::Explored,
                    _ => Sight::Unknown,
                }
            })
            .collect();
        for i in 0..m.tiles.len() {
            if m.sight[i] == Sight::Unknown {
                m.tiles[i] = None;
            }
        }
        m.sight_revision += 1;
        m.buildings_revision += 1;
        let season =
            Season::from_id(&opt(opts, "season", GString::from("summer")).to_string()).unwrap_or(Season::Summer);
        let part = opt(opts, "year_part", 0.5f64);
        m.world = WorldInfo {
            tick: TICKS_PER_YEAR + season.index() as u64 * TICKS_PER_SEASON + (part * TICKS_PER_SEASON as f64) as u64,
            season,
            year: 2,
            time_of_day: opt(opts, "time", 0.45f64) as f32,
            weather: Weather::from_id(&opt(opts, "weather", GString::from("clear")).to_string())
                .unwrap_or(Weather::Clear),
            speed: 1,
        };
        m.cursors = vec![(PlayerId(3), "Maren".into(), Pos::new(sx + 5.0, sy - 5.0))];
        godot_print!(
            "fixture: {} buildings, {} squads, start {start:?}",
            m.buildings.len(),
            m.units.len()
        );
    }
}

/// A realm with some history, so that the interface has something to show.
fn seasoned() -> (OwnCiv, Vec<CivPublic>) {
    let mut sim = hm_sim::Sim::new(hm_sim::SimConfig {
        seed: 3,
        width: 160,
        height: 160,
        ai_civs: 4,
        ..Default::default()
    });
    for _ in 0..40 * 60 * TICKS_PER_SECOND {
        sim.step();
    }
    (sim.own(CivId(0)), sim.civs_for(CivId(0)))
}

#[godot_api(secondary)]
impl GameClient {
    /// Enters a made-up world as if a server had sent it. See `fixture` for the options.
    #[func]
    fn bench_enter(&mut self, opts: VarDictionary) {
        WorldView::fill(&opts);
        let (own, mut civs) = seasoned();
        let world = {
            let m = mirror();
            let m = m.borrow();
            for c in &mut civs {
                c.met = true;
                c.capital = m
                    .buildings
                    .values()
                    .find(|b| b.owner == c.id && b.kind == BuildingKind::TownCenter)
                    .map(|b| b.at);
            }
            m.world
        };
        self.handle(ServerMsg::Civs(civs));
        self.handle(ServerMsg::World(world));
        self.handle(ServerMsg::Own(Box::new(own)));
    }

    /// One server update in which every squad moves, some buildings change and the realm is told how it does.
    #[func]
    fn bench_update(&mut self, t: f64) {
        let (entities, own, world) = {
            let m = mirror();
            let m = m.borrow();
            let units = m.units.values().map(|u| {
                let mut v = u.view.clone();
                let a = t as f32 * 0.3 + v.id.0 as f32;
                v.pos = Pos::new(v.pos.x + a.cos() * 0.25, v.pos.y + a.sin() * 0.25);
                v
            });
            let mine = m.buildings.values().filter(|b| b.detail.is_some());
            let mut world = m.world;
            world.tick += 2;
            let entities = ServerMsg::Entities {
                tick: world.tick,
                buildings: mine.take(30).cloned().collect(),
                buildings_gone: vec![],
                units: units.collect(),
                units_gone: vec![],
                pois: vec![],
                pois_gone: vec![],
            };
            // Someone is always on the move, and something always being finished.
            let step = (t * 5.0) as usize;
            let mut sight = m.sight.clone();
            for k in 0..100 {
                let i = (step * 3 + k % 10 + (k / 10) * m.map_w as usize) % sight.len();
                sight[i] = if step.is_multiple_of(2) {
                    Sight::Explored
                } else {
                    Sight::Visible
                };
            }
            let mut done = m.buildings.values().find(|b| b.detail.is_some()).cloned();
            if let Some(b) = &mut done {
                b.hp = b.max_hp;
                b.state = if step.is_multiple_of(10) {
                    BuildingState::Paused
                } else {
                    b.state
                };
                if step % 10 == 5 {
                    b.state = BuildingState::Working;
                }
            }
            let done = ServerMsg::Entities {
                tick: world.tick,
                buildings: done.into_iter().collect(),
                buildings_gone: vec![],
                units: vec![],
                units_gone: vec![],
                pois: vec![],
                pois_gone: vec![],
            };
            (
                [entities, done, ServerMsg::Sight(pack_sight(&sight))],
                ServerMsg::Own(Box::new(m.own.clone())),
                ServerMsg::World(world),
            )
        };
        self.receive_all(&entities);
        self.receive_all(&[own, world]);
        self.hurry();
    }

    /// Everything at once, as after a long absence.
    #[func]
    fn bench_resync(&mut self) {
        let all = {
            let m = mirror();
            let m = m.borrow();
            let tiles = m.tiles.iter().enumerate();
            [
                ServerMsg::Tiles(tiles.filter_map(|(i, t)| Some((i as u32, (*t)?))).collect()),
                ServerMsg::Sight(pack_sight(&m.sight)),
                ServerMsg::Entities {
                    tick: m.world.tick,
                    buildings: m.buildings.values().cloned().collect(),
                    buildings_gone: vec![],
                    units: m.units.values().map(|u| u.view.clone()).collect(),
                    units_gone: vec![],
                    pois: vec![],
                    pois_gone: vec![],
                },
            ]
        };
        self.receive_all(&all);
    }

    fn receive_all(&mut self, msgs: &[ServerMsg]) {
        for msg in msgs {
            let bytes = encode(msg);
            perf::count("network.bytes", bytes.len() as f64);
            // In the game this happens on the network thread.
            let msg = {
                let _span = perf::span("network");
                decode::<ServerMsg>(&bytes).expect("we wrote it")
            };
            let _span = perf::span("mirror");
            self.handle(msg);
        }
    }

    /// Milliseconds all threads of this process have worked so far, and its memory in MB. The time to draw in software
    /// is only comparable that way when other programs run, too.
    #[func]
    fn bench_process(&self) -> Vector2 {
        let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
        let after = stat.rsplit(')').next().unwrap_or_default();
        let field = |n: usize| {
            after
                .split_whitespace()
                .nth(n)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0)
        };
        // User and system time in hundredths of a second, resident pages.
        Vector2::new((field(11) + field(12)) * 10.0, field(21) * 4096.0 / 1048576.0)
    }

    /// The longest that anything took since the last call, in milliseconds.
    #[func]
    fn bench_worst(&self) -> VarDictionary {
        let worst = perf::take_worst().into_iter().filter(|(_, v)| *v > 0.5);
        worst.map(|(k, v)| (k.to_variant(), v.to_variant())).collect()
    }

    /// Totals since the last call: milliseconds, bytes and counts by name.
    #[func]
    fn bench_take(&self) -> VarDictionary {
        perf::take()
            .into_iter()
            .map(|(k, v)| (k.to_variant(), v.to_variant()))
            .collect()
    }
}

#[godot_api(secondary)]
impl WorldView {
    /// Fills the mirror. Options: `seed, size, season, time, weather, year_part (0..1), stress, reveal, buildings,
    /// squads, ships`.
    #[func]
    fn fixture(&mut self, opts: VarDictionary) {
        Self::fill(&opts);
    }

    /// One server update's worth of movement and fighting. Call it five times a second.
    #[func]
    fn fixture_step(&mut self, t: f64) {
        let shared = mirror();
        let mut m = shared.borrow_mut();
        let t = t as f32;
        let mut shots = Vec::new();
        let foes: Vec<Pos> = m
            .units
            .values()
            .filter(|u| u.view.owner.is_none())
            .map(|u| u.view.pos)
            .collect();
        for (id, u) in m.units.iter_mut() {
            let v = &mut u.view;
            u.prev = v.pos;
            u.updated = Instant::now();
            if v.activity == UnitActivity::Moving {
                let a = t * 0.3 + id.0 as f32;
                v.pos.x += a.cos() * 0.25;
                v.pos.y += a.sin() * 0.25;
            } else if v.kind.def().range > 1.0 && (v.owner == Some(CivId(0)) || v.owner.is_none()) {
                let near = if v.owner.is_none() {
                    None
                } else {
                    foes.iter().min_by(|a, b| a.dist(v.pos).total_cmp(&b.dist(v.pos)))
                };
                let target = near.copied().or(Some(Pos::new(v.pos.x, v.pos.y - 3.0)));
                v.activity = UnitActivity::Fighting;
                v.target = target;
                let every = (v.kind.def().attack_secs * 5.0) as i32;
                if v.kind.def().range > 2.0 && ((t * 5.0) as i32 + id.0 as i32) % every == 0 {
                    let siege = v.kind.def().class == UnitClass::Siege;
                    shots.push(Fx::Shot {
                        from: v.pos,
                        to: target.unwrap(),
                        siege,
                    });
                }
            }
        }
        m.fx.extend(shots);
        m.world.tick += 2;
        m.world.time_of_day = (m.world.time_of_day + 2.0 / TICKS_PER_DAY as f32).fract();
    }

    /// Holds everything that moves at one and the same moment, for pictures that can be compared.
    #[func]
    fn bench_pose(&mut self) {
        {
            let shared = mirror();
            let mut m = shared.borrow_mut();
            m.world.speed = 0;
            m.units.values_mut().for_each(|u| u.prev = u.view.pos);
        }
        let Some(stage) = &mut self.stage else { return };
        (stage.sky.clock, stage.sky.cloud_shift, stage.wall_clock) = (100.0, 300.0, 100.0);
        stage.sky.flash = 0.0;
        stage.pose();
    }

    /// Plays one of each effect around a tile.
    #[func]
    fn fixture_fx(&mut self, at: Vector2i) {
        let shared = mirror();
        let mut m = shared.borrow_mut();
        let p = |dx: i32, dy: i32| TilePos::new((at.x + dx) as u16, (at.y + dy) as u16);
        m.fx.extend([
            Fx::Built {
                at: p(0, 0),
                kind: BuildingKind::House,
            },
            Fx::Destroyed {
                at: p(4, 0),
                kind: BuildingKind::Barracks,
            },
            Fx::UnitDied {
                at: p(2, 4).center(),
                kind: UnitKind::Militia,
            },
            Fx::Coins {
                at: p(-2, 1).center(),
                amount: 24,
            },
            Fx::HouseUpgraded { at: p(-4, -2) },
        ]);
    }

    /// Average milliseconds spent on the CPU per frame.
    #[func]
    fn fixture_profile(&mut self) -> f64 {
        let window = self.window();
        let shared = mirror();
        let mut m = shared.borrow_mut();
        let stage = self.stage.as_mut().unwrap();
        let start = Instant::now();
        for _ in 0..60 {
            stage.frame(&mut m, 0.016, &window);
        }
        start.elapsed().as_secs_f64() * 1000.0 / 60.0
    }

    /// Orders queued so far, for checking input by eye.
    #[func]
    fn fixture_orders(&self) -> GString {
        GString::from(&format!("{:?}", mirror().borrow().outbox))
    }
}

impl Builder<'_> {
    /// Marks where the ring road crosses first, so gates land on streets.
    fn wall_ring_after_streets(&mut self, cx: i32, cy: i32) {
        for lane in [-9, 3, 12] {
            for (x, y) in [
                (cx - 14, cy + lane),
                (cx + 14, cy + lane),
                (cx + lane, cy - 14),
                (cx + lane, cy + 14),
            ] {
                self.road(x, y);
            }
        }
        self.wall_ring(cx, cy, 14);
    }
}
