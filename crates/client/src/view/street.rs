//! The people in the streets. Every one of them is somebody the server knows: they come out of the house they live in, go
//! to the place where they work, to the well, the market or the tavern, and home again. Who lives and works where is asked
//! for as places come into view. Those who are away or gone are not in the answer, and so not in the street.

use super::{
    art::{Dir, Facings, Sprite},
    batch::{Quad, Tint, flag},
    scene::{Ctx, Layers, T, tile_px},
    stage::Quality,
    util::{hash, hashf, ramp, smooth},
};
use crate::mirror::Mirror;
use godot::builtin::{Rect2, Vector2};
use hm_content::*;
use hm_protocol::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

const MAX_WALKERS: usize = 170;
/// Path searches per frame, and tiles looked at in each.
const SEARCHES: usize = 2;
const SEARCH_TILES: usize = 1100;
/// Nobody goes further than this on foot, in tiles.
const FAR: u16 = 26;
/// Seconds between two rounds of questions, and until an answer is asked for again.
const ASK_EVERY: f32 = 0.7;
const STALE: f32 = 7.0;
/// Those younger stay indoors.
const WALKING_AGE: u8 = 4;

struct Walker {
    who: PasserBy,
    home: BuildingId,
    path: Vec<Vector2>,
    leg: usize,
    pos: Vector2,
    dir: Dir,
    left: bool,
    speed: f32,
    phase: f32,
    /// Seconds left indoors before walking again.
    inside: f32,
    /// Errands left, counting the way home.
    trips: u8,
    age: f32,
}

/// Somebody who was drawn, for the mouse to find.
struct Spot {
    id: PersonId,
    at: Vector2,
    /// The building they are putting up. Whoever points at that means the building.
    site: Option<BuildingId>,
}

#[derive(Default)]
pub struct Street {
    walkers: Vec<Walker>,
    spots: Vec<Spot>,
    /// When each place was last asked about.
    asked: HashMap<BuildingId, f32>,
    ask_wait: f32,
    clock: f32,
    salt: i32,
}

/// Graves and statues.
#[derive(Clone, Default)]
pub struct StoneArt {
    grave: Vec<Option<Sprite>>,
    statue: Vec<Option<Sprite>>,
}

impl StoneArt {
    pub fn load(get: &dyn Fn(&str) -> Option<Sprite>) -> Self {
        Self {
            grave: (0..3).map(|n| get(&format!("fx/grave/{n}"))).collect(),
            statue: (0..2).map(|n| get(&format!("fx/statue/{n}"))).collect(),
        }
    }
}

/// Which way to face when moving by `d`, and whether to mirror.
pub fn heading(d: Vector2) -> (Dir, bool) {
    if d.x.abs() > d.y.abs() * 0.9 {
        (Dir::East, d.x < 0.0)
    } else if d.y < 0.0 {
        (Dir::North, false)
    } else {
        (Dir::South, false)
    }
}

pub fn draw_person(c: &Ctx, l: &mut Layers, looks: &Facings, at: Vector2, face: (Dir, bool), t: f32, alpha: f32) {
    let (dir, left) = face;
    let (x, y) = (c.cam.snap(at.x), c.cam.snap(at.y));
    l.flat.push(
        Quad::new(c.art.shapes.shadow[0], x, y)
            .flags(flag::SOLID)
            .tint(Tint::Shadow)
            .alpha(alpha),
    );
    let q = Quad::new(looks[dir as usize].at(t), x, y)
        .flip(left && dir == Dir::East)
        .alpha(alpha);
    l.sorted.push_at(at.y, q);
}

/// The figure somebody is drawn as.
fn figure(c: &Ctx, p: &PasserBy) -> usize {
    let look = LOOKS[usize::from(p.look) % LOOKS.len()];
    usize::from(look.figures[stage(u32::from(p.age))]) % c.art.villager.len()
}

