//! What there is to hear where the camera is: the lie of the land, and busy places. The interface makes background sounds of it.

use crate::mirror::{Mirror, is_planned};
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use std::collections::BTreeMap;

/// Points to look at, across and down.
const GRID: (u32, u32) = (12, 9);

#[derive(Debug, Default, PartialEq)]
pub struct Earshot {
    /// Shares of the view, 0..=1. Woods count as woods whatever they grow on, and what is built over is no wilderness.
    pub water: f32,
    pub woods: f32,
    pub sand: f32,
    pub snow: f32,
    /// How near each kind of finished building in sight is: 1 around the middle of the view, 0 at its edge.
    pub places: BTreeMap<&'static str, f32>,
}

/// `area` is in tiles.
pub fn listen(m: &Mirror, area: Rect2) -> Earshot {
    let mut out = Earshot::default();
    if area.size.x <= 0.0 || area.size.y <= 0.0 {
        return out;
    }
    let (middle, half) = (area.center(), area.size / 2.0);
    let mut built = Vec::new();
    for b in m.buildings.values() {
        let size = b.kind.def().size as f32;
        let ground = Rect2::new(Vector2::new(b.at.x.into(), b.at.y.into()), Vector2::splat(size));
        if !ground.intersects(area) {
            continue;
        }
        built.push(ground);
        let c = ground.center();
        let seen = m.sight_at(TilePos::new(c.x as u16, c.y as u16)) == Sight::Visible;
        if !seen || is_planned(b.id) || matches!(b.state, BuildingState::Constructing(_)) {
            continue;
        }
        let off = (c - middle).abs() / half;
        let near = (2.0 * (1.0 - off.x.max(off.y))).clamp(0.0, 1.0);
        let known = out.places.entry(b.kind.id()).or_default();
        *known = known.max(near);
    }
    let one = 1.0 / (GRID.0 * GRID.1) as f32;
    for i in 0..GRID.0 * GRID.1 {
        let step = Vector2::new(
            ((i % GRID.0) as f32 + 0.5) / GRID.0 as f32,
            ((i / GRID.0) as f32 + 0.5) / GRID.1 as f32,
        );
        let p = area.position + area.size * step;
        if p.x < 0.0 || p.y < 0.0 {
            continue;
        }
        let Some(t) = m.tile(TilePos::new(p.x as u16, p.y as u16)) else {
            continue;
        };
        if t.terrain.is_water() || t.cover == Cover::Flood {
            out.water += one;
        } else if t.road || built.iter().any(|b| b.contains_point(p)) {
        } else if t.feature.is_tree() {
            out.woods += one;
        // Dry grassland is no desert: grass grows around most first towns.
        } else if t.terrain == Terrain::Sand {
            out.sand += one;
        } else if matches!(t.terrain, Terrain::Snow | Terrain::Tundra) {
            out.snow += one;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 24 by 18 tiles, and all of it in view: columns of water, palms on sand, sand and snow.
    fn land() -> (Mirror, Rect2) {
        let tile = |i: usize| {
            let (terrain, feature) = match i % 24 / 6 {
                0 => (Terrain::Water, Feature::Fish),
                1 => (Terrain::Sand, Feature::Palm),
                2 => (Terrain::Sand, Feature::None),
                _ => (Terrain::Tundra, Feature::None),
            };
            Some(Tile {
                terrain,
                feature,
                road: false,
                owner: None,
                cover: Cover::None,
            })
        };
        let m = Mirror {
            map_w: 24,
            map_h: 18,
            tiles: (0..24 * 18).map(tile).collect(),
            sight: vec![Sight::Visible; 24 * 18],
            ..Mirror::default()
        };
        (m, Rect2::new(Vector2::ZERO, Vector2::new(24.0, 18.0)))
    }

    fn put(m: &mut Mirror, id: u32, kind: BuildingKind, at: (u16, u16), state: BuildingState) {
        let b = BuildingView {
            id: BuildingId(id),
            kind,
            owner: CivId(0),
            at: TilePos::new(at.0, at.1),
            tier: 1,
            hp: 1.0,
            max_hp: 1.0,
            state,
            name: None,
            focus: None,
            faith: None,
            detail: None,
        };
        m.buildings.insert(b.id, b);
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn shares_of_the_view() {
        let (m, all) = land();
        let e = listen(&m, all);
        assert!(
            [e.water, e.woods, e.sand, e.snow].iter().all(|s| close(*s, 0.25)),
            "{e:?}"
        );
        assert!(e.places.is_empty());
        // Beyond the edge of the world there is nothing.
        let e = listen(&m, Rect2::new(Vector2::new(-24.0, 0.0), Vector2::new(72.0, 18.0)));
        assert!(close(e.water, 1.0 / 12.0) && close(e.snow, 1.0 / 12.0), "{e:?}");
        assert_eq!(listen(&m, Rect2::default()), Earshot::default());
        assert_eq!(listen(&Mirror::default(), all), Earshot::default());
    }

    #[test]
    fn floods_are_water_and_towns_are_no_wilderness() {
        let (mut m, all) = land();
        for t in m.tiles.iter_mut().flatten() {
            match t.terrain {
                Terrain::Sand if t.feature == Feature::None => t.cover = Cover::Flood,
                Terrain::Tundra => t.road = true,
                _ => {}
            }
        }
        let e = listen(&m, all);
        assert!(close(e.water, 0.5) && e.sand == 0.0 && e.snow == 0.0, "{e:?}");
    }

    #[test]
    fn busy_places_fade_towards_the_edge() {
        let (mut m, all) = land();
        put(&mut m, 1, BuildingKind::Market, (11, 8), BuildingState::Working);
        put(&mut m, 2, BuildingKind::Dock, (0, 8), BuildingState::Working);
        put(
            &mut m,
            3,
            BuildingKind::Shipyard,
            (11, 8),
            BuildingState::Constructing(0.5),
        );
        let e = listen(&m, all);
        assert_eq!(e.places["market"], 1.0);
        assert!(e.places["dock"] < 0.5, "{e:?}");
        assert!(!e.places.contains_key("shipyard"), "a building site is not busy yet");
        m.sight.fill(Sight::Explored);
        assert!(
            listen(&m, all).places.is_empty(),
            "nothing is heard from where nobody of ours is"
        );
    }
}
