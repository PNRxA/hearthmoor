//! Ships: single hulls that turn slowly, bob at anchor and go down with some dignity.

use super::{
    art::{Anim, Dir},
    batch::{Quad, Tint, flag},
    ground::team_of,
    scene::{Ctx, Layers, T, bar, health_tint},
    units::{Squad, Squads},
    util::hashf,
};
use crate::mirror::Mirror;
use godot::builtin::{Rect2, Vector2};
use hm_content::*;
use hm_protocol::*;

/// Where the pointer can take hold of a ship lying at the origin, in art pixels.
pub fn hold(kind: UnitKind, dir: Dir) -> Rect2 {
    let (w, h) = match kind {
        UnitKind::FishingBoat => (20.0, 24.0),
        UnitKind::Frigate => (44.0, 48.0),
        UnitKind::Galley => (42.0, 32.0),
        _ => (34.0, 38.0),
    };
    let w = if dir == Dir::East { w } else { w * 0.5 };
    Rect2::new(Vector2::new(-w / 2.0, 6.0 - h), Vector2::new(w, h))
}

/// The ship closest to `at`, if one lies there: which way it faces and whose it is.
pub fn wreck(squads: &Squads, at: Pos, kind: UnitKind) -> Option<(bool, Option<CivId>)> {
    let at = Vector2::new(at.x, at.y) * T;
    (squads.map.values())
        .filter(|s| s.kind == kind && s.pos.distance_to(at) < 2.0 * T)
        .min_by(|a, b| a.pos.distance_to(at).total_cmp(&b.pos.distance_to(at)))
        .map(|s| (s.heading().1, s.owner))
}

pub fn draw(c: &Ctx, l: &mut Layers, id: UnitId, u: &UnitView, s: &Squad) {
    let (dir, left, moving) = s.heading();
    let (x, y) = (c.cam.snap(s.pos.x), c.cam.snap(s.pos.y));
    let phase = hashf(id.0 as i32, 0, 74);
    let sheets = &c.art.unit[u.kind.index()];
    let attack = sheets[Anim::Attack as usize][dir as usize];
    let salvo = s.swing * if attack.fps > 0.0 { attack.fps } else { 8.0 };
    let sprite = if u.kind == UnitKind::Frigate && salvo < attack.n as f32 {
        attack.frame(salvo as usize)
    } else {
        let anim = if moving { Anim::Walk } else { Anim::Idle };
        sheets[anim as usize][dir as usize].at(c.t + phase * 3.0)
    };
    let chosen = c.chosen.contains(&id);
    let hovered = c.hovered_unit == Some(id);
    if chosen || hovered {
        let tint = if !chosen {
            Tint::Neutral
        } else if u.owner == c.m.my_civ {
            Tint::Friend
        } else {
            Tint::Foe
        };
        let size = if u.kind == UnitKind::FishingBoat { 1 } else { 2 };
        l.flat.push(
            Quad::new(c.art.fx.ring[size].at(c.wall), x, y)
                .tint(tint)
                .flags(flag::UNLIT),
        );
    }
    let mut q = Quad::new(sprite, x, y)
        .team(team_of(c.m, u.owner))
        .flip(left && dir == Dir::East);
    if s.flash > 0.0 {
        q.flags |= flag::FLASH;
    }
    l.sorted.push_at(s.pos.y + 4.0, q);
    if chosen || hovered {
        l.over.push(q.alpha(0.4));
    }
    let head = y.round() + hold(u.kind, dir).position.y - 6.0;
    let f = u.hp / u.max_hp.max(1.0);
    if f < 0.995 || chosen || hovered || c.show_health {
        bar(c.art, &mut l.over, x.round() - 10.0, head, 20.0, f, health_tint(f));
    }
    // One pip for every squad aboard.
    let n = u.cargo.len() as f32;
    for i in 0..u.cargo.len() {
        let at = x.round() - n * 2.0 + i as f32 * 4.0;
        l.over
            .push(Quad::rect(c.art.shapes.px, at - 0.5, head - 5.0, 4.0, 4.0, Tint::Ink));
        l.over.push(Quad::rect(
            c.art.shapes.px,
            at + 0.5,
            head - 4.0,
            2.0,
            2.0,
            Tint::Select,
        ));
    }
    if u.rank > 0 && (chosen || hovered || c.cam.level() > 2) {
        let pips = c.art.fx.rank[(u.rank.min(3) - 1) as usize];
        l.over.push(Quad::new(pips, x.round(), head - 3.0).flags(flag::UNLIT));
    }
}

/// Every tile that a ship at `from` could sail to, as far as we know the sea. One entry per tile of the map.
pub fn waters(m: &Mirror, from: Pos) -> Vec<bool> {
    let (w, h) = (i32::from(m.map_w), i32::from(m.map_h));
    let mut seen = vec![false; (w * h) as usize];
    let start = from.tile();
    let mut open = vec![(i32::from(start.x), i32::from(start.y))];
    while let Some((x, y)) = open.pop() {
        if x < 0 || y < 0 || x >= w || y >= h || seen[(y * w + x) as usize] {
            continue;
        }
        // What nobody has charted yet may well be sea; the server has the last word.
        if (m.tile(TilePos::new(x as u16, y as u16))).is_none_or(|t| t.terrain.is_water()) {
            seen[(y * w + x) as usize] = true;
            open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
    }
    seen
}

/// Whether a building stands beside any of those waters.
pub fn on_waters(m: &Mirror, sea: &[bool], b: &BuildingView) -> bool {
    let (w, h) = (i32::from(m.map_w), i32::from(m.map_h));
    let (x, y, s) = (i32::from(b.at.x), i32::from(b.at.y), b.kind.def().size as i32);
    (0..s)
        .flat_map(|i| [(x + i, y - 1), (x + i, y + s), (x - 1, y + i), (x + s, y + i)])
        .filter(|&(x, y)| x >= 0 && y >= 0 && x < w && y < h)
        .any(|(x, y)| sea[(y * w + x) as usize])
}

/// What a ship that has just come into sight sounds like, if anything.
pub fn hail(m: &Mirror, u: &UnitView) -> Option<&'static str> {
    if u.kind == UnitKind::PirateShip {
        return Some("pirate_horn");
    }
    let yard = |b: &BuildingView| {
        let mid = b.kind.def().size as f32 / 2.0;
        let at = Pos::new(f32::from(b.at.x) + mid, f32::from(b.at.y) + mid);
        b.kind == BuildingKind::Shipyard && Some(b.owner) == m.my_civ && at.dist(u.pos) < 3.6
    };
    (u.owner == m.my_civ && u.hp >= u.max_hp && m.buildings.values().any(yard)).then_some("ship_launch")
}

/// How much of the view is shallow water, from a few dozen samples: gulls keep to the coast.
pub fn coast(m: &Mirror, view: Rect2) -> f32 {
    const N: i32 = 7;
    let mut wet = 0;
    for j in 0..N {
        for i in 0..N {
            let p = view.position + view.size * Vector2::new((i as f32 + 0.5) / N as f32, (j as f32 + 0.5) / N as f32);
            let t = Pos::new((p.x / T).max(0.0), (p.y / T).max(0.0)).tile();
            wet += i32::from(m.tile(t).is_some_and(|t| t.terrain == Terrain::Water));
        }
    }
    wet as f32 / (N * N) as f32
}