/// Tile a person steps out onto: in front of the building if possible.
fn door(c: &Ctx, b: &BuildingView) -> Option<TilePos> {
    let (x, y, s) = (b.at.x as i32, b.at.y as i32, b.kind.def().size as i32);
    let spots = [
        (x + s / 2, y + s),
        (x, y + s),
        (x - 1, y + s - 1),
        (x + s, y + s - 1),
        (x + s / 2, y - 1),
    ];
    spots
        .into_iter()
        .find(|&(x, y)| walk_cost(c, x, y).is_some())
        .map(|(x, y)| TilePos::new(x as u16, y as u16))
}

fn walk_cost(c: &Ctx, x: i32, y: i32) -> Option<u32> {
    if x < 0 || y < 0 || x >= c.m.map_w as i32 || y >= c.m.map_h as i32 {
        return None;
    }
    let t = c.m.tile(TilePos::new(x as u16, y as u16))?;
    if let Some(id) = c.ground.building_on(x, y) {
        return c
            .m
            .buildings
            .get(&id)
            .filter(|b| b.kind == BuildingKind::Gate)
            .map(|_| 10);
    }
    if t.road {
        return Some(10);
    }
    t.terrain.move_cost()?;
    Some(if t.feature == Feature::None { 26 } else { 70 })
}

fn find_path(c: &Ctx, from: TilePos, to: TilePos) -> Option<Vec<TilePos>> {
    let guess = |p: TilePos| (p.x.abs_diff(to.x) as u32 + p.y.abs_diff(to.y) as u32) * 10;
    let mut open = BinaryHeap::from([Reverse((guess(from), 0u32, from))]);
    let mut seen: HashMap<TilePos, (u32, TilePos)> = HashMap::from([(from, (0, from))]);
    let mut looked = 0;
    while let Some(Reverse((_, cost, p))) = open.pop() {
        if p == to {
            let mut path = vec![p];
            let mut at = p;
            while at != from {
                at = seen[&at].1;
                path.push(at);
            }
            path.reverse();
            return Some(path);
        }
        if cost > seen[&p].0 {
            continue;
        }
        looked += 1;
        if looked > SEARCH_TILES {
            return None;
        }
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let (x, y) = (p.x as i32 + dx, p.y as i32 + dy);
            let Some(step) = walk_cost(c, x, y) else { continue };
            let q = TilePos::new(x as u16, y as u16);
            let total = cost + step;
            if seen.get(&q).is_none_or(|s| total < s.0) {
                seen.insert(q, (total, p));
                open.push(Reverse((total + guess(q), total, q)));
            }
        }
    }
    None
}

fn is_home(k: BuildingKind) -> bool {
    matches!(k, BuildingKind::House | BuildingKind::TownCenter)
}

/// Whether somebody could be going there in their own time.
fn draws(k: BuildingKind) -> bool {
    !k.def().services.is_empty() || k.is_wonder()
}

impl Street {
    fn rand(&mut self) -> f32 {
        self.salt = self.salt.wrapping_add(1);
        hashf(self.salt, 7, 90)
    }

    /// Notes which of the places in view nobody has told us about lately. The answers end up in the mirror.
    fn ask(&mut self, c: &Ctx, near: &[&BuildingView]) -> Vec<BuildingId> {
        self.ask_wait -= c.dt;
        if self.ask_wait > 0.0 {
            return Vec::new();
        }
        self.ask_wait = ASK_EVERY;
        let now = self.clock;
        let mut old: Vec<(f32, BuildingId)> = (near.iter())
            .filter(|b| is_home(b.kind) || c.mine(b.owner))
            .filter(|b| {
                is_home(b.kind) || b.kind.def().workers > 0 || matches!(b.state, BuildingState::Constructing(_))
            })
            .map(|b| (self.asked.get(&b.id).copied().unwrap_or(-1e6), b.id))
            .filter(|a| now - a.0 > STALE)
            .collect();
        old.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        old.truncate(MAX_PLACES);
        for (_, id) in &old {
            self.asked.insert(*id, now);
        }
        if self.asked.len() > 600 {
            self.asked.retain(|_, t| now - *t < 60.0);
        }
        old.into_iter().map(|a| a.1).collect()
    }

