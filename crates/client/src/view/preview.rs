//! Ghosts of things about to be built or removed, and marks around what is selected.

use super::{
    batch::{Quad, Tint, flag},
    comfort,
    effects::corners,
    ground::team_of,
    input::{Controls, Mode, Selection},
    placement::{self, Verdict},
    scene::{Ctx, Layers, T, building_sprite, tile_px, wall_mask},
    stage::Stage,
};
use crate::mirror::Mirror;
use godot::builtin::{Rect2, Vector2, Vector3};
use hm_content::*;
use hm_protocol::*;

enum What {
    Building(BuildingKind, TilePos),
    Road,
    Wall,
    Clear,
}

pub struct Preview {
    what: What,
    /// Tiles touched, and whether each is fine.
    tiles: Vec<(TilePos, bool)>,
    pub reach: Option<Vector3>,
    pub verdict: Verdict,
}

impl Preview {
    fn new(what: What, tiles: Vec<(TilePos, bool)>, verdict: Verdict) -> Self {
        Self {
            what,
            tiles,
            reach: None,
            verdict,
        }
    }

    /// What the current mode would do under the mouse.
    pub fn of(s: &Stage, m: &Mirror) -> Option<Self> {
        let fine = |detail: String| Verdict {
            ok: true,
            reason: String::new(),
            detail,
        };
        let sorry = |reason: &str| Verdict {
            ok: false,
            reason: reason.into(),
            detail: String::new(),
        };
        let has_road = |t: &TilePos| m.tile(*t).is_some_and(|t| t.road);
        let free = |kind, x, y| placement::tile_problem(m, &s.ground, kind, x, y).is_none();
        let pos = |x: i32, y: i32| TilePos::new(x as u16, y as u16);
        match s.controls.mode {
            Mode::Place(kind) => {
                let p = s.camera.to_world(s.controls.mouse);
                let size = kind.def().size;
                let at = placement::snap(m, size, p.x, p.y);
                let tiles = placement::footprint(at, size)
                    .map(|(x, y)| (pos(x, y), free(kind, x, y)))
                    .collect();
                let verdict = placement::check(m, &s.ground, kind, at);
                let reach = placement::reach(kind, at);
                Some(Self {
                    reach,
                    ..Self::new(What::Building(kind, at), tiles, verdict)
                })
            }
            Mode::Road { remove: true } => {
                s.controls.hover.tile?;
                let line = s.drag_line(m);
                let n = line.iter().filter(|t| has_road(t)).count();
                let tiles = line.iter().map(|t| (*t, has_road(t))).collect();
                let plural = if n == 1 { "tile" } else { "tiles" };
                let verdict = if n > 0 {
                    fine(format!("Remove {n} {plural}"))
                } else {
                    sorry("No road here")
                };
                Some(Self::new(What::Clear, tiles, verdict))
            }
            Mode::Road { remove: false } => {
                s.controls.hover.tile?;
                let line = s.drag_line(m);
                let tiles = line
                    .iter()
                    .map(|t| (*t, placement::road_problem(m, &s.ground, *t).is_none()))
                    .collect();
                Some(Self::new(
                    What::Road,
                    tiles,
                    placement::line_verdict(m, &s.ground, &line, false),
                ))
            }
            Mode::Wall => {
                s.controls.hover.tile?;
                let line = s.drag_line(m);
                let tiles = line
                    .iter()
                    .map(|t| (*t, free(BuildingKind::Wall, t.x as i32, t.y as i32)))
                    .collect();
                Some(Self::new(
                    What::Wall,
                    tiles,
                    placement::line_verdict(m, &s.ground, &line, true),
                ))
            }
            Mode::Demolish => {
                let tile = s.controls.hover.tile?;
                let target = s.controls.hover.building.and_then(|b| m.buildings.get(&b));
                Some(match target.filter(|b| Some(b.owner) == m.my_civ) {
                    Some(b) => {
                        let tiles = placement::footprint(b.at, b.kind.def().size).map(|(x, y)| (pos(x, y), false));
                        Self::new(
                            What::Clear,
                            tiles.collect(),
                            fine(format!("Demolish {}", b.kind.name())),
                        )
                    }
                    None if has_road(&tile) => Self::new(What::Clear, vec![(tile, false)], fine("Remove road".into())),
                    None => Self::new(What::Clear, Vec::new(), sorry("Nothing of yours here")),
                })
            }
            Mode::Select | Mode::Target(_) | Mode::Paint => None,
        }
    }

