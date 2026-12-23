//! What is being worked on, and how it is shown: the map is copied into the mirror as if a server had told us about a world like it, so
//! that the usual renderer draws it.

use crate::mirror::Mirror;
use hm_content::*;
use hm_mods::{
    Library, Loadout, MapFile, Problem, Problems,
    edit::{Dirt, Editor, Ground, Tool},
    scenario::Source,
};
use hm_protocol::*;
use hm_words::say;
use std::{cell::RefCell, rc::Rc};

pub struct Desk {
    pub editor: Option<Editor>,
    /// Where the map was saved, if it was.
    pub id: Option<String>,
    pub tool: Tool,
    /// A scenario to be tried out.
    pub scenario: Option<Source>,
    pub revision: i64,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            editor: None,
            id: None,
            tool: Tool::Ground(Ground {
                terrain: Terrain::Grass,
                fresh: false,
            }),
            scenario: None,
            revision: 0,
        }
    }
}

thread_local! {
    static DESK: Rc<RefCell<Desk>> = Rc::default();
}

/// The one desk. Godot calls us on the main thread only.
pub fn desk() -> Rc<RefCell<Desk>> {
    DESK.with(Rc::clone)
}

impl Desk {
    pub fn lay_out(&mut self, map: MapFile, id: Option<String>) {
        self.editor = Some(Editor::new(map));
        self.id = id;
        self.revision += 1;
    }

    /// Changes something that is not part of the map.
    pub fn set(&mut self, f: impl FnOnce(&mut Editor)) {
        if let Some(e) = &mut self.editor {
            f(e);
            self.revision += 1;
        }
    }

    /// Changes the map, and shows what is different.
    pub fn edit<T>(&mut self, m: &mut Mirror, f: impl FnOnce(&mut Editor) -> T) -> Option<T> {
        let e = self.editor.as_mut()?;
        let size = (e.map().w, e.map().h);
        let out = f(e);
        self.revision += 1;
        if (e.map().w, e.map().h) != size {
            self.show(m);
            return Some(out);
        }
        let dirt = e.take_dirt();
        let map = e.map();
        let changed: Vec<usize> = match dirt {
            Dirt::Nothing => return Some(out),
            Dirt::Some(all) => all.into_iter().map(|p| map.idx(p)).collect(),
            Dirt::All => (0..map.terrain.len()).collect(),
        };
        let tile = |i: usize| (i as u32, ground(map.terrain[i], map.feature[i]));
        m.apply_tiles(changed.into_iter().map(tile).collect());
        things(e.map(), m);
        Some(out)
    }

    /// Fills the mirror with the whole map.
    pub fn show(&mut self, m: &mut Mirror) {
        let Some(e) = &mut self.editor else { return };
        e.release();
        e.take_dirt();
        let map = e.map();
        m.clear();
        (m.map_w, m.map_h) = (map.w, map.h);
        m.start = map
            .starts
            .first()
            .copied()
            .unwrap_or(TilePos::new(map.w / 2, map.h / 2));
        m.tiles = (map.terrain.iter().zip(&map.feature))
            .map(|(t, f)| Some(ground(*t, *f)))
            .collect();
        m.sight = vec![Sight::Visible; m.tiles.len()];
        // Noon on a clear day in summer.
        m.world = WorldInfo {
            tick: TICKS_PER_YEAR + TICKS_PER_SEASON * 3 / 2,
            season: Season::Summer,
            year: 2,
            time_of_day: 0.5,
            weather: Weather::Clear,
            speed: 1,
        };
        m.civs = (0..hm_mods::limits::STARTS as u16).map(realm).collect();
        things(map, m);
    }

    /// What it takes to play what lies here.
    pub fn loadout(&self, lib: &Library, scenario: bool) -> Result<Loadout, Problems> {
        if scenario {
            let s = self
                .scenario
                .clone()
                .ok_or_else(|| vec![Problem::plain(say!("There is no scenario to try out."))])?;
            return lib.gather(Vec::new(), Some(s), None);
        }
        let map = self.editor.as_ref().map(|e| e.map().clone());
        let map = map.ok_or_else(|| vec![Problem::plain(say!("There is no map to try out."))])?;
        Loadout::new(Vec::new(), None, Some(map))
    }
}

fn ground(terrain: Terrain, feature: Feature) -> Tile {
    Tile {
        terrain,
        feature,
        road: false,
        owner: None,
        cover: Cover::None,
    }
}

/// Whoever starts there, only for the colour of the flag.
fn realm(i: u16) -> CivPublic {
    CivPublic {
        id: CivId(i),
        name: String::new(),
        culture: Culture::ALL[usize::from(i) % Culture::COUNT],
        color: (i % 16) as u8,
        ruler: Ruler::Ai,
        rulers: vec![],
        age: Age::ALL[0],
        score: 0,
        population: 0,
        capital: None,
        relation: Relation::Neutral,
        trade_pact: false,
        opinion: 0,
        met: true,
        wonders: vec![],
        laurels: 0,
        feast: None,
        faith: None,
        stance: FaithStance::Tolerance,
    }
}

/// Town halls for the starting places, with their number on the plate, and sites and herds as they are in the game.
fn things(map: &MapFile, m: &mut Mirror) {
    let hall = BuildingKind::TownCenter;
    let gone = m
        .buildings
        .keys()
        .copied()
        .filter(|b| b.0 as usize > map.starts.len())
        .collect();
    let halls = map.starts.iter().enumerate().map(|(i, s)| BuildingView {
        id: BuildingId(i as u32 + 1),
        kind: hall,
        owner: CivId(i as u16),
        at: TilePos::new(s.x.saturating_sub(1), s.y.saturating_sub(1)),
        tier: 1,
        hp: hall.def().hp,
        max_hp: hall.def().hp,
        state: BuildingState::Passive,
        name: Some((i + 1).to_string()),
        focus: None,
        faith: None,
        detail: None,
    });
    m.apply_buildings(halls.collect(), gone);
    let sites = map.sites.iter().enumerate().map(|(i, (kind, at))| {
        let id = PoiId(i as u32);
        let site = PoiView {
            id,
            kind: *kind,
            at: *at,
            spent: false,
        };
        (id, site)
    });
    m.pois = sites.collect();
    m.nature.herds = (map.herds.iter().enumerate())
        .map(|(i, h)| HerdView {
            id: i as u32,
            kind: h.kind,
            heads: h.heads,
            walk: Walk::resting(h.at),
            bold: false,
        })
        .collect();
}
