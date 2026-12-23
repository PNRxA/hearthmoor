//! Why a map cannot be played, or not well, in plain words.

use crate::map::MapFile;
use hm_content::{Feature, PoiKind, Terrain};
use hm_protocol::TilePos;
use hm_words::{known, mark, num, say};

/// Town halls closer than this do not fit beside each other.
pub const APART: f32 = 22.0;
/// How far a town reaches for what it needs.
const REACH: f32 = 13.0;
/// The least land a realm can live on, in tiles.
const LAND: usize = 220;
/// A camp nearer than this is gone as soon as somebody settles.
const CAMP: f32 = 24.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Nobody can play on this map before it is put right. Otherwise it is only advice.
    pub fatal: bool,
    pub text: String,
    pub at: Option<TilePos>,
}

/// Lands by number for every tile, 0 for water and peaks, and the size of each land.
pub fn lands(m: &MapFile) -> (Vec<u32>, Vec<usize>) {
    parted(m, |t| t.move_cost().is_some())
}

/// The same for ground of any sort, like all that roads and bridges can cross.
fn parted(m: &MapFile, open: impl Fn(Terrain) -> bool) -> (Vec<u32>, Vec<usize>) {
    let mut of = vec![0u32; m.terrain.len()];
    let mut size = vec![0usize];
    let (w, h) = (usize::from(m.w), usize::from(m.h));
    let mut todo = Vec::new();
    for s in 0..of.len() {
        if of[s] != 0 || !open(m.terrain[s]) {
            continue;
        }
        let land = size.len() as u32;
        size.push(0);
        of[s] = land;
        todo.push(s);
        while let Some(i) = todo.pop() {
            size[land as usize] += 1;
            let (x, y) = (i % w, i / w);
            let near = [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ];
            for j in near.into_iter().flatten() {
                if of[j] == 0 && open(m.terrain[j]) {
                    of[j] = land;
                    todo.push(j);
                }
            }
        }
    }
    (of, size)
}

