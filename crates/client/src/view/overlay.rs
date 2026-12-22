//! Map overlays: what each tile is tinted with when the player asks a question of the land.

use super::{batch::Tint, ground::Ground, placement};
use crate::mirror::Mirror;
use hm_content::*;
use hm_protocol::*;
use std::collections::HashMap;

const RED: [u8; 4] = [0xdd, 0x4a, 0x3e, 255];
const AMBER: [u8; 4] = [0xf0, 0xb9, 0x3f, 255];
const GREEN: [u8; 4] = [0x4f, 0xd0, 0x6a, 255];
const BLUE: [u8; 4] = [0x62, 0xbc, 0xcf, 170];

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Overlay {
    #[default]
    None,
    Fertility,
    Service(Service),
    Borders,
    Workers,
}

impl Overlay {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "" => Overlay::None,
            "fertility" => Overlay::Fertility,
            "borders" => Overlay::Borders,
            "workers" => Overlay::Workers,
            _ => Overlay::Service(Service::from_id(name.strip_prefix("service:")?)?),
        })
    }

    /// Whether this overlay colours tiles by itself. Borders are drawn from the tile owners instead.
    pub fn paints(self) -> bool {
        !matches!(self, Overlay::None | Overlay::Borders)
    }

    /// Tints the ground, and returns the buildings to outline.
    pub fn paint(self, m: &Mirror, ground: &mut Ground) -> HashMap<BuildingId, Tint> {
        let mut marks = HashMap::new();
        let mine = || m.buildings.values().filter(|b| Some(b.owner) == m.my_civ);
        match self {
            Overlay::Fertility => ground.paint_overlay(|p| fertility(m.tile(p)?.terrain)),
            Overlay::Service(s) => {
                let idle = |b: &BuildingView| {
                    matches!(
                        b.state,
                        BuildingState::Constructing(_) | BuildingState::Paused | BuildingState::NoWorkers
                    )
                };
                let givers: Vec<(Pos, f32)> = mine()
                    .filter(|b| b.kind.def().services.contains(&s) && !idle(b))
                    .map(|b| (placement::center(b.at, b.kind.def().size), b.kind.def().radius))
                    .collect();
                let served = |p: Pos| givers.iter().any(|(c, r)| c.dist(p) <= *r);
                let mut homes = HashMap::new();
                for b in mine().filter(|b| b.kind == BuildingKind::House) {
                    let size = b.kind.def().size;
                    let (c, mark) = if served(placement::center(b.at, size)) {
                        (GREEN, Tint::Good)
                    } else {
                        (RED, Tint::Bad)
                    };
                    marks.insert(b.id, mark);
                    homes.extend(placement::footprint(b.at, size).map(|t| (t, c)));
                }
                ground.paint_overlay(|p| {
                    let home = homes.get(&(p.x as i32, p.y as i32)).copied();
                    home.or_else(|| served(p.center()).then_some(BLUE))
                });
            }
            Overlay::Workers => {
                let mut spots = HashMap::new();
                for b in mine().filter(|b| b.kind.def().workers > 0) {
                    let have = b.detail.as_ref().map_or(0, |d| d.workers as u32);
                    let (c, mark) = match have {
                        0 => (RED, Tint::Bad),
                        n if n < b.kind.def().workers => (AMBER, Tint::Warn),
                        _ => (GREEN, Tint::Good),
                    };
                    marks.insert(b.id, mark);
                    spots.extend(placement::footprint(b.at, b.kind.def().size).map(|t| (t, c)));
                }
                ground.paint_overlay(|p| spots.get(&(p.x as i32, p.y as i32)).copied());
            }
            Overlay::None | Overlay::Borders => {}
        }
        marks
    }
}

/// From barren red through gold to rich green.
fn fertility(t: Terrain) -> Option<[u8; 4]> {
    Some(match (t.fertility() * 100.0) as i32 {
        ..=0 => return None,
        1..=30 => [0xa3, 0x43, 0x40, 200],
        31..=50 => [0xbf, 0x5a, 0x35, 200],
        51..=65 => [0xe0, 0x8a, 0x3c, 200],
        66..=80 => [0xfb, 0xdf, 0x6b, 200],
        81..=110 => [0x98, 0xc7, 0x63, 210],
        _ => [0x2f, 0x9a, 0x55, 230],
    })
}
