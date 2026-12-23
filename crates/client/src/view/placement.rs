//! Local checks and previews for things about to be built. The server has the final word;
//! this only has to explain itself well and agree nearly always.

use super::{ground::Ground, scene::T};
use crate::mirror::Mirror;
use godot::builtin::Vector3;
use hm_content::*;
use hm_protocol::*;
use hm_words::{many, say};

/// What the player is told about a spot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Verdict {
    pub ok: bool,
    pub reason: String,
    pub detail: String,
}

impl Verdict {
    fn new(reason: Option<String>, detail: String) -> Self {
        Self {
            ok: reason.is_none(),
            reason: reason.unwrap_or_default(),
            detail,
        }
    }
}

pub fn footprint(at: TilePos, size: u32) -> impl Iterator<Item = (i32, i32)> {
    let s = size as i32;
    (0..s * s).map(move |i| (at.x as i32 + i % s, at.y as i32 + i / s))
}

fn tile(m: &Mirror, x: i32, y: i32) -> Option<Tile> {
    (x >= 0 && y >= 0).then(|| m.tile(TilePos::new(x as u16, y as u16)))?
}

/// Why this one tile cannot be built on.
pub fn tile_problem(m: &Mirror, g: &Ground, kind: BuildingKind, x: i32, y: i32) -> Option<String> {
    let Some(t) = tile(m, x, y) else {
        return Some(say!("Unexplored land"));
    };
    let anywhere = matches!(kind, BuildingKind::Wall | BuildingKind::Watchtower | BuildingKind::Gate);
    if t.owner.is_none() || t.owner != m.my_civ {
        return Some(say!("Outside your borders"));
    }
    if t.terrain.is_water() {
        return Some(say!("Cannot build on water"));
    }
    if !anywhere && !t.terrain.buildable() {
        return Some(say!("Too steep to build on"));
    }
    if let Some(b) = g.building_on(x, y).and_then(|id| m.buildings.get(&id)) {
        let own_wall = b.kind == BuildingKind::Wall && Some(b.owner) == m.my_civ;
        if kind != BuildingKind::Gate || !own_wall {
            return Some(say!("Another building is in the way"));
        }
    }
    if !t.feature.clearable() {
        return Some(say!("A deposit is in the way"));
    }
    if t.road && kind != BuildingKind::Gate {
        return Some(say!("A road is in the way"));
    }
    None
}

pub fn count(m: &Mirror, at: TilePos, size: u32, radius: f32, want: &[Feature]) -> usize {
    let c = center(at, size);
    let r = radius.ceil() as i32 + 1;
    let (cx, cy) = (c.x as i32, c.y as i32);
    let mut n = 0;
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            let near = Pos::new(x as f32 + 0.5, y as f32 + 0.5).dist(c) <= radius;
            if near && tile(m, x, y).is_some_and(|t| want.contains(&t.feature)) {
                n += 1;
            }
        }
    }
    n
}

pub fn center(at: TilePos, size: u32) -> Pos {
    Pos::new(at.x as f32 + size as f32 / 2.0, at.y as f32 + size as f32 / 2.0)
}

/// The circle worth showing for a building: `(x, y, radius)` in tiles.
pub fn reach(kind: BuildingKind, at: TilePos) -> Option<Vector3> {
    let def = kind.def();
    let r = match def.site {
        Site::Near { radius, .. } => radius as f32 + def.size as f32 / 2.0,
        _ if def.radius > 0.0 && def.radius < 200.0 => def.radius,
        _ => return None,
    };
    let c = center(at, def.size);
    Some(Vector3::new(c.x, c.y, r))
}

fn percent(f: f32) -> i32 {
    (f * 100.0).round() as i32
}