    /// Moves everybody along, and returns the places somebody should ask the server about.
    pub fn update(&mut self, c: &Ctx, dt: f32) -> Vec<BuildingId> {
        self.clock += c.dt;
        if c.quality == Quality::Low {
            self.walkers.clear();
            self.spots.clear();
            return Vec::new();
        }
        let near = c.view.grow(6.0 * T);
        let seen: Vec<&BuildingView> = (c.m.buildings.values())
            .filter(|b| near.contains_point(tile_px(b.at)) && c.m.sight_at(b.at) == Sight::Visible)
            .filter(|b| !matches!(b.kind, BuildingKind::Wall | BuildingKind::Gate))
            .collect();
        let asks = self.ask(c, &seen);
        let lives = |id: BuildingId, who: PersonId| {
            // Until we hear otherwise.
            c.m.casts.get(&id).is_none_or(|p| p.iter().any(|p| p.id == who))
        };
        self.walkers
            .retain(|w| w.trips > 0 && near.contains_point(w.pos) && (w.age < 1.0 || lives(w.home, w.who.id)));

        let done: Vec<&BuildingView> = (seen.iter().copied())
            .filter(|b| !matches!(b.state, BuildingState::Constructing(_)))
            .collect();
        let homes: Vec<&BuildingView> = (done.iter().copied())
            .filter(|b| is_home(b.kind) && c.m.casts.get(&b.id).is_some_and(|p| !p.is_empty()))
            .collect();
        // Streets empty after dark and in foul weather, but never entirely.
        let folk: f32 = homes.iter().map(|b| c.m.casts[&b.id].len() as f32 * 0.4).sum();
        let mood = (1.0 - 0.85 * c.sky.night) * (1.0 - 0.45 * c.sky.rain.max(c.sky.snowfall * 0.5));
        let want = ((folk * mood) as usize).min(if c.quality == Quality::High {
            MAX_WALKERS
        } else {
            MAX_WALKERS / 3
        });
        for _ in 0..SEARCHES {
            if homes.is_empty() || self.walkers.len() >= want {
                break;
            }
            self.send_out(c, &homes, &done);
        }
        self.walk(dt);
        asks
    }

    /// Finds somebody at home something to do.
    fn send_out(&mut self, c: &Ctx, homes: &[&BuildingView], places: &[&BuildingView]) {
        let home = homes[(self.rand() * homes.len() as f32) as usize % homes.len()];
        let cast = &c.m.casts[&home.id];
        let who = &cast[(self.rand() * cast.len() as f32) as usize % cast.len()];
        if who.age < WALKING_AGE || self.walkers.iter().any(|w| w.who.id == who.id) {
            return;
        }
        let hour = c.sky.time_of_day;
        let evening = !(0.24..0.66).contains(&hour);
        // Work by day, company in the evening.
        let work = who.work.and_then(|w| c.m.buildings.get(&w));
        let to_work = work.is_some() && self.rand() < if evening { 0.35 } else { 0.7 };
        let goal = match work.filter(|_| to_work) {
            Some(b) => b,
            None => {
                let fits: Vec<&&BuildingView> = places
                    .iter()
                    .filter(|b| b.owner == home.owner && b.id != home.id && !is_home(b.kind))
                    .filter(|b| draws(b.kind) || !c.mine(home.owner))
                    .collect();
                // Or somebody has a birthday next door.
                let visit = self.rand() < 0.12 || fits.is_empty();
                if visit {
                    homes[(self.rand() * homes.len() as f32) as usize % homes.len()]
                } else {
                    fits[(self.rand() * fits.len() as f32) as usize % fits.len()]
                }
            }
        };
        let far = home.at.x.abs_diff(goal.at.x) + home.at.y.abs_diff(goal.at.y);
        if goal.id == home.id || goal.owner != home.owner || far > FAR {
            return;
        }
        let (Some(a), Some(b)) = (door(c, home), door(c, goal)) else {
            return;
        };
        let Some(path) = find_path(c, a, b) else { return };
        // Keep to one side of the road, not all to the same line.
        let lane = Vector2::new(self.rand() - 0.5, self.rand() - 0.5) * 7.0;
        let mut path: Vec<Vector2> = path.iter().map(|p| tile_px(*p) + Vector2::ONE * 8.0 + lane).collect();
        // By evening those at work are on their way back.
        let back = to_work && evening;
        if back {
            path.reverse();
        }
        let pace = match who.age {
            0..15 => 16.0,
            60.. => 9.0,
            _ => 13.0,
        };
        let mut w = Walker {
            who: who.clone(),
            home: home.id,
            pos: path[0],
            leg: 0,
            path,
            dir: Dir::South,
            left: false,
            speed: pace + self.rand() * 6.0,
            phase: self.rand() * 5.0,
            inside: 0.0,
            trips: if back { 1 } else { 2 },
            age: 0.0,
        };
        if c.t < 3.0 && w.path.len() > 2 {
            // The town is already awake when the curtain rises.
            w.leg = (self.rand() * (w.path.len() - 1) as f32) as usize;
            w.pos = w.path[w.leg];
            w.age = 1.0;
        }
        self.walkers.push(w);
    }

