//! A real world, run by the simulation inside the client, to look at the wild without waiting for it. Built only with
//! `--features fixture`; used by `game/tests/wild.gd`.

use crate::{game_client::GameClient, mirror::mirror};
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use hm_sim::{CivSpec, Controller, Rules, Sim, SimConfig};
use std::cell::RefCell;

thread_local! {
    /// The hour to show instead of the real one.
    static HOUR: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
    static WORLD: RefCell<Option<(Sim, CivId)>> = const { RefCell::new(None) };
}

fn opt<T: FromGodot>(d: &VarDictionary, key: &str, or: T) -> T {
    d.get(key).and_then(|v| v.try_to::<T>().ok()).unwrap_or(or)
}

#[godot_api(secondary)]
impl GameClient {
    /// Enters a world that the computer has ruled for `minutes`, and lets it run on to `season`. Options: `seed`, `size`,
    /// `ai_civs`, `minutes`, `season`, `wildness`. Returns the tile of the capital.
    #[func]
    fn wild_enter(&mut self, opts: VarDictionary) -> Vector2i {
        let size = opt(&opts, "size", 160i64) as u16;
        let wildness = Wildness::from_id(&opt(&opts, "wildness", GString::from("normal")).to_string());
        let mut sim = Sim::new(SimConfig {
            seed: opt(&opts, "seed", 3i64) as u64,
            width: size,
            height: size,
            ai_civs: opt(&opts, "ai_civs", 3i64) as u16,
            rules: Rules {
                wildness,
                ..Rules::default()
            },
            ..Default::default()
        });
        let spec = CivSpec {
            name: "Fernhollow".into(),
            culture: Culture::from_index(opt(&opts, "culture", 0i64) as usize).unwrap_or(Culture::Aldermoor),
            controller: Controller::Ai,
        };
        let civ = sim.spawn_civ(spec).unwrap_or(CivId(0));
        for _ in 0..opt(&opts, "minutes", 30i64) as u32 * 60 * TICKS_PER_SECOND {
            sim.step();
        }
        if let Some(season) = Season::from_id(&opt(&opts, "season", GString::new()).to_string()) {
            while sim.world_info().season != season {
                sim.step();
            }
        }
        sim.set_controller(civ, Controller::Human);
        let start = sim.capital(civ).unwrap_or_default();
        let (map_w, map_h) = sim.size();
        self.handle(ServerMsg::Welcome {
            player: PlayerId(1),
            civ,
            map_w,
            map_h,
            start,
            host: true,
            resumed: false,
        });
        WORLD.set(Some((sim, civ)));
        self.wild_show(0);
        Vector2i::new(start.x.into(), start.y.into())
    }

    /// Runs the world for some ticks and shows everything there is to see.
    #[func]
    pub(crate) fn wild_show(&mut self, ticks: i64) {
        let Some((mut sim, civ)) = WORLD.take() else { return };
        for _ in 0..ticks {
            sim.step();
        }
        let sight = sim.sight(civ).to_vec();
        let (w, _) = sim.size();
        let known = mirror().borrow().tiles.clone();
        let tiles = (sight.iter().enumerate())
            .filter(|(_, s)| **s != Sight::Unknown)
            .map(|(i, _)| {
                let p = TilePos::new((i % usize::from(w)) as u16, (i / usize::from(w)) as u16);
                (i as u32, sim.tile(p))
            })
            .filter(|(i, t)| known.get(*i as usize) != Some(&Some(*t)))
            .collect();
        let (buildings, units, pois) = (sim.buildings_for(civ), sim.units_for(civ), sim.pois_for(civ));
        let (gone_b, gone_u) = {
            let m = mirror();
            let m = m.borrow();
            let b = m.buildings.keys().filter(|id| !buildings.iter().any(|b| b.id == **id));
            let u = m.units.keys().filter(|id| !units.iter().any(|u| u.id == **id));
            (b.copied().collect(), u.copied().collect())
        };
        for msg in [
            ServerMsg::Tiles(tiles),
            ServerMsg::Sight(pack_sight(&sight)),
            ServerMsg::Entities {
                tick: sim.tick(),
                buildings,
                buildings_gone: gone_b,
                units,
                units_gone: gone_u,
                pois,
                pois_gone: vec![],
            },
            ServerMsg::World(WorldInfo {
                time_of_day: HOUR.get().unwrap_or(sim.world_info().time_of_day),
                ..sim.world_info()
            }),
            ServerMsg::Civs(sim.civs_for(civ)),
            ServerMsg::Nature(Box::new(sim.nature_for(civ))),
            ServerMsg::Own(Box::new(sim.own(civ))),
            ServerMsg::Chronicle(Box::new(sim.chronicle_for(civ))),
            ServerMsg::Folk(Box::new(sim.folk_view(civ))),
            ServerMsg::Heroes(Box::new(sim.heroes_for(civ))),
            ServerMsg::Parties(sim.parties_for(civ)),
        ] {
            self.handle(msg);
        }
        let notices = (sim.drain_events().into_iter())
            .filter_map(|e| match e {
                hm_sim::SimEvent::Notice(hm_sim::Audience::Civ(c), n) if c == civ => Some(n),
                hm_sim::SimEvent::Notice(hm_sim::Audience::All, n) => Some(n),
                _ => None,
            })
            .collect();
        self.handle(ServerMsg::Notices(notices));
        WORLD.set(Some((sim, civ)));
    }

    /// Shows the world at another time of day, 0..1. Below 0 is the real one again.
    #[func]
    fn wild_time(&mut self, hour: f64) {
        HOUR.set((hour >= 0.0).then_some(hour as f32));
    }

    /// Calls a danger down on our realm.
    #[func]
    fn wild_provoke(&mut self, hazard: GString, bite: f64) -> bool {
        WORLD.with_borrow_mut(|w| {
            let (Some((sim, civ)), Some(h)) = (w.as_mut(), Hazard::from_id(&hazard.to_string())) else {
                return false;
            };
            sim.provoke(*civ, h, bite as f32)
        })
    }

    /// Brings a legendary beast near. Returns where it is, or (-1, -1).
    #[func]
    fn wild_summon(&mut self, legend: GString) -> Vector2i {
        WORLD.with_borrow_mut(|w| {
            let at = w.as_mut().and_then(|(sim, civ)| {
                let l = Legend::from_id(&legend.to_string())?;
                sim.summon(*civ, l)
            });
            at.map_or(Vector2i::new(-1, -1), |p| Vector2i::new(p.x.into(), p.y.into()))
        })
    }

    /// Where a legendary beast is right now, if it is in sight, or (-1, -1).
    #[func]
    fn wild_where(&self, legend: GString) -> Vector2i {
        let m = mirror();
        let m = m.borrow();
        let id = Legend::from_id(&legend.to_string());
        let walk = (m.nature.legends.iter().find(|l| Some(l.legend) == id)).and_then(|l| l.walk);
        walk.map_or(Vector2i::new(-1, -1), |w| {
            let p = w.pos(m.world.tick as f64);
            Vector2i::new(p.x as i32, p.y as i32)
        })
    }
}

/// Gives an order to our realm in the world of the fixture, if there is one, as a server would.
pub fn rule(command: &Command) -> Option<Result<(), String>> {
    WORLD.with_borrow_mut(|w| (w.as_mut()).map(|(sim, civ)| sim.command(*civ, command).map_err(|why| why.to_string())))
}
