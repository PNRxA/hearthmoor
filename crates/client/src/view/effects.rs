//! One-shot effects: particles, projectiles, rubble, floating text, order markers and pings.

use super::{
    art::{Art, Sprite},
    batch::{Batch, Quad, Tint, flag},
    comfort,
    util::{hashf, lerp, ramp},
};
use godot::builtin::{Color, Rect2, Vector2};
use hm_content::*;
use hm_protocol::*;

const T: f32 = TILE_PX as f32;
/// Rubble lies around this long, then fades.
const RUBBLE_SECS: f32 = 50.0;

/// What there may be of each kind of effect at once. In the greatest battle nobody tells more of them apart.
const MOST: usize = 900;
/// The same for what has letters on it, or stays longer.
const FEW: usize = 200;

/// Attack animations let go on their third frame.
const RELEASE: f32 = 0.24;

/// A sound effect by its id in the audio manifest, and where it comes from in art pixels.
pub type Noise = (&'static str, Vector2);

struct Particle {
    sprite: Sprite,
    pos: Vector2,
    /// Height above the ground.
    z: f32,
    vel: Vector2,
    vz: f32,
    gravity: f32,
    age: f32,
    life: f32,
    tint: Tint,
    team: u8,
    /// Play the animation once over the lifetime.
    once: bool,
    scale: f32,
    unlit: bool,
    flip: bool,
}

struct Shot {
    from: Vector2,
    to: Vector2,
    siege: bool,
    age: f32,
    life: f32,
}

struct Rubble {
    at: Vector2,
    size: u32,
    age: f32,
}

pub struct FloatText {
    pub at: Vector2,
    pub text: String,
    pub color: Color,
    pub age: f32,
}

pub struct Ping {
    pub at: Vector2,
    pub team: u8,
    pub from: String,
    pub age: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum MarkerKind {
    Move,
    Attack,
    Rally,
}

struct Marker {
    at: Vector2,
    kind: MarkerKind,
    age: f32,
}

#[derive(Default)]
pub struct Effects {
    particles: Vec<Particle>,
    shots: Vec<Shot>,
    rubble: Vec<Rubble>,
    markers: Vec<Marker>,
    /// Buildings popping into place: tile and age.
    pops: Vec<(TilePos, f32)>,
    pub texts: Vec<FloatText>,
    pub pings: Vec<Ping>,
    salt: i32,
}

fn latest<T>(all: &mut Vec<T>, most: usize) {
    all.drain(..all.len().saturating_sub(most));
}

fn px(p: Pos) -> Vector2 {
    Vector2::new(p.x, p.y) * T
}

impl Effects {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    fn rand(&mut self) -> f32 {
        self.salt = self.salt.wrapping_add(1);
        hashf(self.salt, 3, 99)
    }

    fn spread(&mut self, r: f32) -> Vector2 {
        Vector2::new(self.rand() * 2.0 - 1.0, self.rand() * 2.0 - 1.0) * r
    }

    #[allow(clippy::too_many_arguments)]
    fn emit(
        &mut self,
        sprite: Sprite,
        pos: Vector2,
        z: f32,
        vel: Vector2,
        vz: f32,
        gravity: f32,
        life: f32,
        tint: Tint,
    ) {
        if self.particles.len() < MOST {
            self.particles.push(Particle {
                sprite,
                pos,
                z,
                vel,
                vz,
                gravity,
                age: 0.0,
                life,
                tint,
                team: 0,
                once: true,
                scale: 1.0,
                unlit: false,
                flip: false,
            });
        }
    }

    pub fn dust(&mut self, art: &Art, at: Vector2, radius: f32, n: usize) {
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + self.rand() * 0.5;
            let out = Vector2::new(a.cos(), a.sin() * 0.6);
            let speed = 14.0 + self.rand() * 16.0;
            let life = 0.4 + self.rand() * 0.35;
            self.emit(
                art.fx.dust,
                at + out * radius,
                0.0,
                out * speed,
                5.0,
                0.0,
                life,
                Tint::None,
            );
        }
    }

    pub fn sparkle(&mut self, art: &Art, at: Vector2, radius: f32, n: usize) {
        for _ in 0..n {
            let p = at + self.spread(radius);
            let (z, vz, life) = (self.rand() * 14.0, 12.0 + self.rand() * 14.0, 0.5 + self.rand() * 0.6);
            self.emit(art.fx.sparkle, p, z, Vector2::ZERO, vz, 0.0, life, Tint::None);
            self.particles.last_mut().unwrap().unlit = true;
        }
    }

    /// A ship goes down where it was hit.
    pub fn sink(&mut self, art: &Art, at: Pos, kind: UnitKind, left: bool, team: u8) {
        let at = px(at);
        let Some(sprite) = art.get(&format!("u/{}/sink/e", kind.id())) else {
            return self.puff(art, at);
        };
        let life = sprite.n as f32 / sprite.fps.max(1.0) * 1.15;
        self.emit(sprite, at, 0.0, Vector2::ZERO, 0.0, 0.0, life, Tint::None);
        if let Some(p) = self.particles.last_mut() {
            (p.flip, p.team) = (left, team);
        }
        for _ in 0..7 {
            let (p, v) = (at + self.spread(12.0), self.spread(9.0));
            let (vz, wait) = (12.0 + self.rand() * 14.0, 0.7 + self.rand() * 0.9);
            self.emit(art.fx.smoke, p, 8.0, v, vz, 0.0, wait, Tint::Soot);
        }
        for _ in 0..10 {
            let (p, v) = (at + self.spread(16.0), self.spread(14.0));
            let (vz, wait) = (20.0 + self.rand() * 24.0, 0.4 + self.rand() * 0.8);
            self.emit(art.fx.splash, p, 1.0, v, vz, 80.0, wait, Tint::None);
        }
    }

    pub fn puff(&mut self, art: &Art, at: Vector2) {
        self.emit(art.fx.puff, at, 5.0, Vector2::ZERO, 8.0, 0.0, 0.45, Tint::None);
    }

    pub fn marker(&mut self, at: Vector2, kind: MarkerKind) {
        self.markers.push(Marker { at, kind, age: 0.0 });
    }

    pub fn ping(&mut self, at: Pos, color: u8, from: String) {
        self.pings.push(Ping {
            at: px(at),
            team: color.min(15) + 1,
            from,
            age: 0.0,
        });
    }

    /// Age of a building's pop-in, if it is still settling.
    pub fn pop(&self, at: TilePos) -> Option<f32> {
        self.pops.iter().find(|p| p.0 == at).map(|p| p.1)
    }

    /// Reacts to an event. Returns how hard the ground shook there.
    pub fn handle(&mut self, art: &Art, fx: Fx) -> Option<(Vector2, f32)> {
        let center =
            |at: TilePos, size: u32| Vector2::new(at.x as f32, at.y as f32) * T + Vector2::ONE * size as f32 * T / 2.0;
        match fx {
            Fx::Built { at, kind } => {
                let size = kind.def().size;
                self.rubble
                    .retain(|r| r.at != Vector2::new(at.x as f32, at.y as f32) * T);
                self.pops.push((at, 0.0));
                let c = center(at, size);
                self.dust(art, c, size as f32 * 7.0, 5 + size as usize * 3);
                self.sparkle(
                    art,
                    c,
                    size as f32 * 7.0,
                    if kind.is_wonder() { 40 } else { 3 + size as usize },
                );
                kind.is_wonder().then_some((c, 0.5))
            }
            Fx::Destroyed { at, kind } => {
                let size = kind.def().size;
                let c = center(at, size);
                self.rubble.push(Rubble {
                    at: Vector2::new(at.x as f32, at.y as f32) * T,
                    size,
                    age: 0.0,
                });
                self.dust(art, c, size as f32 * 6.0, 8 + size as usize * 5);
                for _ in 0..size * 4 {
                    let (p, v) = (c + self.spread(size as f32 * 5.0), self.spread(16.0));
                    let (vz, life) = (18.0 + self.rand() * 22.0, 0.9 + self.rand() * 0.9);
                    self.emit(art.fx.smoke, p, 4.0, v, vz, 0.0, life, Tint::Soot);
                }
                Some((c, 0.35 + 0.2 * size as f32))
            }
            Fx::UnitDied { at, .. } => {
                for _ in 0..3 {
                    let p = px(at) + self.spread(5.0);
                    self.puff(art, p);
                }
                None
            }
            Fx::Shot { from, to, siege } => {
                let (from, to) = (px(from), px(to));
                let d = (to - from).length();
                if siege {
                    self.shots.push(Shot {
                        from,
                        to,
                        siege,
                        age: -RELEASE,
                        life: (d / (9.0 * T)).max(0.35),
                    });
                    self.dust(art, from, 4.0, 4);
                } else {
                    for i in 0..3 {
                        let (a, b) = (self.spread(5.0), self.spread(6.0));
                        let life = (d / (15.0 * T)).max(0.15);
                        self.shots.push(Shot {
                            from: from + a,
                            to: to + b,
                            siege,
                            age: -RELEASE - 0.05 * i as f32,
                            life,
                        });
                    }
                }
                None
            }
            Fx::HouseUpgraded { at } => {
                self.pops.push((at, 0.0));
                self.sparkle(art, center(at, 2), 14.0, 9);
                None
            }
            Fx::TownFounded { at } => {
                let c = center(at, 3);
                self.pops.push((at, 0.0));
                self.dust(art, c, 24.0, 18);
                self.sparkle(art, c, 30.0, 26);
                None
            }
            Fx::Coins { at, amount } => {
                let p = px(at);
                for _ in 0..(3 + amount / 12).min(8) {
                    let (o, v) = (self.spread(4.0), self.spread(16.0));
                    let vz = 52.0 + self.rand() * 26.0;
                    self.emit(art.fx.coin, p + o, 8.0, v, vz, 150.0, 0.8, Tint::None);
                    self.particles.last_mut().unwrap().once = false;
                }
                if amount > 0 {
                    self.texts.push(FloatText {
                        at: p + Vector2::new(0.0, -20.0),
                        text: format!("+{amount}"),
                        color: Color::from_rgb(0.984, 0.875, 0.42),
                        age: 0.0,
                    });
                }
                None
            }
        }
    }

    /// Moves everything on; returns impacts that shook the ground. Every impact is added to `sounds`.
    pub fn update(&mut self, art: &Art, dt: f32, sounds: &mut Vec<Noise>) -> Vec<(Vector2, f32)> {
        for p in &mut self.particles {
            p.age += dt;
            p.pos += p.vel * dt;
            p.vel *= (-dt * 2.0).exp();
            p.vz -= p.gravity * dt;
            p.z = (p.z + p.vz * dt).max(0.0);
        }
        self.particles.retain(|p| p.age < p.life);
        latest(&mut self.shots, MOST);
        latest(&mut self.rubble, FEW);
        latest(&mut self.pops, FEW);
        latest(&mut self.texts, FEW);
        latest(&mut self.pings, FEW);
        let mut hits = Vec::new();
        self.shots.retain_mut(|s| {
            s.age += dt;
            if s.age >= s.life {
                hits.push((s.to, s.siege));
            }
            s.age < s.life
        });
        let mut shakes = Vec::new();
        for (at, siege) in hits {
            sounds.push((if siege { "boulder_hit" } else { "arrow_hit" }, at));
            if siege {
                self.emit(art.fx.blast, at, 0.0, Vector2::ZERO, 0.0, 0.0, 0.6, Tint::None);
                self.particles.last_mut().unwrap().unlit = true;
                self.dust(art, at, 5.0, 10);
                for _ in 0..4 {
                    let v = self.spread(30.0);
                    let vz = 40.0 + self.rand() * 30.0;
                    self.emit(art.fx.dust, at, 2.0, v, vz, 140.0, 0.6, Tint::Soot);
                }
                shakes.push((at, 0.8));
            } else {
                self.emit(art.fx.hit, at, 6.0, Vector2::ZERO, 0.0, 0.0, 0.2, Tint::None);
            }
        }
        for r in &mut self.rubble {
            r.age += dt;
        }
        self.rubble.retain(|r| r.age < RUBBLE_SECS);
        for p in &mut self.pops {
            p.1 += dt;
        }
        self.pops.retain(|p| p.1 < 0.5);
        for m in &mut self.markers {
            m.age += dt;
        }
        self.markers.retain(|m| m.age < 0.7);
        for t in &mut self.texts {
            t.age += dt;
            t.at.y -= dt * 14.0;
        }
        self.texts.retain(|t| t.age < 1.3);
        for p in &mut self.pings {
            p.age += dt;
        }
        self.pings.retain(|p| p.age < 4.0);
        shakes
    }

    pub fn draw(&self, art: &Art, view: Rect2, flat: &mut Batch, sorted: &mut Batch, over: &mut Batch) {
        let seen = |p: Vector2| view.contains_point(p);
        for r in self.rubble.iter().filter(|r| seen(r.at)) {
            let s = art.rubble[(r.size as usize).clamp(1, 4) - 1];
            flat.push(Quad::new(s, r.at.x, r.at.y).alpha(1.0 - ramp(RUBBLE_SECS - 6.0, RUBBLE_SECS, r.age)));
        }
        for p in self.particles.iter().filter(|p| seen(p.pos)) {
            let t = p.age / p.life;
            let s = if p.once { p.sprite.once(t) } else { p.sprite.at(p.age) };
            let q = Quad::new(s, p.pos.x.round(), (p.pos.y - p.z).round())
                .tint(p.tint)
                .team(p.team)
                .scale(p.scale, p.scale)
                .flip(p.flip)
                .flags(if p.unlit { flag::UNLIT } else { 0 })
                .alpha(1.0 - ramp(0.65, 1.0, t));
            sorted.push_at(p.pos.y + 2.0, q);
        }
        for s in self.shots.iter().filter(|s| s.age >= 0.0) {
            let t = s.age / s.life;
            let g = s.from.lerp(s.to, t);
            if !seen(g) {
                continue;
            }
            let d = s.to - s.from;
            let peak = d.length() * if s.siege { 0.34 } else { 0.16 } + 5.0;
            let z = 4.0 * peak * t * (1.0 - t) + lerp(9.0, 5.0, t);
            flat.push(
                Quad::new(art.shapes.shadow[0], g.x, g.y)
                    .flags(flag::SOLID)
                    .tint(Tint::Shadow),
            );
            let mut q = Quad::new(
                if s.siege {
                    art.fx.boulder.at(s.age)
                } else {
                    art.fx.arrow
                },
                g.x,
                g.y - z,
            );
            if !s.siege {
                q.rot = (d.y / s.life - 4.0 * peak * (1.0 - 2.0 * t) / s.life).atan2(d.x / s.life);
            }
            over.push(q);
        }
    }

    /// Order markers and pings, drawn above the fog.
    pub fn draw_marks(&self, art: &Art, top: &mut Batch) {
        for m in &self.markers {
            let t = m.age / 0.7;
            let tint = match m.kind {
                MarkerKind::Move => Tint::Good,
                MarkerKind::Attack => Tint::Foe,
                MarkerKind::Rally => Tint::Select,
            };
            // Four corners closing in on the spot.
            let r = (11.0 * (1.0 - ramp(0.0, 0.45, t)) + 4.0).round();
            let a = 1.0 - ramp(0.55, 1.0, t);
            corners(
                art,
                top,
                Rect2::new(m.at - Vector2::new(r, r * 0.75), Vector2::new(r * 2.0, r * 1.5)),
                tint,
                a,
            );
        }
        for p in &self.pings {
            let beat = (p.age % 1.0).min(1.0);
            let a = 1.0 - ramp(3.4, 4.0, p.age);
            top.push(
                Quad::new(art.fx.ping.once(beat), p.at.x, p.at.y)
                    .team(p.team)
                    .flags(flag::UNLIT)
                    .alpha(a * (1.0 - ramp(0.8, 1.0, beat) * 0.6)),
            );
            let hop = comfort::sway((1.0 - (beat * 2.0 - 1.0).powi(2)) * 5.0);
            top.push(
                Quad::new(art.fx.flag.at(p.age), p.at.x, (p.at.y - hop).round())
                    .team(p.team)
                    .flags(flag::UNLIT)
                    .alpha(a),
            );
        }
    }
}

/// Four L-shaped brackets just outside `r`.
pub fn corners(art: &Art, b: &mut Batch, r: Rect2, tint: Tint, alpha: f32) {
    let c = art.shapes.corner;
    let (a, z) = (r.position.round(), r.end().round());
    for (x, y, sx, sy) in [
        (a.x, a.y, 1.0, 1.0),
        (z.x, a.y, -1.0, 1.0),
        (a.x, z.y, 1.0, -1.0),
        (z.x, z.y, -1.0, -1.0),
    ] {
        for (d, tint) in [(1.0, Tint::Ink), (0.0, tint)] {
            b.push(
                Quad::new(c, x, y + d)
                    .scale(sx, sy)
                    .tint(tint)
                    .flags(flag::SOLID | flag::UNLIT)
                    .alpha(alpha),
            );
        }
    }
}