    fn walk(&mut self, dt: f32) {
        for w in &mut self.walkers {
            w.age += dt;
            if w.inside > 0.0 {
                w.inside -= dt;
                if w.inside <= 0.0 {
                    w.path.reverse();
                    w.leg = 0;
                    w.age = 1.0;
                }
                continue;
            }
            let Some(&goal) = w.path.get(w.leg + 1) else {
                w.trips -= 1;
                w.inside = 4.0 + w.phase * 3.0;
                continue;
            };
            let off = goal - w.pos;
            let step = w.speed * dt;
            if off.length() <= step {
                w.pos = goal;
                w.leg += 1;
            } else {
                w.pos += off.normalized_or_zero() * step;
                (w.dir, w.left) = heading(off);
            }
        }
    }

    pub fn draw(&mut self, c: &Ctx, l: &mut Layers) {
        self.spots.clear();
        stones(c, l);
        for w in &self.walkers {
            if w.inside > 0.0 || c.m.sight_at(Pos::new(w.pos.x / T, w.pos.y / T).tile()) != Sight::Visible {
                continue;
            }
            // Step in and out of doorways rather than blinking.
            let left = (w.path.len() - 1 - w.leg.min(w.path.len() - 1)) as f32;
            let alpha = ramp(0.0, 0.4, w.age).min(if left == 0.0 { 0.0 } else { 1.0 });
            let looks = &c.art.villager[figure(c, &w.who)][0];
            draw_person(c, l, looks, w.pos, (w.dir, w.left), c.t + w.phase, alpha);
            if alpha > 0.5 {
                note(c, l, &mut self.spots, &w.who, w.pos, None);
            }
        }
        if c.quality > Quality::Low {
            let out: HashSet<PersonId> = self.walkers.iter().map(|w| w.who.id).collect();
            toil(c, l, &out, &mut self.spots);
        }
    }

    /// Whoever stands under the pointer. `reach` makes everybody a little larger. `over` is the building at that point
    /// with its ground line: nobody is found behind it.
    pub fn pick(&self, p: Vector2, reach: f32, over: Option<(BuildingId, f32)>) -> Option<PersonId> {
        let near = |s: &&Spot| {
            let d = p - s.at;
            over.is_none_or(|(b, depth)| s.site != Some(b) && s.at.y >= depth)
                && d.x.abs() <= 5.0 + reach
                && d.y <= 2.0 + reach
                && d.y >= -16.0 - reach
        };
        (self.spots.iter().filter(near))
            .min_by(|a, b| (p - a.at).length().total_cmp(&(p - b.at).length()))
            .map(|s| s.id)
    }