    /// `refused` is how long the ghost still shakes its head after an impossible click.
    pub fn draw(&self, c: &Ctx, refused: f32, l: &mut Layers) {
        let sway = if refused > 0.0 && !comfort::reduced_motion() {
            ((refused * 60.0).sin() * 2.0).round()
        } else {
            0.0
        };
        let px = c.art.shapes.px;
        for (t, ok) in &self.tiles {
            let at = tile_px(*t);
            let tint = match (ok, matches!(self.what, What::Clear)) {
                (true, false) => Tint::Good,
                (true, true) => Tint::Warn,
                (false, _) => Tint::Bad,
            };
            l.top
                .push(Quad::rect(px, at.x + 1.0 + sway, at.y + 1.0, 14.0, 14.0, tint).alpha(0.38));
            l.top
                .push(Quad::rect(px, at.x + sway, at.y, 16.0, 16.0, tint).alpha(0.22));
        }
        let tint = if self.verdict.ok { Tint::Good } else { Tint::Bad };
        let team = team_of(c.m, c.m.my_civ);
        let planned = |x: i32, y: i32| self.tiles.iter().any(|(t, _)| (t.x as i32, t.y as i32) == (x, y));
        let road_at = |x: i32, y: i32| {
            planned(x, y) || x >= 0 && y >= 0 && c.m.tile(TilePos::new(x as u16, y as u16)).is_some_and(|t| t.road)
        };
        match self.what {
            What::Building(kind, at) => {
                let walls = wall_mask(c.ground, c.m, at, &|_, _| false);
                let (s, _) = building_sprite(c.art, c.sky, kind, at, 1, walls);
                let a = tile_px(at);
                let ghost = Quad::new(s.at(c.wall), a.x + sway, a.y).team(team).tint(tint);
                l.top.push(ghost.flags(flag::GHOST | flag::UNLIT));
                let r = Rect2::new(a, Vector2::ONE * kind.def().size as f32 * T).grow(1.0);
                corners(c.art, &mut l.top, r, tint, 1.0);
            }
            What::Wall | What::Road => {
                for (t, _) in self.tiles.iter().filter(|t| t.1) {
                    let (x, y) = (t.x as i32, t.y as i32);
                    let sprite = if matches!(self.what, What::Wall) {
                        Some(c.art.wall[wall_mask(c.ground, c.m, *t, &planned)])
                    } else {
                        let sides = [(0, -1), (1, 0), (0, 1), (-1, 0)];
                        let mask: u8 = sides
                            .iter()
                            .enumerate()
                            .map(|(i, (dx, dy))| u8::from(road_at(x + dx, y + dy)) << i)
                            .sum();
                        let wet = c.m.tile(*t).is_some_and(|t| t.terrain.is_water());
                        c.art.get(&format!("{}/{mask}", if wet { "bridge" } else { "road" }))
                    };
                    if let Some(s) = sprite {
                        let at = tile_px(*t);
                        l.top.push(
                            Quad::new(s, at.x + sway, at.y)
                                .tint(tint)
                                .flags(flag::GHOST | flag::UNLIT),
                        );
                    }
                }
            }
            What::Clear => {}
        }
    }
}

