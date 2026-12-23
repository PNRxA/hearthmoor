//! Map overlays: what each tile is tinted with when the player asks a question of the land.

use super::{batch::Tint, comfort, ground::Ground, placement};
use crate::mirror::Mirror;
use hm_content::*;
use hm_protocol::*;
use std::collections::HashMap;

const BLUE: [u8; 4] = [0x62, 0xbc, 0xcf, 170];
const UNDECIDED: [u8; 4] = [0x4d, 0x50, 0x66, 150];

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Overlay {
    #[default]
    None,
    Fertility,
    Service(Service),
    Borders,
    Workers,
    Faith,
}

impl Overlay {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "" => Overlay::None,
            "fertility" => Overlay::Fertility,
            "borders" => Overlay::Borders,
            "workers" => Overlay::Workers,
            "faith" => Overlay::Faith,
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
        let [red, amber, green] = comfort::verdicts().map(|[r, g, b]| [r, g, b, 255]);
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
                ground.clear_overlay();
                for (c, r) in &givers {
                    ground.paint_tiles(within(*c, *r), BLUE);
                }
                for b in mine().filter(|b| b.kind == BuildingKind::House) {
                    let size = b.kind.def().size;
                    let (c, mark) = if served(placement::center(b.at, size)) {
                        (green, Tint::Good)
                    } else {
                        (red, Tint::Bad)
                    };
                    marks.insert(b.id, mark);
                    paint_mark(ground, b, c, mark);
                }
            }
            Overlay::Workers => {
                ground.clear_overlay();
                for b in mine().filter(|b| b.kind.def().workers > 0) {
                    let have = b.detail.as_ref().map_or(0, |d| d.workers as u32);
                    let (c, mark) = match have {
                        0 => (red, Tint::Bad),
                        n if n < b.kind.def().workers => (amber, Tint::Warn),
                        _ => (green, Tint::Good),
                    };
                    marks.insert(b.id, mark);
                    paint_mark(ground, b, c, mark);
                }
            }
            Overlay::Faith => paint_faith(m, ground),
            Overlay::None | Overlay::Borders => {}
        }
        marks
    }
}

/// The ground under a building. Where colour is not enough, only the good ones are filled: bad ones are a chequerboard and
/// the others striped.
fn paint_mark(ground: &mut Ground, b: &BuildingView, c: [u8; 4], mark: Tint) {
    let on = |x: i32, y: i32| match mark {
        Tint::Bad => (x + y) % 2 == 0,
        Tint::Warn => (y - b.at.y as i32) % 2 == 0,
        _ => true,
    };
    let tiles = placement::footprint(b.at, b.kind.def().size);
    ground.paint_tiles(tiles.filter(|(x, y)| !comfort::marks() || on(*x, *y)), c);
}

/// The land around each town in the colour of the faith it keeps.
fn paint_faith(m: &Mirror, ground: &mut Ground) {
    let towns: Vec<(CivId, Pos, Option<Faith>)> = (m.buildings.values())
        .filter(|b| b.kind == BuildingKind::TownCenter)
        .map(|b| (b.owner, placement::center(b.at, b.kind.def().size), b.faith))
        .collect();
    ground.paint_overlay(|p| {
        let owner = m.tile(p)?.owner?;
        let at = p.center();
        let near = (towns.iter().filter(|t| t.0 == owner)).min_by(|a, b| a.1.dist(at).total_cmp(&b.1.dist(at)))?;
        Some(match near.2 {
            Some(f) => {
                let [r, g, b] = match comfort::palette() {
                    comfort::Palette::Usual => crate::belief::color(f),
                    _ => crate::belief::safe_color(f),
                };
                let woven = !comfort::marks() || weave(f, p.x, p.y);
                [r, g, b, if woven { 215 } else { 90 }]
            }
            None => UNDECIDED,
        })
    });
}

/// Whether a tile is one of the strong ones in the pattern of a faith, for players who ask for more than colour.
fn weave(f: Faith, x: u16, y: u16) -> bool {
    match f {
        Faith::KeptFlame => true,
        Faith::LongRiver => !y.is_multiple_of(3),
        Faith::QuietOrchard => !(x.is_multiple_of(3) && y.is_multiple_of(3)),
        Faith::ManyDoors => !x.is_multiple_of(3),
        Faith::PatientStone => (x + y).is_multiple_of(2),
        Faith::WiderSky => !(x + y).is_multiple_of(4),
    }
}

/// Tiles whose middle is at most `r` tiles from `c`.
fn within(c: Pos, r: f32) -> impl Iterator<Item = (i32, i32)> {
    let span = move |v: f32| (v - r).floor() as i32..=(v + r).ceil() as i32;
    let near = move |x: i32, y: i32| c.dist(Pos::new(x as f32 + 0.5, y as f32 + 0.5)) <= r;
    span(c.y).flat_map(move |y| span(c.x).filter(move |x| near(*x, y)).map(move |x| (x, y)))
}

/// From barren red through gold to rich green. For the colour-blind from dark blue to light yellow, which also gets
/// steadily brighter.
fn fertility(t: Terrain) -> Option<[u8; 4]> {
    Some(match (t.fertility() * 100.0) as i32 {
        ..=0 => return None,
        n if comfort::palette() != comfort::Palette::Usual => match n {
            1..=30 => [0x12, 0x20, 0x52, 215],
            31..=50 => [0x3c, 0x4a, 0x6c, 210],
            51..=65 => [0x74, 0x75, 0x76, 205],
            66..=80 => [0xa8, 0x9c, 0x6e, 205],
            81..=110 => [0xdc, 0xc6, 0x58, 215],
            _ => [0xff, 0xee, 0x5a, 235],
        },
        1..=30 => [0xa3, 0x43, 0x40, 200],
        31..=50 => [0xbf, 0x5a, 0x35, 200],
        51..=65 => [0xe0, 0x8a, 0x3c, 200],
        66..=80 => [0xfb, 0xdf, 0x6b, 200],
        81..=110 => [0x98, 0xc7, 0x63, 210],
        _ => [0x2f, 0x9a, 0x55, 230],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_faiths_have_the_same_pattern() {
        let look = |f: &Faith| -> Vec<bool> { (0..144u16).map(|i| weave(*f, i % 12, i / 12)).collect() };
        for (i, f) in Faith::ALL.iter().enumerate() {
            assert!(look(f).contains(&true));
            assert!(Faith::ALL[..i].iter().all(|g| look(g) != look(f)));
        }
    }

    #[test]
    fn within_finds_every_tile_in_reach() {
        for (x, y, r) in [(10.5, 10.5, 0.0), (10.0, 11.0, 4.0), (2.5, 3.0, 7.5)] {
            let c = Pos::new(x, y);
            let mut found: Vec<_> = within(c, r).collect();
            let all = (-20..40).flat_map(|x| (-20..40).map(move |y| (x, y)));
            let mut want: Vec<_> = all
                .filter(|(x, y)| c.dist(Pos::new(*x as f32 + 0.5, *y as f32 + 0.5)) <= r)
                .collect();
            found.sort();
            want.sort();
            assert_eq!(found, want);
        }
    }
}