    /// Where somebody is on the map, if they are outside and in view.
    pub fn find(&self, id: PersonId) -> Option<Vector2> {
        self.spots.iter().find(|s| s.id == id).map(|s| s.at)
    }
}

/// Remembers where somebody was drawn, and rings those the player is looking at.
fn note(c: &Ctx, l: &mut Layers, spots: &mut Vec<Spot>, who: &PasserBy, at: Vector2, site: Option<BuildingId>) {
    let chosen = c.person == Some(who.id);
    if chosen || c.hovered_person == Some(who.id) {
        let ring = c.art.fx.ring[0].at(c.wall);
        let q = Quad::new(ring, c.cam.snap(at.x), c.cam.snap(at.y));
        let q = q.tint(if chosen { Tint::Select } else { Tint::White });
        l.flat.push(q.flags(flag::UNLIT));
    }
    spots.push(Spot { id: who.id, at, site });
}

/// People at work around their buildings: those who really work there, as long as they are not on the road. Foreign
/// realms do not say who is who, so there it is just somebody.
fn toil(c: &Ctx, l: &mut Layers, out: &HashSet<PersonId>, spots: &mut Vec<Spot>) {
    let near = c.view.grow(3.0 * T);
    if c.sky.night >= 0.6 {
        return;
    }
    let strangers = [4, 10, 15].map(|look| PasserBy {
        id: PersonId(0),
        name: String::new(),
        look,
        age: 30,
        work: None,
        home: None,
    });
    for b in c.m.buildings.values() {
        let at = tile_px(b.at);
        if !near.contains_point(at) || c.m.sight_at(b.at) != Sight::Visible {
            continue;
        }
        let building = matches!(b.state, BuildingState::Constructing(p) if p > 0.01) && b.kind != BuildingKind::Wall;
        let busy = b.state == BuildingState::Working;
        if !building && !busy {
            continue;
        }
        let size = b.kind.def().size as f32 * T;
        let seed = hash(b.at.x as i32, b.at.y as i32, 100) as i32 & 0xffff;
        let most = match b.kind {
            _ if building => {
                if size > 40.0 {
                    3
                } else {
                    2
                }
            }
            BuildingKind::Farm => 4,
            _ => 2,
        };
        let crew: Vec<&PasserBy> = if c.mine(b.owner) {
            let cast = c.m.casts.get(&b.id).into_iter().flatten();
            cast.filter(|p| !out.contains(&p.id)).take(most).collect()
        } else {
            strangers.iter().take(most).collect()
        };
        for (i, who) in crew.iter().enumerate() {
            let k = i as i32;
            let looks = &c.art.villager[figure(c, who)];
            let mut stand = |p: Vector2, face: (Dir, bool), work: bool, t: f32| {
                draw_person(c, l, &looks[usize::from(work)], p, face, t, 1.0);
                if who.id.0 > 0 {
                    note(c, l, spots, who, p, building.then_some(b.id));
                }
            };
            let beat = c.t + i as f32 * 0.37;
            if building {
                let x = at.x + size * (i as f32 + 0.5) / crew.len() as f32;
                stand(Vector2::new(x, at.y + size + 3.0), (Dir::North, false), true, beat);
                continue;
            }
            if b.kind == BuildingKind::Farm {
                if c.sky.season == Season::Winter {
                    continue;
                }
                // Work along a furrow, then move to the next.
                let t = c.t / 9.0 + hashf(seed, k, 102) * 8.0;
                let (leg, f) = (t.floor() as i32, t.fract());
                let spot = |n: i32| {
                    Vector2::new(
                        7.0 + hashf(seed + k, n, 103) * (size - 14.0),
                        12.0 + hashf(seed + k, n, 104) * (size - 16.0),
                    )
                };
                let (from, to) = (spot(leg), spot(leg + 1));
                if f < 0.72 {
                    stand(at + from, (Dir::East, hash(seed, leg, 105) & 1 == 0), true, beat);
                } else {
                    let p = at + from.lerp(to, smooth((f - 0.72) / 0.28));
                    stand(p, heading(to - from), false, c.t);
                }
                continue;
            }
            if let Some(p) = outdoors(c, b, seed + k * 13) {
                stand(tile_px(p) + Vector2::new(1.0, 16.0), (Dir::East, false), true, beat);
            }
        }
    }
}