/// Expected efficiency as a sentence, or why the site will not work.
fn site(m: &Mirror, kind: BuildingKind, at: TilePos) -> Result<String, String> {
    let def = kind.def();
    match def.site {
        Site::Any => Ok(String::new()),
        Site::Near {
            features,
            radius,
            ideal,
        } => {
            let r = radius as f32 + def.size as f32 / 2.0;
            let n = count(m, at, def.size, r, features);
            if n == 0 {
                return Err(match kind {
                    BuildingKind::LumberCamp => say!("No trees within reach"),
                    BuildingKind::Forager => say!("No bushes or woods within reach"),
                    BuildingKind::Quarry => say!("No stone outcrop within reach"),
                    BuildingKind::ClayPit => say!("No clay bank within reach"),
                    BuildingKind::Mine => say!("No ore or gold vein within reach"),
                    _ => say!("Nothing to gather within reach"),
                });
            }
            let share = percent((n as f32 / ideal as f32).min(1.0));
            // translators: how good a place for a building is, up to 100%
            let out = match kind {
                BuildingKind::LumberCamp => say!("Woodland: {n}%", n = share),
                BuildingKind::Forager => say!("Wild food: {n}%", n = share),
                BuildingKind::Quarry => say!("Stone: {n}%", n = share),
                BuildingKind::ClayPit => say!("Clay: {n}%", n = share),
                BuildingKind::Mine => match count(m, at, def.size, 4.0, &[Feature::GoldDeposit]) {
                    0 => say!("Ore: {n}%", n = share),
                    gold => say!("Ore: {n}%, gold: {gold}%", n = share, gold = (gold * 100 / 3).min(100)),
                },
                _ => say!("Site: {n}%", n = share),
            };
            Ok(out)
        }
        Site::Fertile => {
            let land: Vec<f32> = footprint(at, def.size)
                .filter_map(|(x, y)| tile(m, x, y))
                .map(|t| t.fertility())
                .collect();
            let f = land.iter().sum::<f32>() / land.len().max(1) as f32;
            if f <= 0.0 {
                Err(say!("Nothing grows here"))
            } else {
                Ok(say!("Fertility: {n}%", n = percent(f)))
            }
        }
        Site::Shore => {
            let s = def.size as i32;
            let (x, y) = (at.x as i32, at.y as i32);
            let wet = |x, y| tile(m, x, y).is_some_and(|t| t.terrain.is_water());
            let shore =
                (0..s).any(|i| wet(x + i, y - 1) || wet(x + i, y + s) || wet(x - 1, y + i) || wet(x + s, y + i));
            if !shore {
                return Err(say!("Must stand at the water's edge"));
            }
            if kind == BuildingKind::Shipyard && !leads_to_sea(m, at, def.size) {
                return Err(say!("Ships cannot reach the sea from here"));
            }
            if kind == BuildingKind::Fishery {
                let fish = count(m, at, def.size, def.radius, &[Feature::Fish]);
                Ok(say!("Fishing: {n}%", n = percent((0.5 + 0.2 * fish as f32).min(1.3))))
            } else {
                Ok(String::new())
            }
        }
    }
}

