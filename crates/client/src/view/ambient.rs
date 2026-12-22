//! Life the server knows nothing about: townsfolk on errands, field hands, livestock and wildlife.

use super::{
    art::{Animal, Dir, Facings},
    batch::{Quad, Tint, flag},
    scene::{Ctx, Layers, T, tile_px},
    stage::Quality,
    util::{hash, hashf, lerp, ramp, smooth},
};
use godot::builtin::Vector2;
use hm_content::*;
use hm_protocol::*;
use std::{cmp::Reverse, collections::BinaryHeap, collections::HashMap};

const MAX_WALKERS: usize = 170;
/// Path searches per frame, and tiles looked at in each.
const SEARCHES: usize = 2;
const SEARCH_TILES: usize = 900;

struct Walker {
    path: Vec<Vector2>,
    leg: usize,
    pos: Vector2,
    dir: Dir,
    left: bool,
    variant: usize,
    speed: f32,
    phase: f32,
    /// Seconds left indoors before walking again.
    inside: f32,
    /// Errands left, counting the way home.
    trips: u8,
    age: f32,
}

struct Flock {
    pos: Vector2,
    vel: Vector2,
    n: usize,
}

#[derive(Default)]
pub struct Ambient {
    walkers: Vec<Walker>,
    flock: Option<Flock>,
    next_flock: f32,
    salt: i32,
}

/// Which way to face when moving by `d`, and whether to mirror.
fn heading(d: Vector2) -> (Dir, bool) {
    if d.x.abs() > d.y.abs() * 0.9 {
        (Dir::East, d.x < 0.0)
    } else if d.y < 0.0 {
        (Dir::North, false)
    } else {
        (Dir::South, false)
    }
}

/// An aimless stroll around a point: `(offset, movement)`, with no state to keep.
fn wander(seed: i32, t: f32, reach: Vector2, period: f32) -> (Vector2, Option<Vector2>) {
    let t = t / period + hashf(seed, 0, 81) * 10.0;
    let (leg, f) = (t.floor() as i32, t.fract());
    let stop = |i: i32| Vector2::new(hashf(seed, i, 82) * 2.0 - 1.0, hashf(seed, i, 83) * 2.0 - 1.0) * reach;
    let (a, b) = (stop(leg), stop(leg + 1));
    // Walk for the first part of each leg, then graze.
    let share = ((b - a).length() / (period * 9.0)).clamp(0.15, 0.8);
    if f < share {
        (a.lerp(b, f / share), Some(b - a))
    } else {
        (b, None)
    }
}

fn draw_animal(c: &Ctx, l: &mut Layers, a: &Animal, at: Vector2, step: Option<Vector2>, seed: i32, lift: f32) {
    let phase = hashf(seed, 0, 84) * 4.0;
    let (sprite, left) = match step {
        Some(d) => {
            let (dir, left) = heading(d);
            (a.walk[dir as usize].at(c.t + phase), left)
        }
        None => (a.idle.at(c.t + phase), hash(seed, (c.t * 0.1) as i32, 85) & 1 == 0),
    };
    let (x, y) = (c.cam.snap(at.x), c.cam.snap(at.y));
    l.flat.push(
        Quad::new(c.art.shapes.shadow[0], x, y)
            .flags(flag::SOLID)
            .tint(Tint::Shadow),
    );
    l.sorted.push_at(at.y + lift, Quad::new(sprite, x, y).flip(left));
}