/// A tree, a rock or a bush near a workplace that lives off them. Another one every now and then.
fn outdoors(c: &Ctx, b: &BuildingView, seed: i32) -> Option<TilePos> {
    let Site::Near { features, radius, .. } = b.kind.def().site else {
        return None;
    };
    let r = radius as i32;
    // The surroundings in a scrambled but fixed order.
    (0..40).find_map(|k| {
        let h = hash(seed, k + (c.t / 23.0) as i32 * 40, 106);
        let dx = (h % (2 * r + 1) as u32) as i32 - r;
        let dy = (h / 97 % (2 * r + 1) as u32) as i32 - r;
        let (x, y) = (b.at.x as i32 + dx, b.at.y as i32 + dy);
        if x < 1 || y < 1 {
            return None;
        }
        let p = TilePos::new(x as u16, y as u16);
        c.m.tile(p).is_some_and(|t| features.contains(&t.feature)).then_some(p)
    })
}

/// Those a realm remembers, where it has put up something for them.
fn stones(c: &Ctx, l: &mut Layers) {
    let art = &c.art.fx.stones;
    let near = c.view.grow(2.0 * T);
    for s in &c.m.folk.stones {
        let at = foot(s);
        if !near.contains_point(at)
            || c.m.sight_at(s.at) == Sight::Unknown
            || c.ground.building_on(s.at.x.into(), s.at.y.into()).is_some()
        {
            continue;
        }
        if let Some(sprite) = art.of(s) {
            l.sorted.push_at(at.y, Quad::new(sprite, at.x, at.y));
        }
    }
}

/// Where a stone touches the ground.
fn foot(s: &StoneView) -> Vector2 {
    tile_px(s.at) + Vector2::new(8.0, 13.0)
}

impl StoneArt {
    fn of(&self, s: &StoneView) -> Option<Sprite> {
        let list = if s.statue { &self.statue } else { &self.grave };
        let n = if s.statue {
            usize::from(!LOOKS[usize::from(s.look) % LOOKS.len()].woman)
        } else {
            s.id.0 as usize % 3
        };
        list.get(n).copied().flatten()
    }
}

/// The tile of the stone whose picture is under the pointer. Statues reach far over the tiles behind them. `depth` is
/// the ground line of a building at the same point.
pub fn stone_under(m: &Mirror, art: &StoneArt, p: Vector2, depth: Option<f32>) -> Option<TilePos> {
    let hit = |s: &&StoneView| {
        let at = foot(s);
        let shown = art.of(s).is_some_and(|a| {
            let corner = at - Vector2::new(a.ox.into(), a.oy.into());
            Rect2::new(corner, Vector2::new(a.w.into(), a.h.into())).contains_point(p)
        });
        shown && depth.is_none_or(|d| at.y >= d) && m.sight_at(s.at) != Sight::Unknown
    };
    let front = |a: &&StoneView, b: &&StoneView| foot(a).y.total_cmp(&foot(b).y);
    m.folk.stones.iter().filter(hit).max_by(front).map(|s| s.at)
}

/// What somebody is called, if we have been told who lives or works here.
pub fn name_of(m: &Mirror, id: PersonId) -> Option<&str> {
    let mut all = m.casts.values().flatten();
    all.find(|p| p.id == id).map(|p| p.name.as_str())
}

