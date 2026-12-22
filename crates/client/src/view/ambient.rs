//! Life the server knows nothing about: livestock, birds and wildlife. People are in `street`.

use super::{
    art::Animal,
    batch::{Quad, Tint, flag},
    comfort,
    scene::{Ctx, Layers, T, tile_px},
    stage::Quality,
    street::heading,
    util::{hash, hashf, lerp},
};
use godot::builtin::Vector2;
use hm_content::*;
use hm_protocol::*;

struct Flock {
    pos: Vector2,
    vel: Vector2,
    n: usize,
}

#[derive(Default)]
pub struct Ambient {
    flock: Option<Flock>,
    next_flock: f32,
    salt: i32,
}

/// An aimless stroll around a point: `(offset, movement)`, with no state to keep.
pub(super) fn wander(seed: i32, t: f32, reach: Vector2, period: f32) -> (Vector2, Option<Vector2>) {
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

pub(super) fn draw_animal(
    c: &Ctx,
    l: &mut Layers,
    a: &Animal,
    at: Vector2,
    step: Option<Vector2>,
    seed: i32,
    lift: f32,
) {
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
            self.flock = None;
            return;
        }
        let dt = if c.m.world.speed == 0 { 0.0 } else { c.dt };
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
        self.draw_flock(c, l);
        if c.quality > Quality::Low {
            livestock(c, l);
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

/// Sheep, hens and dogs.
fn livestock(c: &Ctx, l: &mut Layers) {
    let near = c.view.grow(3.0 * T);
    for b in c.m.buildings.values() {
        let at = tile_px(b.at);
        let seen = near.contains_point(at) && c.m.sight_at(b.at) == Sight::Visible;
        if !seen || matches!(b.state, BuildingState::Constructing(_)) {
            continue;
        }
        let size = b.kind.def().size as f32 * T;
        let seed = hash(b.at.x as i32, b.at.y as i32, 100) as i32 & 0xffff;
        match b.kind {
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
            } else if c.m.nature.wildness.is_none()
                && t.feature.is_tree()
                && t.owner.is_none()
                && h >> 6 & 3 == 0
                && t.feature != Feature::Palm
            {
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
    // Enough to know what the weather is, for those who want less motion.
    let calm = if comfort::reduced_motion() { 0.3 } else { 1.0 };
    let slant = c.sky.wind * 0.22;
    for i in 0..count(430.0 * c.sky.rain * calm) {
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
    for i in 0..count(190.0 * c.sky.snowfall * calm) {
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
    if c.sky.season == Season::Autumn && calm == 1.0 {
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