pub fn draw_selected(c: &Ctx, s: &Controls, l: &mut Layers) {
    match &s.selection {
        Selection::Tile(t) => corners(
            c.art,
            &mut l.top,
            Rect2::new(tile_px(*t), Vector2::ONE * T),
            Tint::Select,
            1.0,
        ),
        Selection::Buildings(ids) => {
            for b in ids.iter().filter_map(|b| c.m.buildings.get(b)) {
                let Some(to) = b.detail.as_ref().and_then(|d| d.rally) else {
                    continue;
                };
                let from = placement::center(b.at, b.kind.def().size);
                let (from, to) = (Vector2::new(from.x, from.y) * T, Vector2::new(to.x, to.y) * T);
                let n = ((to - from).length() / 7.0) as i32;
                for i in 1..n {
                    let p = from.lerp(to, (i as f32 + (c.wall * 2.0).fract()) / n as f32).round();
                    l.top
                        .push(Quad::rect(c.art.shapes.px, p.x, p.y, 2.0, 2.0, Tint::Select).alpha(0.8));
                }
                let team = team_of(c.m, Some(b.owner));
                l.top.push(
                    Quad::new(c.art.fx.flag.at(c.wall), to.x, to.y)
                        .team(team)
                        .flags(flag::UNLIT),
                );
            }
        }
        Selection::Units(ids) => {
            // A lone band of settlers is invited to found a town.
            if let [id] = ids[..]
                && let Some(s) = c.m.units.get(&id)
                && s.view.kind == UnitKind::Settler
                && s.view.owner == c.m.my_civ
            {
                let at = Vector2::new(s.view.pos.x, s.view.pos.y) * T;
                let y = at.y.round() - 26.0 + comfort::sway((c.wall * 3.0).sin() * 1.5).round();
                let q = Quad::new(c.art.fx.badge_settle, at.x.round(), y).team(team_of(c.m, s.view.owner));
                l.top.push(q.flags(flag::UNLIT));
            }
        }
        // Whoever it is walks about, and `street` rings them.
        Selection::None | Selection::Person(_) => {}
    }
    if s.pad.on {
        draw_cursor(c, s, l);
        return;
    }
    let idle = s.mode == Mode::Select && s.hover.building.is_none() && s.hover.unit.is_none() && s.band().is_none();
    if let Some(t) = s.hover.tile.filter(|t| idle && c.m.sight_at(*t) != Sight::Unknown) {
        corners(
            c.art,
            &mut l.top,
            Rect2::new(tile_px(t), Vector2::ONE * T),
            Tint::White,
            0.5,
        );
    }
}

/// Where a gamepad points: golden brackets around whatever its button would pick, and a crosshair at the very spot.
fn draw_cursor(c: &Ctx, s: &Controls, l: &mut Layers) {
    let placing = matches!(s.mode, Mode::Place(_));
    // Whoever walks in the street gets a ring there.
    if s.band().is_none() && !placing && s.hover.person.is_none() {
        let unit = s.hover.unit.and_then(|u| c.m.units.get(&u));
        let building = s.hover.building.and_then(|b| c.m.buildings.get(&b));
        let around = if let Some(u) = unit {
            let at = Vector2::new(u.view.pos.x, u.view.pos.y) * T;
            Some(Rect2::new(at - Vector2::new(11.0, 16.0), Vector2::new(22.0, 22.0)))
        } else if let Some(b) = building {
            Some(Rect2::new(tile_px(b.at), Vector2::ONE * b.kind.def().size as f32 * T).grow(1.0))
        } else {
            s.hover.tile.map(|t| Rect2::new(tile_px(t), Vector2::ONE * T))
        };
        if let Some(r) = around {
            corners(c.art, &mut l.top, r, Tint::Select, 1.0);
        }
    }
    let at = s.pad.at.round();
    for (grow, tint) in [(1.0, Tint::Ink), (0.0, Tint::White)] {
        for (x, y, w, h) in [
            (-5.0, 0.0, 3.0, 1.0),
            (3.0, 0.0, 3.0, 1.0),
            (0.0, -5.0, 1.0, 3.0),
            (0.0, 3.0, 1.0, 3.0),
        ] {
            let q = Quad::rect(
                c.art.shapes.px,
                at.x + x - grow,
                at.y + y - grow,
                w + 2.0 * grow,
                h + 2.0 * grow,
                tint,
            );
            l.top.push(q.flags(flag::UNLIT));
        }
    }
}
