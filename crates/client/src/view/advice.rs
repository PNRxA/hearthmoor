//! Where a building would do well: what an adviser points at. Judged like the preview under the mouse, from what the
//! player knows.

use super::{ground::Ground, placement};
use crate::mirror::Mirror;
use hm_content::*;
use hm_protocol::*;

/// How far from the town hall to look.
const REACH: i32 = 11;

/// The best place for `kind` near `home` that is free right now, whatever it costs. `None` if there is none.
pub fn site(m: &Mirror, g: &Ground, kind: BuildingKind, home: Pos) -> Option<TilePos> {
    let size = kind.def().size as i32;
    let (cx, cy) = (home.x as i32, home.y as i32);
    let mut best: Option<(f32, TilePos)> = None;
    for y in cy - REACH - size..=cy + REACH {
        for x in cx - REACH - size..=cx + REACH {
            if x < 1 || y < 1 {
                continue;
            }
            let at = TilePos::new(x as u16, y as u16);
            if let Some(v) = worth(m, g, kind, at, home)
                && best.is_none_or(|b| v > b.0)
            {
                best = Some((v, at));
            }
        }
    }
    best.map(|b| b.1)
}

fn worth(m: &Mirror, g: &Ground, kind: BuildingKind, at: TilePos, home: Pos) -> Option<f32> {
    let def = kind.def();
    if placement::footprint(at, def.size).any(|(x, y)| placement::tile_problem(m, g, kind, x, y).is_some()) {
        return None;
    }
    let here = placement::center(at, def.size);
    let site = match def.site {
        Site::Any => 0.0,
        Site::Near {
            features,
            radius,
            ideal,
        } => {
            let n = placement::count(m, at, def.size, radius as f32 + def.size as f32 / 2.0, features);
            if n == 0 {
                return None;
            }
            (n as f32 / ideal as f32).min(1.0) * 40.0
        }
        Site::Fertile => {
            let soil = placement::footprint(at, def.size)
                .filter_map(|(x, y)| m.tile(TilePos::new(x as u16, y as u16)))
                .map(|t| t.terrain.fertility());
            soil.sum::<f32>() / (def.size * def.size) as f32 * 30.0
        }
        // Rarely what a beginner is told to look for.
        Site::Shore => return None,
    };
    let mine = || m.buildings.values().filter(|b| Some(b.owner) == m.my_civ);
    let dist = |b: &BuildingView| placement::center(b.at, b.kind.def().size).dist(here);
    // Services want houses around them, and houses want services.
    let serves = if !def.services.is_empty() {
        let served = mine().filter(|b| b.kind == BuildingKind::House && dist(b) <= def.radius);
        served.count() as f32 * 5.0
    } else if kind == BuildingKind::House {
        let near = mine().filter(|b| !b.kind.def().services.is_empty() && dist(b) <= b.kind.def().radius);
        near.count() as f32 * 3.0
    } else {
        0.0
    };
    // Leave lanes between things, and the woods to the foresters.
    let s = def.size as i32;
    let (x, y) = (i32::from(at.x), i32::from(at.y));
    let crowded = (-1..=s)
        .flat_map(|i| [(x + i, y - 1), (x + i, y + s), (x - 1, y + i), (x + s, y + i)])
        .filter(|(x, y)| g.building_on(*x, *y).is_some())
        .count();
    let felled = placement::footprint(at, def.size)
        .filter_map(|(x, y)| m.tile(TilePos::new(x as u16, y as u16)))
        .filter(|t| t.feature != Feature::None)
        .count();
    Some(site + serves - here.dist(home) - crowded as f32 * 4.0 - felled as f32 * 1.5)
}
