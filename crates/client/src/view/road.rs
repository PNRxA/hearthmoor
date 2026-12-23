//! What heroes add to the map: the places they go to, the parties on their way there and back, and the star over a squad
//! that one of them leads.

use super::{
    art::{Art, Facings, Sprite},
    batch::{Quad, flag},
    comfort,
    ground::team_of,
    perf,
    scene::{Ctx, Layers, T, tile_px},
    street::{draw_person, heading},
    util::hashf,
    wild::Wild,
};
use godot::builtin::Vector2;
use hm_content::*;
use hm_protocol::*;

pub struct Road {
    /// By [`Quest`]: as it stands there, and when nothing is left in it.
    sites: Vec<Option<[Sprite; 2]>>,
}

impl Road {
    pub fn load(art: &Art) -> Self {
        let site = |q: &Quest| {
            let live = art.get(&format!("site/{}", q.id()))?;
            Some([live, art.get(&format!("site/{}/spent", q.id())).unwrap_or(live)])
        };
        Self {
            sites: Quest::ALL.iter().map(site).collect(),
        }
    }

    pub fn draw(&self, c: &Ctx, l: &mut Layers, wild: &Wild) {
        let _span = perf::span("view.road");
        self.draw_sites(c, l);
        self.draw_parties(c, l, wild);
    }

    fn draw_sites(&self, c: &Ctx, l: &mut Layers) {
        let near = c.view.grow(2.0 * T);
        for s in &c.m.heroes.sites {
            let at = tile_px(s.at);
            let Some(pair) = self.sites[s.quest.index()].filter(|_| near.contains_point(at)) else {
                continue;
            };
            let q = Quad::new(pair[usize::from(s.spent)], at.x, at.y);
            l.sorted.push_at(at.y + 13.0, q);
            if s.spent {
                continue;
            }
            // Something glitters, or for those who want less of that, simply shines.
            let calm = comfort::reduced_flashing() || comfort::reduced_motion();
            let tw = (c.t * 0.5 + hashf(s.at.x.into(), s.at.y.into(), 141)).fract();
            if calm || tw < 0.4 {
                let part = if calm { 0.5 } else { tw / 0.4 };
                let q = Quad::new(c.art.fx.sparkle.once(part), at.x + 17.0, at.y - 10.0);
                l.over.push(q.flags(flag::UNLIT));
            }
        }
    }

    fn draw_parties(&self, c: &Ctx, l: &mut Layers, wild: &Wild) {
        let clock = wild.clock();
        for p in &c.m.parties {
            let mid = p.walk.pos(clock);
            let mid = Vector2::new(mid.x, mid.y) * T;
            if !c.view.grow(3.0 * T).contains_point(mid) {
                continue;
            }
            let way = Vector2::new(
                f32::from(p.walk.to.x) - f32::from(p.walk.from.x),
                f32::from(p.walk.to.y) - f32::from(p.walk.from.y),
            );
            let going = p.walk.part(clock) < 1.0 && way.length() > 0.5 && c.m.world.speed != 0;
            let face = heading(if going { way } else { Vector2::new(1.0, 0.0) });
            let step = if going {
                way / way.length()
            } else {
                Vector2::new(1.0, 0.0)
            };
            for (i, [look, age]) in p.looks.iter().enumerate() {
                let figures = LOOKS[usize::from(*look) % LOOKS.len()].figures[hm_content::stage(u32::from(*age))];
                let looks: &Facings = &c.art.villager[usize::from(figures) % c.art.villager.len()][0];
                // One behind the other, and never quite in line.
                let back = i as f32 * 9.0;
                let side = if i % 2 == 0 { 2.0 } else { -2.0 };
                let at = mid - step * back + Vector2::new(-step.y, step.x) * side;
                let t = if going { c.t + i as f32 * 0.13 } else { 0.0 };
                draw_person(c, l, looks, at, face, t, 1.0);
            }
            // A banner over them, so that a party is not taken for people out for a stroll.
            let at = mid - step * 4.0 + Vector2::new(-3.0, -3.0);
            let cloth = c.art.fx.flag.at(c.t + hashf(p.id as i32, 0, 142));
            let q = Quad::new(cloth, c.cam.snap(at.x), c.cam.snap(at.y));
            l.sorted.push_at(at.y, q.team(team_of(c.m, Some(p.civ))));
        }
    }
}

/// Whether one of our heroes is at the head of this squad.
pub fn led(c: &Ctx, unit: UnitId) -> bool {
    (c.m.heroes.heroes.iter()).any(|h| h.post == HeroPost::Leading(unit))
}