/// Whether a town hall can stand here: open, flat ground of three by three tiles, four tiles from the edge.
pub fn hall_fits(m: &MapFile, p: TilePos) -> bool {
    let (x, y) = (i32::from(p.x), i32::from(p.y));
    let inside = x >= 4 && y >= 4 && x + 5 <= i32::from(m.w) && y + 5 <= i32::from(m.h);
    inside
        && (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .all(|(x, y)| {
                m.has(x, y).is_some_and(|q| {
                    let i = m.idx(q);
                    m.terrain[i].buildable() && m.feature[i].clearable()
                })
            })
}

pub fn near(m: &MapFile, p: TilePos, r: f32, is: impl Fn(usize) -> bool) -> usize {
    let (x, y, k) = (i32::from(p.x), i32::from(p.y), r.ceil() as i32);
    (y - k..=y + k)
        .flat_map(|b| (x - k..=x + k).filter_map(move |a| m.has(a, b)))
        .filter(|q| q.center().dist(p.center()) <= r && is(m.idx(*q)))
        .count()
}

/// Everything there is to say about a map, what stops it first.
pub fn check(m: &MapFile) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut say = |fatal: bool, at: Option<TilePos>, text: String| out.push(Finding { fatal, text, at });
    if m.starts.is_empty() {
        let text = say!(
            "There is no starting place. Every realm needs one, so put down at least one, or better four or more."
        );
        say(true, None, text);
    } else if m.starts.len() < 3 {
        let n = m.starts.len();
        say(
            false,
            None,
            say!(
                "There are only {n} starting places. Further realms have to look for any patch of free land.",
                n
            ),
        );
    }
    let (land, size) = lands(m);
    for (k, p) in m.starts.iter().enumerate() {
        let n = k + 1;
        if !hall_fits(m, *p) {
            let text = say!(
                "Starting place {n} has no room for a town hall. It needs three by three tiles of open ground without water, peaks or deposits, and four tiles to the edge of the map.",
                n
            );
            say(true, Some(*p), text);
            continue;
        }
        let home = land[m.idx(*p)];
        if size[home as usize] < LAND {
            let text = say!(
                "Starting place {place} is cut off. Tiles of land that water or mountains leave it: {land}. A realm needs {most}.",
                place = n,
                land = size[home as usize],
                most = LAND
            );
            say(true, Some(*p), text);
            continue;
        }
        let close = |q: &TilePos| q.center().dist(p.center()) < APART;
        if let Some(o) = m.starts[..k].iter().position(close) {
            let text = say!(
                "Starting places {one} and {other} are too close to each other. There have to be {tiles} tiles between them.",
                one = o + 1,
                other = n,
                tiles = num(APART, 0)
            );
            say(true, Some(*p), text);
        }
        let grows = |f: &'static [Feature]| near(m, *p, REACH, |i| f.contains(&m.feature[i]));
        let fields = near(m, *p, REACH, |i| m.terrain[i].fertility() >= 0.7);
        let mut lacks = |short: bool, text: &str| {
            if short {
                say(false, Some(*p), known(text, &[("n", &n)]));
            }
        };
        lacks(
            grows(&[Feature::Forest, Feature::Pine, Feature::Palm]) < 14,
            mark!("There are hardly any woods near starting place {n}. Without wood nobody gets far."),
        );
        lacks(
            grows(&[Feature::StoneDeposit]) < 2,
            mark!("There is no stone near starting place {n}."),
        );
        lacks(
            fields < 40,
            mark!("There is little fertile ground near starting place {n}. Grassland and meadows feed a town best."),
        );
        lacks(
            grows(&[Feature::ClayDeposit]) < 2,
            mark!("There is no clay near starting place {n}."),
        );
        lacks(
            grows(&[Feature::OreDeposit]) < 2,
            mark!("There is no ore near starting place {n}."),
        );
    }
    // Roads cross the shallows as bridges.
    let (across, _) = parted(m, |t| t.move_cost().is_some() || t == Terrain::Water);
    let homes_on = |of: &[u32]| {
        let mut all: Vec<u32> = m.starts.iter().map(|p| of[m.idx(*p)]).filter(|l| *l != 0).collect();
        all.sort_unstable();
        all.dedup();
        all
    };
    let (homes, shores) = (homes_on(&land), homes_on(&across));
    if shores.len() > 1 {
        let text = say!(
            "The starting places lie on {lands} lands with deep water or peaks between them. Realms can only meet by ship, which takes them a while to learn.",
            lands = shores.len()
        );
        say(false, None, text);
    } else if homes.len() > 1 {
        let text = say!(
            "Shallow water parts the starting places. Realms can only meet on foot once somebody builds a road across it."
        );
        say(false, None, text);
    }
    for (kind, p) in &m.sites {
        let i = m.idx(*p);
        let name = kind.word();
        if m.terrain[i].move_cost().is_none() {
            let text = say!(
                "Nobody can reach this site, because it lies in water or on a peak: {name}.",
                name
            );
            say(true, Some(*p), text);
            continue;
        }
        let coast = near(m, *p, 1.0, |j| m.terrain[j].is_water() && !m.fresh[j]) > 0;
        if *kind == PoiKind::PirateCove && !coast {
            say(
                true,
                Some(*p),
                say!("A pirate cove has to lie on the coast of the sea."),
            );
            continue;
        }
        let camp = matches!(kind, PoiKind::RaiderCamp | PoiKind::PirateCove);
        let close = |r: f32| m.starts.iter().position(|s| s.center().dist(p.center()) < r);
        if let Some(s) = close(2.5).filter(|_| !camp) {
            let text = say!(
                "This site is in the way of the town hall of starting place {place}: {name}.",
                place = s + 1,
                name
            );
            say(true, Some(*p), text);
        } else if let Some(s) = close(CAMP).filter(|_| camp) {
            let text = say!(
                "This camp is close to starting place {place}. It disappears when somebody settles there: {name}.",
                place = s + 1,
                name
            );
            say(false, Some(*p), text);
        } else if !homes.is_empty() && !homes.contains(&land[i]) && *kind != PoiKind::PirateCove {
            let text = if shores.contains(&across[i]) {
                say!(
                    "This site can only be reached by ship, or by a road across the shallows: {name}.",
                    name
                )
            } else {
                say!("This site can only be reached by ship: {name}.", name)
            };
            say(false, Some(*p), text);
        }
    }
    for h in &m.herds {
        if m.terrain[m.idx(h.at)].move_cost().is_none() {
            let text = say!("This herd stands in water or on a peak: {name}.", name = h.kind.word());
            say(true, Some(h.at), text);
        }
    }
    if !m.terrain.contains(&Terrain::Grass) && !m.terrain.contains(&Terrain::Meadow) && !m.starts.is_empty() {
        say(
            false,
            None,
            say!("There is no grassland anywhere. It will be a hungry world."),
        );
    }
    out.sort_by_key(|f| !f.fatal);
    out
}

/// The first thing that has to be put right.
pub fn obstacle(m: &MapFile) -> Option<Finding> {
    check(m).into_iter().find(|f| f.fatal)
}
