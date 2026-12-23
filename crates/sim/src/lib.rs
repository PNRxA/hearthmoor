//! The Hearthmoor world simulation: no IO, no clocks, no threads.
//!
//! [`Sim`] owns a whole world and is advanced by [`Sim::step`]. The same seed and the same commands always give the
//! same world. Each system lives in its own module as an `impl Sim` block.

pub mod ai;
pub mod pathfind;
pub mod worldgen;

mod agents;
mod chronicle;
mod combat;
mod command;
mod construction;
mod deeds;
mod dilemma;
mod diplomacy;
mod economy;
mod explore;
mod faith;
mod folk;
mod governors;
mod heroes;
mod land;
mod life;
mod mods;
mod nature;
mod naval;
mod objectives;
mod raiders;
mod research;
mod rng;
mod save;
mod scenario;
mod spawn;
mod state;
mod stories;
mod table;
mod tale;
mod territory;
mod towns;
mod trade;
mod units;
mod view;
mod vision;
mod weather;

pub use save::LoadError;
pub use scenario::Rules;

use hm_content::*;
use hm_protocol::*;
use land::Land;
use serde::{Deserialize, Serialize};
use state::*;
use std::collections::BTreeMap;
use table::Table;

/// Living realms at any one time; each needs its own banner colour.
pub const MAX_CIVS: usize = 16;
/// Longest side of a map, in tiles.
const MAX_SIDE: u16 = 1024;
/// Seconds of simulation covered by one economy update, which each realm gets every `ECON_TICKS`.
const ECON_TICKS: u64 = TICKS_PER_SECOND as u64;
/// A road gang lays one tile this often.
const ROAD_TICKS: u64 = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SimConfig {
    pub seed: u64,
    pub width: u16,
    pub height: u16,
    pub ai_civs: u16,
    pub raiders: bool,
    pub protection_ticks: u32,
    pub rules: Rules,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            seed: 1,
            width: 256,
            height: 256,
            ai_civs: 5,
            raiders: true,
            protection_ticks: 15 * 60 * TICKS_PER_SECOND,
            rules: Rules::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Controller {
    Human,
    /// Keeps the realm running while its player is away.
    Steward,
    Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CivSpec {
    pub name: String,
    pub culture: Culture,
    pub controller: Controller,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Audience {
    All,
    Civ(CivId),
    /// Any civ that can see this spot.
    Seen(Pos),
}

#[derive(Clone, Debug, PartialEq)]
pub enum SimEvent {
    Notice(Audience, Notice),
    Fx(Audience, Fx),
}

/// A map that was made by hand, with whatever lives on it.
#[derive(Clone, Debug, PartialEq)]
pub struct MadeMap {
    pub map: worldgen::Map,
    /// Kind, home and heads. Without any, herds are scattered as in every other world.
    pub herds: Vec<(Beast, TilePos, u8)>,
}

/// The whole world.
#[derive(Serialize, Deserialize)]
pub struct Sim {
    /// The definitions it was made with, see [`book`]. It cannot run with others.
    book: book::Fingerprint,
    cfg: SimConfig,
    tick: u64,
    rng: rng::Rng,
    land: Land,
    starts: Vec<TilePos>,
    /// Which of them waits for whoever founds the first realm that is not the computer's, see [`Self::place_for_founder`].
    seat: Option<u16>,
    civs: Vec<Civ>,
    buildings: Table<Building>,
    units: Table<Unit>,
    pois: Table<Poi>,
    routes: Table<Route>,
    offers: Table<Offer>,
    pacts: BTreeMap<(u16, u16), Pact>,
    market: Market,
    weather: Weather,
    weather_until: u64,
    annals: chronicle::Annals,
    faiths: faith::Faiths,
    folk: folk::Folk,
    trial: Option<scenario::Trial>,
    nature: nature::Nature,
    heroes: heroes::Heroes,
    next_camp: u64,
    next_id: u32,
    land_dirty: bool,
    roads_dirty: bool,
    #[serde(skip)]
    events: Vec<SimEvent>,
    #[serde(skip)]
    cells: units::Cells,
    /// `civs.len()` squared; true where the row is at war with the column.
    #[serde(skip)]
    war: Vec<bool>,
}

impl Sim {
    /// Generates the map and settles the AI civs.
    pub fn new(cfg: SimConfig) -> Self {
        // Keep the grid small enough for its indices and the protocol's frames.
        let (w, h) = (cfg.width.min(MAX_SIDE), cfg.height.min(MAX_SIDE));
        let map = worldgen::generate_kind(cfg.seed, w, h, cfg.rules.map);
        let made = cfg.rules.scenario == Some(Scenario::Added);
        Self::populate(cfg, map, &[], made)
    }

    /// The same on a map that was made by hand. Its size replaces the one in `cfg`. It must have at least one start, and
    /// every place on it must lie inside it.
    pub fn on(mut cfg: SimConfig, made: MadeMap) -> Self {
        (cfg.width, cfg.height) = (made.map.w, made.map.h);
        Self::populate(cfg, made.map, &made.herds, true)
    }

    fn populate(cfg: SimConfig, map: worldgen::Map, herds: &[(Beast, TilePos, u8)], made: bool) -> Self {
        let tiles = (map.terrain.iter().zip(&map.feature))
            .map(|(&terrain, &feature)| Tile {
                terrain,
                feature,
                road: false,
                owner: None,
                cover: Cover::None,
            })
            .collect();
        let mut sim = Self {
            book: book::fingerprint(),
            rng: rng::Rng::new(cfg.seed ^ 0x6865_6172_7468),
            tick: 0,
            land: Land::new(map.w, map.h, tiles),
            starts: map.starts,
            seat: None,
            civs: Vec::new(),
            buildings: Table::default(),
            units: Table::default(),
            pois: Table::default(),
            routes: Table::default(),
            offers: Table::default(),
            pacts: BTreeMap::new(),
            market: Market::new(),
            weather: Weather::Clear,
            weather_until: TICKS_PER_DAY,
            next_camp: 5 * u64::from(TICKS_PER_SECOND) * 60,
            annals: chronicle::Annals::default(),
            faiths: faith::Faiths::default(),
            folk: folk::Folk::new(cfg.seed),
            trial: cfg.rules.scenario.map(scenario::Trial::new),
            nature: nature::Nature::new(cfg.seed, cfg.rules.wildness.is_some(), &map.fresh),
            heroes: heroes::Heroes::new(cfg.seed, cfg.rules.scenario.is_none()),
            next_id: 1,
            land_dirty: false,
            roads_dirty: false,
            events: Vec::new(),
            cells: units::Cells::default(),
            war: Vec::new(),
            cfg,
        };
        for (kind, at) in map.pois {
            if sim.cfg.raiders || !matches!(kind, PoiKind::RaiderCamp | PoiKind::PirateCove) {
                sim.add_poi(kind, at);
            }
        }
        if made {
            sim.seat = sim.place_for_founder();
        }
        for k in 0..usize::from(sim.cfg.ai_civs).min(MAX_CIVS) {
            if !sim.settle_rival(k) {
                break;
            }
        }
        sim.nature_begins(herds);
        sim.heroes_begin();
        sim.events.clear();
        sim
    }

    /// The definitions this world was made with.
    pub fn book(&self) -> book::Fingerprint {
        self.book
    }

    pub fn step(&mut self) {
        assert_eq!(
            self.book,
            book::fingerprint(),
            "another book is open than the one of this world"
        );
        self.tick += 1;
        self.weather_step();
        self.market_step();
        for c in 0..self.civs.len() {
            if !self.civs[c].fallen && (self.tick + c as u64).is_multiple_of(ECON_TICKS) {
                // Once, unless the world was made to run at another pace.
                for _ in 0..self.cfg.rules.pace.beats(self.tick / ECON_TICKS) {
                    self.economy(c);
                }
                self.shield_step(c);
            }
            if self.tick.is_multiple_of(ROAD_TICKS) {
                self.roads_step(c);
            }
        }
        self.units_step();
        self.naval_step();
        self.raiders_step();
        self.trial_step();
        self.nature_step();
        self.heroes_step();
        self.trade_step();
        self.diplomacy_step();
        self.faith_step();
        if self.tick.is_multiple_of(ECON_TICKS) {
            self.explore_step();
            self.territory_step();
        }
        self.vision_step();
        self.folk_step();
        self.chronicle_step();
        for c in 0..self.civs.len() {
            if !self.civs[c].fallen
                && self.civs[c].controller != Controller::Human
                && (self.tick + c as u64 * 7).is_multiple_of(20)
            {
                self.think(c);
            }
        }
    }

    fn think(&mut self, c: usize) {
        let steward = self.civs[c].controller == Controller::Steward;
        let mut memory = std::mem::take(&mut self.civs[c].memory);
        let orders = ai::think(self, CivId(c as u16), steward, &mut memory);
        self.civs[c].memory = memory;
        for order in orders {
            // The AI plays by the same rules as everyone and simply tries again later.
            let _ = self.command(CivId(c as u16), &order);
        }
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn size(&self) -> (u16, u16) {
        (self.land.w, self.land.h)
    }
    /// Tiles off the map read as deep water.
    pub fn tile(&self, p: TilePos) -> Tile {
        self.land.get(p).copied().unwrap_or(Tile {
            terrain: Terrain::DeepWater,
            feature: Feature::None,
            road: false,
            owner: None,
            cover: Cover::None,
        })
    }
    /// Increments whenever any tile changes.
    pub fn tiles_revision(&self) -> u64 {
        self.land.rev
    }
    pub fn drain_events(&mut self) -> Vec<SimEvent> {
        std::mem::take(&mut self.events)
    }

    fn new_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    /// The civ's index if it exists and has not fallen.
    fn living(&self, civ: CivId) -> Option<usize> {
        let c = usize::from(civ.0);
        self.civs.get(c).is_some_and(|v| !v.fallen).then_some(c)
    }
    fn season(&self) -> Season {
        if self.endless_winter() {
            return Season::Winter;
        }
        Season::ALL[(self.tick / TICKS_PER_SEASON % 4) as usize]
    }

    fn tell(&mut self, civ: CivId, kind: NoticeKind, text: String, at: Option<TilePos>) {
        self.notice(Audience::Civ(civ), kind, text, at);
    }
    /// The text is a `String` and not a `&str`, so that nobody passes a bare `mark!`: players would read it in English. See [`known`].
    fn notice(&mut self, who: Audience, kind: NoticeKind, text: String, at: Option<TilePos>) {
        self.push_event(SimEvent::Notice(who, Notice { kind, text, at }));
    }
    /// Like [`Self::tell`], but at most once per `secs` for each kind of nag.
    fn nag(&mut self, civ: CivId, nag: Nag, secs: u64, kind: NoticeKind, text: String, at: Option<TilePos>) {
        let now = self.tick;
        let c = &mut self.civs[usize::from(civ.0)];
        if c.nags.get(&nag).is_none_or(|t| *t <= now) {
            c.nags.insert(nag, now + secs * u64::from(TICKS_PER_SECOND));
            self.tell(civ, kind, text, at);
        }
    }
    fn fx(&mut self, at: Pos, fx: Fx) {
        self.push_event(SimEvent::Fx(Audience::Seen(at), fx));
    }
    fn push_event(&mut self, e: SimEvent) {
        // Nobody listening: do not hoard.
        if self.events.len() >= 20_000 {
            self.events.clear();
        }
        self.events.push(e);
    }
}

#[cfg(test)]
mod naval_tests;
#[cfg(test)]
mod tests;