/// The stone on a tile, if there is one.
pub fn stone_at(m: &Mirror, at: TilePos) -> Option<&StoneView> {
    m.folk.stones.iter().find(|s| s.at == at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_one_under_the_pointer_is_meant() {
        let spot = |id, x, y| Spot {
            id: PersonId(id),
            at: Vector2::new(x, y),
            site: None,
        };
        let s = Street {
            spots: vec![spot(1, 100.0, 100.0), spot(2, 107.0, 101.0)],
            ..Street::default()
        };
        // Feet are at the spot, the head is above it.
        assert_eq!(s.pick(Vector2::new(100.0, 90.0), 0.0, None), Some(PersonId(1)));
        assert_eq!(s.pick(Vector2::new(106.0, 95.0), 0.0, None), Some(PersonId(2)));
        assert_eq!(s.pick(Vector2::new(100.0, 110.0), 0.0, None), None);
        assert_eq!(s.pick(Vector2::new(100.0, 78.0), 0.0, None), None);
        // A gamepad reaches further.
        assert_eq!(s.pick(Vector2::new(93.0, 100.0), 5.0, None), Some(PersonId(1)));
        assert_eq!(s.find(PersonId(2)), Some(Vector2::new(107.0, 101.0)));
        assert_eq!(s.find(PersonId(3)), None);
    }

    #[test]
    fn a_site_is_not_its_builders_and_walls_hide_people() {
        let spot = |id, y, site| Spot {
            id: PersonId(id),
            at: Vector2::new(100.0, y),
            site,
        };
        let s = Street {
            spots: vec![spot(1, 119.0, Some(BuildingId(5)))],
            ..Street::default()
        };
        // A tower of one tile, from 100 to 116, with its builder in front.
        let p = Vector2::new(100.0, 108.0);
        for reach in [0.0, 5.0] {
            assert_eq!(s.pick(p, reach, Some((BuildingId(5), 115.0))), None);
            assert_eq!(s.pick(p, reach, None), Some(PersonId(1)));
            assert_eq!(
                s.pick(p, reach, Some((BuildingId(6), 115.0))),
                Some(PersonId(1)),
                "walks past another"
            );
            assert_eq!(s.pick(p, reach, Some((BuildingId(6), 131.0))), None, "behind a roof");
        }
        assert_eq!(s.pick(Vector2::new(100.0, 118.0), 0.0, None), Some(PersonId(1)));
    }

    #[test]
    fn all_of_a_statue_answers() {
        let mut m = Mirror {
            map_w: 20,
            map_h: 20,
            ..Mirror::default()
        };
        m.sight = vec![Sight::Visible; 400];
        let at = TilePos::new(5, 5);
        m.folk.stones.push(StoneView {
            id: PersonId(3),
            at,
            statue: true,
            name: "Agnes Marsh".into(),
            look: 1,
            title: String::new(),
            words: String::new(),
            age: 50,
            tick: 0,
            ours: true,
        });
        let tall = Sprite {
            w: 18,
            h: 38,
            ox: 9,
            oy: 36,
            ..Sprite::default()
        };
        let art = StoneArt {
            statue: vec![Some(tall); 2],
            ..StoneArt::default()
        };
        let foot = tile_px(at) + Vector2::new(8.0, 13.0);
        for up in [0.0, 12.0, 24.0, 35.0] {
            let p = foot - Vector2::new(0.0, up);
            assert_eq!(stone_under(&m, &art, p, None), Some(at), "{up} up");
            assert_eq!(stone_under(&m, &art, p, Some(foot.y + 4.0)), None, "behind a house");
        }
        assert_eq!(stone_under(&m, &art, foot - Vector2::new(0.0, 40.0), None), None);
    }

    #[test]
    fn everybody_has_a_name_and_every_stone_a_place() {
        let mut m = Mirror::default();
        let who = PasserBy {
            id: PersonId(7),
            name: "Agnes Marsh".into(),
            look: 1,
            age: 30,
            work: None,
            home: Some(BuildingId(1)),
        };
        m.casts.insert(BuildingId(1), vec![who]);
        assert_eq!(name_of(&m, PersonId(7)), Some("Agnes Marsh"));
        assert_eq!(name_of(&m, PersonId(8)), None);
        assert!(stone_at(&m, TilePos::new(1, 1)).is_none());
    }
}