/// Whether the water beside a site is more than a pond, as far as we know. The server has the last word.
fn leads_to_sea(m: &Mirror, at: TilePos, size: u32) -> bool {
    const SEA: usize = 900;
    let (w, h) = (m.map_w as i32, m.map_h as i32);
    let (x, y, s) = (at.x as i32, at.y as i32, size as i32);
    let mut open: Vec<(i32, i32)> = (0..s)
        .flat_map(|i| [(x + i, y - 1), (x + i, y + s), (x - 1, y + i), (x + s, y + i)])
        .collect();
    let mut seen = std::collections::HashSet::new();
    while let Some((x, y)) = open.pop() {
        let Some(t) = tile(m, x, y).filter(|_| x < w && y < h) else {
            // Unknown waters beyond known ones may well be the sea.
            if !seen.is_empty() && x >= 0 && y >= 0 && x < w && y < h {
                return true;
            }
            continue;
        };
        if t.terrain.is_water() && seen.insert((x, y)) {
            if seen.len() >= SEA {
                return true;
            }
            open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
    }
    false
}

/// Who a service building would reach, or what a house would enjoy here.
fn neighbourhood(m: &Mirror, kind: BuildingKind, at: TilePos) -> String {
    let def = kind.def();
    let here = center(at, def.size);
    let mine = || m.buildings.values().filter(|b| Some(b.owner) == m.my_civ);
    let within = |b: &BuildingView, r: f32| center(b.at, b.kind.def().size).dist(here) <= r;
    match kind {
        BuildingKind::House => {
            let mut have: Vec<Service> = mine()
                .filter(|b| within(b, b.kind.def().radius))
                .flat_map(|b| b.kind.def().services.iter().copied())
                .collect();
            have.sort();
            have.dedup();
            if have.is_empty() {
                say!("No services reach this spot yet")
            } else {
                say!(
                    "Within reach: {services}",
                    services = many(&have.iter().map(|s| s.word()).collect::<Vec<_>>())
                )
            }
        }
        BuildingKind::Windmill => {
            let n = mine()
                .filter(|b| b.kind == BuildingKind::Farm && within(b, def.radius))
                .count();
            say!("Farms in range: {n}", n)
        }
        _ if !def.services.is_empty() && def.radius < 200.0 => {
            let n = mine()
                .filter(|b| b.kind == BuildingKind::House && within(b, def.radius))
                .count();
            say!("Houses in range: {n}", n)
        }
        _ => String::new(),
    }
}

/// Could I afford it, and if not, what is missing?
fn lacking(m: &Mirror, cost: &[(Resource, f32)]) -> Option<String> {
    cost.iter()
        .find(|(r, a)| m.own.stock.get(r.index()).copied().unwrap_or(0.0) < *a)
        .map(|(r, _)| say!("Not enough: {goods}", goods = r.word()))
}

pub fn check(m: &Mirror, g: &Ground, kind: BuildingKind, at: TilePos) -> Verdict {
    let def = kind.def();
    let place = site(m, kind, at);
    let parts = [place.clone().unwrap_or_default(), neighbourhood(m, kind, at)];
    let detail = parts
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(". ");
    let own = m
        .buildings
        .values()
        .filter(|b| Some(b.owner) == m.my_civ && b.kind == kind)
        .count();
    let reason = if let Some(t) = def.tech.filter(|t| !m.own.known.contains(t)) {
        Some(say!("Needs: {what}", what = t.word()))
    } else if def.limit > 0 && own >= def.limit as usize {
        Some(say!("You have as many of these as you can"))
    } else if let Some(p) = footprint(at, def.size).find_map(|(x, y)| tile_problem(m, g, kind, x, y)) {
        Some(p)
    } else if let Err(e) = place {
        Some(e)
    } else {
        lacking(m, def.cost)
    };
    Verdict::new(reason, detail)
}

/// Whether road could be laid here, or why not.
pub fn road_problem(m: &Mirror, g: &Ground, at: TilePos) -> Option<String> {
    let Some(t) = m.tile(at) else {
        return Some(say!("Unexplored land"));
    };
    if t.owner.is_some() && t.owner != m.my_civ {
        Some(say!("Outside your borders"))
    } else if t.terrain == Terrain::DeepWater {
        Some(say!("The water is too deep for a bridge"))
    } else if g.building_on(at.x as i32, at.y as i32).is_some() {
        Some(say!("Another building is in the way"))
    } else if !t.feature.clearable() {
        Some(say!("A deposit is in the way"))
    } else {
        None
    }
}

/// Straight or L-shaped run of tiles, taking whichever corner is less obstructed.
pub fn run(from: TilePos, to: TilePos, blocked: impl Fn(TilePos) -> bool) -> Vec<TilePos> {
    let span = |a: u16, b: u16| -> Vec<u16> {
        if a <= b {
            (a..=b).collect()
        } else {
            (b..=a).rev().collect()
        }
    };
    let build = |across_first: bool| {
        let (xs, ys) = (span(from.x, to.x), span(from.y, to.y));
        let mut out: Vec<TilePos> = Vec::with_capacity(xs.len() + ys.len());
        if across_first {
            out.extend(xs.iter().map(|&x| TilePos::new(x, from.y)));
            out.extend(ys.iter().skip(1).map(|&y| TilePos::new(to.x, y)));
        } else {
            out.extend(ys.iter().map(|&y| TilePos::new(from.x, y)));
            out.extend(xs.iter().skip(1).map(|&x| TilePos::new(x, to.y)));
        }
        out
    };
    let wide = from.x.abs_diff(to.x) >= from.y.abs_diff(to.y);
    let (a, b) = (build(wide), build(!wide));
    let bad = |p: &[TilePos]| p.iter().filter(|t| blocked(**t)).count();
    if bad(&b) < bad(&a) { b } else { a }
}

fn price(cost: &[(Resource, f32)]) -> String {
    many(
        &cost
            .iter()
            .map(|(r, a)| say!("{n} {goods}", n = a.round() as i64, goods = r.inside()))
            .collect::<Vec<_>>(),
    )
}

/// Sums up a dragged line of road or wall.
pub fn line_verdict(m: &Mirror, g: &Ground, tiles: &[TilePos], wall: bool) -> Verdict {
    let mut cost: Vec<(Resource, f32)> = Vec::new();
    let (mut new, mut problem) = (0, None);
    for t in tiles {
        let here = m.tile(*t);
        let found = if wall {
            tile_problem(m, g, BuildingKind::Wall, t.x as i32, t.y as i32)
        } else {
            road_problem(m, g, *t)
        };
        if found.is_some() || (!wall && here.is_some_and(|t| t.road)) {
            problem = problem.or(found);
            continue;
        }
        new += 1;
        let wet = here.is_some_and(|t| t.terrain.is_water());
        let each = match (wall, wet) {
            (true, _) => BuildingKind::Wall.def().cost,
            (false, true) => BRIDGE_COST,
            (false, false) => ROAD_COST,
        };
        for (r, a) in each {
            match cost.iter_mut().find(|x| x.0 == *r) {
                Some(x) => x.1 += a,
                None => cost.push((*r, *a)),
            }
        }
    }
    let detail = if new > 0 {
        say!(new => "{n} tile: {cost}", "{n} tiles: {cost}", cost = price(&cost))
    } else {
        String::new()
    };
    let tech = BuildingKind::Wall
        .def()
        .tech
        .filter(|t| wall && !m.own.known.contains(t));
    let reason = if let Some(t) = tech {
        Some(say!("Needs: {what}", what = t.word()))
    } else if new == 0 {
        Some(problem.unwrap_or_else(|| say!("There is already a road here")))
    } else {
        lacking(m, &cost)
    };
    Verdict::new(reason, detail)
}

/// North-west tile of a footprint centred on `x, y` (art pixels).
pub fn snap(m: &Mirror, size: u32, x: f32, y: f32) -> TilePos {
    let fit = |v: f32, n: u16| {
        ((v / T - (size as f32 - 1.0) / 2.0).floor()).clamp(0.0, (n as f32 - size as f32).max(0.0)) as u16
    };
    TilePos::new(fit(x, m.map_w), fit(y, m.map_h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_are_connected_and_avoid_obstacles() {
        let (a, b) = (TilePos::new(3, 9), TilePos::new(8, 2));
        let wall = |p: TilePos| p.x == 3 && p.y == 5;
        let r = run(a, b, wall);
        assert_eq!((r[0], *r.last().unwrap(), r.len()), (a, b, 13));
        assert!(
            r.windows(2)
                .all(|w| w[0].x.abs_diff(w[1].x) + w[0].y.abs_diff(w[1].y) == 1)
        );
        assert!(!r.iter().any(|p| wall(*p)));
        assert_eq!(run(a, a, |_| false), vec![a]);
    }
}