fn draw_person(c: &Ctx, l: &mut Layers, looks: &Facings, at: Vector2, face: (Dir, bool), t: f32, alpha: f32) {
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

impl Ambient {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    fn rand(&mut self) -> f32 {
        self.salt = self.salt.wrapping_add(1);
        hashf(self.salt, 7, 90)
    }

    pub fn update(&mut self, c: &Ctx) {
        if c.quality == Quality::Low {
            self.walkers.clear();
            self.flock = None;
            return;
        }
        let near = c.view.grow(6.0 * T);
        self.walkers.retain(|w| w.trips > 0 && near.contains_point(w.pos));

        let towns: Vec<&BuildingView> =
            c.m.buildings
                .values()
                .filter(|b| {
                    near.contains_point(tile_px(b.at))
                        && c.m.sight_at(b.at) == Sight::Visible
                        && !matches!(b.state, BuildingState::Constructing(_))
                        && !matches!(b.kind, BuildingKind::Wall | BuildingKind::Gate)
                })
                .collect();
        let homes: Vec<&BuildingView> = towns
            .iter()
            .copied()
            .filter(|b| matches!(b.kind, BuildingKind::House | BuildingKind::TownCenter))
            .collect();
        // Streets empty after dark and in foul weather, but never entirely.
        let folk: f32 = homes
            .iter()
            .map(|b| {
                b.detail
                    .as_ref()
                    .map_or(5.0 + 3.0 * b.tier as f32, |d| d.residents as f32)
                    * 0.4
            })
            .sum();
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
            let home = homes[(self.rand() * homes.len() as f32) as usize];
            let goal = towns[(self.rand() * towns.len() as f32) as usize];
            let far = home.at.x.abs_diff(goal.at.x) + home.at.y.abs_diff(goal.at.y);
            if goal.id == home.id || goal.owner != home.owner || far > 22 {
                continue;
            }
            // Prefer places of work and service over visiting neighbours.
            if goal.kind == BuildingKind::House && self.rand() < 0.75 {
                continue;
            }
            let (Some(a), Some(b)) = (door(c, home), door(c, goal)) else {
                continue;
            };
            let Some(path) = find_path(c, a, b) else { continue };
            // Keep to one side of the road, not all to the same line.
            let lane = Vector2::new(self.rand() - 0.5, self.rand() - 0.5) * 7.0;
            let path: Vec<Vector2> = path.iter().map(|p| tile_px(*p) + Vector2::ONE * 8.0 + lane).collect();
            let mut w = Walker {
                pos: path[0],
                leg: 0,
                path,
                dir: Dir::South,
                left: false,
                variant: (self.rand() * 6.0) as usize % c.art.villager.len(),
                speed: 13.0 + self.rand() * 7.0,
                phase: self.rand() * 5.0,
                inside: 0.0,
                trips: 2,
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

        let dt = if c.m.world.speed == 0 { 0.0 } else { c.dt };
        for w in &mut self.walkers {
            w.age += dt;
            if w.inside > 0.0 {
                w.inside -= dt;
                if w.inside <= 0.0 {
                    w.path.reverse();
                    w.leg = 0;
                    w.age = 0.0;
                }
                continue;
            }
            let Some(&goal) = w.path.get(w.leg + 1) else {
                w.trips -= 1;
                w.inside = 3.0 + w.phase * 2.0;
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

        self.next_flock -= dt;
        if self.flock.is_none() && self.next_flock < 0.0 && c.sky.night < 0.5 && c.sky.rain < 0.3 {
            self.next_flock = 14.0 + self.rand() * 25.0;
            let east = self.rand() < 0.5;
            let y = c.view.position.y + c.view.size.y * (0.1 + 0.8 * self.rand());
            let x = if east {
                c.view.position.x - 40.0
            } else {
                c.view.end().x + 40.0
            };
            let vel = Vector2::new(if east { 1.0 } else { -1.0 }, self.rand() * 0.5 - 0.25) * 52.0;
            self.flock = Some(Flock {
                pos: Vector2::new(x, y),
                vel,
                n: 5 + (self.rand() * 6.0) as usize,
            });
        }
        if let Some(f) = &mut self.flock {
            f.pos += f.vel * dt;
            let gone = c.view.grow(120.0);
            if !gone.contains_point(f.pos) {
                self.flock = None;
            }
        }
    }

    pub fn draw(&self, c: &Ctx, l: &mut Layers) {
        for w in &self.walkers {
            if w.inside > 0.0 || c.m.sight_at(Pos::new(w.pos.x / T, w.pos.y / T).tile()) != Sight::Visible {
                continue;
            }
            // Step in and out of doorways rather than blinking.
            let left = (w.path.len() - 1 - w.leg.min(w.path.len() - 1)) as f32;
            let alpha = ramp(0.0, 0.4, w.age).min(if left == 0.0 { 0.0 } else { 1.0 });
            draw_person(
                c,
                l,
                &c.art.villager[w.variant][0],
                w.pos,
                (w.dir, w.left),
                c.t + w.phase,
                alpha,
            );
        }
        self.draw_flock(c, l);
        if c.quality > Quality::Low {
            workers(c, l);
            wildlife(c, l);
        }
    }

    fn draw_flock(&self, c: &Ctx, l: &mut Layers) {
        let Some(f) = &self.flock else { return };
        let ahead = f.vel.normalized_or_zero();
        let side = Vector2::new(-ahead.y, ahead.x);
        for i in 0..f.n {
            // A ragged V.
            let rank = i.div_ceil(2) as f32;
            let arm = if i % 2 == 0 { 1.0 } else { -1.0 };
            let sway = (c.t * 1.3 + i as f32).sin() * 2.0;
            let p = f.pos - ahead * rank * 10.0 + side * (arm * rank * 8.0 + sway);
            let s = c.art.fx.bird.at(c.t + hashf(i as i32, 0, 91));
            l.flat.push(
                Quad::new(s, p.x.round() + 14.0, p.y.round() + 40.0)
                    .flags(flag::SOLID)
                    .tint(Tint::Shadow),
            );
            l.over.push(Quad::new(s, p.x.round(), p.y.round()).flip(f.vel.x < 0.0));
        }
    }
}

/// People at work around their buildings, and livestock.
fn workers(c: &Ctx, l: &mut Layers) {
    let near = c.view.grow(3.0 * T);
    let awake = c.sky.night < 0.6;
    for b in c.m.buildings.values() {
        let at = tile_px(b.at);
        if !near.contains_point(at) || c.m.sight_at(b.at) != Sight::Visible {
            continue;
        }
        let size = b.kind.def().size as f32 * T;
        let seed = hash(b.at.x as i32, b.at.y as i32, 100) as i32 & 0xffff;
        let toil = |l: &mut Layers, i: i32, p: Vector2, face: (Dir, bool)| {
            // Builders and gatherers swing hammers; field hands use hoes.
            let who = match b.kind {
                BuildingKind::Farm => [1, 5][(hash(seed, i, 101) & 1) as usize],
                _ => 0,
            };
            draw_person(c, l, &c.art.villager[who][1], p, face, c.t + i as f32 * 0.37, 1.0);
        };
        if let BuildingState::Constructing(p) = b.state {
            if p > 0.01 && awake && b.kind != BuildingKind::Wall {
                let n = if size > 40.0 { 3 } else { 2 };
                for i in 0..n {
                    let x = at.x + size * (i as f32 + 0.5) / n as f32;
                    toil(l, i, Vector2::new(x, at.y + size + 3.0), (Dir::North, false));
                }
            }
            continue;
        }
        let busy = b.state == BuildingState::Working && awake;
        match b.kind {
            BuildingKind::Farm if busy && c.sky.season != Season::Winter => {
                let n = b.detail.as_ref().map_or(3, |d| d.workers.min(4) as i32);
                for i in 0..n {
                    // Work along a furrow, then move to the next.
                    let t = c.t / 9.0 + hashf(seed, i, 102) * 8.0;
                    let (leg, f) = (t.floor() as i32, t.fract());
                    let spot = |k: i32| {
                        Vector2::new(
                            7.0 + hashf(seed + i, k, 103) * (size - 14.0),
                            12.0 + hashf(seed + i, k, 104) * (size - 16.0),
                        )
                    };
                    let (from, to) = (spot(leg), spot(leg + 1));
                    if f < 0.72 {
                        toil(l, i, at + from, (Dir::East, hash(seed, leg, 105) & 1 == 0));
                    } else {
                        let who = &c.art.villager[[1, 5][(hash(seed, i, 101) & 1) as usize]][0];
                        draw_person(
                            c,
                            l,
                            who,
                            at + from.lerp(to, smooth((f - 0.72) / 0.28)),
                            heading(to - from),
                            c.t,
                            1.0,
                        );
                    }
                }
            }
            BuildingKind::Pasture => {
                for i in 0..5 {
                    let mid = at + Vector2::ONE * size / 2.0;
                    let (off, step) = wander(
                        seed + i * 7,
                        c.t,
                        Vector2::new(size / 2.0 - 9.0, size / 2.0 - 10.0),
                        7.0,
                    );
                    draw_animal(
                        c,
                        l,
                        &c.art.sheep,
                        mid + off + Vector2::new(0.0, 3.0),
                        step,
                        seed + i,
                        0.0,
                    );
                }
            }
            BuildingKind::House if b.tier <= 2 && seed % 5 < 2 => {
                for i in 0..2 {
                    let base = at + Vector2::new(size * 0.5, size + 6.0);
                    let (off, step) = wander(seed + i * 5, c.t, Vector2::new(12.0, 4.0), 4.0);
                    draw_animal(c, l, &c.art.chicken, base + off, step, seed + i, 0.0);
                }
            }
            BuildingKind::House if seed % 11 == 3 => {
                let (off, step) = wander(seed, c.t, Vector2::new(26.0, 8.0), 6.0);
                draw_animal(
                    c,
                    l,
                    &c.art.dog,
                    at + Vector2::new(size * 0.5, size + 9.0) + off,
                    step,
                    seed,
                    0.0,
                );
            }
            _ if busy => {
                if let Site::Near { features, radius, .. } = b.kind.def().site {
                    let r = radius as i32;
                    let mut left = 2;
                    // Walk the surroundings in a scrambled but fixed order.
                    for k in 0..40 {
                        let h = hash(seed, k + (c.t / 23.0) as i32 * 40, 106);
                        let dx = (h % (2 * r + 1) as u32) as i32 - r;
                        let dy = (h / 97 % (2 * r + 1) as u32) as i32 - r;
                        let (x, y) = (b.at.x as i32 + dx, b.at.y as i32 + dy);
                        if x < 1 || y < 1 {
                            continue;
                        }
                        let p = TilePos::new(x as u16, y as u16);
                        if c.m.tile(p).is_some_and(|t| features.contains(&t.feature)) {
                            toil(l, k, tile_px(p) + Vector2::new(1.0, 16.0), (Dir::East, false));
                            left -= 1;
                            if left == 0 {
                                break;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn wildlife(c: &Ctx, l: &mut Layers) {
    let (x0, y0, x1, y1) = c.tiles();
    for y in y0..y1 {
        for x in x0..x1 {
            let h = hash(x, y, 110);
            if !h.is_multiple_of(64) {
                continue;
            }
            let p = TilePos::new(x as u16, y as u16);
            if c.m.sight_at(p) != Sight::Visible {
                continue;
            }
            let Some(t) = c.m.tile(p) else { continue };
            let seed = (h >> 8) as i32 & 0xffff;
            let mid = tile_px(p) + Vector2::ONE * 8.0;
            let coast = |t: Terrain| matches!(t, Terrain::Water | Terrain::Sand);
            if coast(t.terrain) && h >> 6 & 3 == 0 && c.sky.night < 0.7 {
                // Gulls wheel over the shallows.
                let a = c.t * (0.35 + hashf(seed, 0, 111) * 0.2) + seed as f32;
                let r = Vector2::new(34.0, 17.0) * (0.8 + 0.5 * hashf(seed, 1, 111));
                let g = mid + Vector2::new(a.cos(), a.sin()) * r;
                let rise = 30.0 + (a * 0.7).sin() * 5.0;
                let s = c.art.gull.walk[1].at(c.t * 0.8 + seed as f32);
                l.flat.push(
                    Quad::new(s, g.x.round(), g.y.round())
                        .flags(flag::SOLID)
                        .tint(Tint::Shadow),
                );
                l.over
                    .push(Quad::new(s, g.x.round(), (g.y - rise).round()).flip(a.sin() > 0.0));
            } else if t.feature.is_tree() && t.owner.is_none() && h >> 6 & 3 == 0 && t.feature != Feature::Palm {
                for i in 0..1 + (h >> 10 & 1) as i32 {
                    let (off, step) = wander(seed + i, c.t, Vector2::new(22.0, 16.0), 8.0);
                    draw_animal(c, l, &c.art.deer, mid + off, step, seed + i, 0.0);
                }
            }
        }
    }
}

/// Rain, snow, leaves and their traces. Every flake is a fixed function of the clock, anchored to the world.
pub fn weather(c: &Ctx, l: &mut Layers) {
    let (o, size) = (c.view.position, c.view.size);
    let area = size.x * size.y / (460.0 * 280.0);
    // Wraps `v` into the view without ever tying it to the camera.
    let wrap = |v: f32, o: f32, s: f32| o + (v - o).rem_euclid(s);
    let share = match c.quality {
        Quality::Low => 0.0,
        Quality::Medium => 0.5,
        Quality::High => 1.0,
    };
    let count = |per_screen: f32| ((per_screen * area).min(1400.0) * share) as i32;
    let slant = c.sky.wind * 0.22;
    for i in 0..count(430.0 * c.sky.rain) {
        let (a, b, v) = (hashf(i, 0, 120), hashf(i, 1, 120), 0.85 + 0.3 * hashf(i, 2, 120));
        let fall = c.t * 420.0 * v;
        let y = wrap(b * 4096.0 + fall, o.y, size.y);
        let x = wrap(a * 4096.0 - fall * slant, o.x, size.x);
        let mut q = Quad::new(c.art.fx.rain, x, y).alpha(0.75);
        q.rot = slant * 0.5;
        l.over.push(q);
        if i % 3 == 0 {
            let beat = c.t * 1.9 + a * 5.0;
            let (lap, f) = (beat.floor() as i32, beat.fract());
            if f < 0.5 {
                let x = wrap(hashf(i, lap, 121) * 4096.0, o.x, size.x);
                let y = wrap(hashf(i, lap, 122) * 4096.0, o.y, size.y);
                l.flat.push(
                    Quad::new(c.art.fx.splash.once(f * 2.0), x.round(), y.round())
                        .alpha(0.55)
                        .scale(0.5, 0.5),
                );
            }
        }
    }
    for i in 0..count(190.0 * c.sky.snowfall) {
        let (a, b, v) = (hashf(i, 0, 123), hashf(i, 1, 123), 0.6 + 0.8 * hashf(i, 2, 123));
        let fall = c.t * 30.0 * v;
        let y = wrap(b * 4096.0 + fall, o.y, size.y);
        let x = wrap(
            a * 4096.0 - fall * 0.35 * c.sky.wind + (c.t * v + a * 9.0).sin() * 7.0,
            o.x,
            size.x,
        );
        let s = c.art.fx.snow.frame(i as usize);
        l.over.push(Quad::new(s, x.round(), y.round()).alpha(lerp(0.6, 1.0, a)));
    }
    if c.sky.season == Season::Autumn {
        for i in 0..count(16.0 * c.sky.wind.min(1.6)) {
            let (a, b, v) = (hashf(i, 0, 124), hashf(i, 1, 124), 0.7 + 0.6 * hashf(i, 2, 124));
            let y = wrap(b * 4096.0 + c.t * 15.0 * v, o.y, size.y);
            let x = wrap(
                a * 4096.0 + c.t * 26.0 * v * c.sky.wind + (c.t * 1.7 * v + a * 9.0).sin() * 9.0,
                o.x,
                size.x,
            );
            l.over
                .push(Quad::new(c.art.fx.leaf.at(c.t * v + a), x.round(), y.round()));
        }
    }
}
