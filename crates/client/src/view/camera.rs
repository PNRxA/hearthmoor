//! The camera: whole-pixel zoom levels, inertial panning, gliding to points and shake.
//!
//! It drives the viewport's canvas transform directly, so art pixels always land on screen pixels
//! once a zoom has settled, whatever the window is stretched to.

use super::util::{hashf, smooth};
use godot::builtin::{Rect2, Transform2D, Vector2};
use hm_content::TILE_PX;

const T: f32 = TILE_PX as f32;
pub const MAX_LEVEL: i32 = 5;

pub struct Camera {
    /// Centre of the view in art pixels.
    pub pos: Vector2,
    pub zoom: f32,
    level: i32,
    vel: Vector2,
    /// Viewport size in canvas units, and window pixels per canvas unit.
    screen: Vector2,
    stretch: f32,
    map: Vector2,
    /// While zooming, this world point stays under this screen point.
    anchor: Option<(Vector2, Vector2)>,
    glide: Option<(Vector2, Vector2, f32)>,
    dragging: bool,
    trauma: f32,
    shake: Vector2,
    time: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            pos: Vector2::ZERO,
            zoom: 3.0,
            level: 3,
            vel: Vector2::ZERO,
            screen: Vector2::new(1280.0, 720.0),
            stretch: 1.0,
            map: Vector2::ONE * 4096.0,
            anchor: None,
            glide: None,
            dragging: false,
            trauma: 0.0,
            shake: Vector2::ZERO,
            time: 0.0,
        }
    }
}

impl Camera {
    pub fn set_map(&mut self, w: u16, h: u16) {
        self.map = Vector2::new(w as f32, h as f32) * T;
    }

    /// Canvas zoom at which one art pixel covers a whole number of window pixels.
    fn goal(&self) -> f32 {
        (self.level as f32 * self.stretch).round().max(1.0) / self.stretch
    }

    /// Window pixels per art pixel.
    pub fn scale(&self) -> f32 {
        self.zoom * self.stretch
    }

    /// Not in the middle of a zoom.
    pub fn settled(&self) -> bool {
        self.zoom == self.goal()
    }

    /// Where the camera ends up on its way to `to`: the map fills the view, or is centred when it is too small to.
    fn fit(&self, to: Vector2) -> Vector2 {
        let half = self.screen / 2.0 / self.zoom;
        let fit = |v: f32, half: f32, size: f32| {
            if size < half * 2.0 {
                size / 2.0
            } else {
                v.clamp(half, size - half)
            }
        };
        Vector2::new(fit(to.x, half.x, self.map.x), fit(to.y, half.y, self.map.y))
    }

    /// Whether `to` is in the middle of the view, or as near to it as the edge of the map allows.
    pub fn is_at(&self, to: Vector2, slack: f32) -> bool {
        (self.fit(to) - self.pos).length() < slack
    }

    pub fn level(&self) -> i32 {
        self.level
    }

    pub fn set_level(&mut self, level: i32) {
        self.level = level.clamp(1, MAX_LEVEL);
        self.anchor = None;
    }

    pub fn zoom_by(&mut self, steps: i32, at: Vector2) {
        let level = (self.level + steps).clamp(1, MAX_LEVEL);
        if level != self.level {
            self.level = level;
            self.anchor = Some((at, self.to_world(at)));
            self.glide = None;
        }
    }

    pub fn jump(&mut self, to: Vector2) {
        self.pos = to;
        self.vel = Vector2::ZERO;
        self.glide = None;
        self.anchor = None;
    }

    /// Glides to a point, or cuts there if it is far away.
    pub fn go_to(&mut self, to: Vector2) {
        self.vel = Vector2::ZERO;
        self.anchor = None;
        if (to - self.pos).length() * self.zoom > self.screen.x * 2.5 {
            self.jump(to);
        } else {
            self.glide = Some((self.pos, to, 0.0));
        }
    }

    pub fn drag(&mut self, by: Vector2, dt: f32) {
        self.dragging = true;
        self.glide = None;
        self.anchor = None;
        let d = -by / self.zoom;
        self.pos += d;
        self.vel = self.vel * 0.6 + d / dt.max(0.004) * 0.4;
    }

    pub fn end_drag(&mut self) {
        self.dragging = false;
    }

    /// Adds shake; `power` 1 is a boulder landing in the middle of the view.
    pub fn bump(&mut self, power: f32) {
        self.trauma = (self.trauma + power * 0.45).min(1.0);
    }

    pub fn update(&mut self, dt: f32, screen: Vector2, stretch: f32, push: Vector2) {
        self.screen = screen;
        self.stretch = stretch.max(0.1);
        self.time += dt;
        if self.dragging {
            self.vel *= (-dt * 10.0).exp();
        } else {
            let want = push.limit_length(Some(1.0)) * 950.0 / self.zoom;
            let k = if push == Vector2::ZERO { 7.0 } else { 11.0 };
            self.vel += (want - self.vel) * (1.0 - (-dt * k).exp());
            if push != Vector2::ZERO {
                self.glide = None;
            }
            self.pos += self.vel * dt;
        }
        if let Some((from, to, t)) = &mut self.glide {
            *t += dt / 0.45;
            self.pos = from.lerp(*to, smooth(*t));
            if *t >= 1.0 {
                self.glide = None;
            }
        }
        let goal = self.goal();
        if self.zoom != goal {
            self.zoom *= (goal / self.zoom).powf(1.0 - (-dt * 16.0).exp());
            if (self.zoom / goal - 1.0).abs() < 0.004 {
                self.zoom = goal;
            }
            if let Some((at, world)) = self.anchor {
                self.pos = world - (at - self.screen / 2.0) / self.zoom;
            }
        } else {
            self.anchor = None;
        }
        let kept = self.fit(self.pos);
        if kept.x != self.pos.x {
            self.vel.x = 0.0;
        }
        if kept.y != self.pos.y {
            self.vel.y = 0.0;
        }
        self.pos = kept;

        self.trauma = (self.trauma - dt * 1.6).max(0.0);
        let s = self.trauma * self.trauma * 9.0;
        let step = (self.time * 32.0) as i32;
        self.shake = Vector2::new(hashf(step, 0, 1) - 0.5, hashf(step, 1, 1) - 0.5) * s;
    }

    pub fn transform(&self) -> Transform2D {
        let origin = (self.screen / 2.0 - self.pos * self.zoom + self.shake) * self.stretch;
        let origin = origin.round() / self.stretch;
        Transform2D::from_cols(Vector2::new(self.zoom, 0.0), Vector2::new(0.0, self.zoom), origin)
    }

    pub fn to_world(&self, screen: Vector2) -> Vector2 {
        (screen - self.transform().origin) / self.zoom
    }

    /// Visible area in art pixels.
    pub fn view(&self) -> Rect2 {
        Rect2::new(self.to_world(Vector2::ZERO), self.screen / self.zoom)
    }

    /// Nearest position that lands on a whole window pixel.
    pub fn snap(&self, v: f32) -> f32 {
        let k = self.zoom * self.stretch;
        (v * k).round() / k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_settles_on_whole_pixels_and_keeps_the_anchor() {
        let mut c = Camera {
            pos: Vector2::new(2000.0, 2000.0),
            ..Default::default()
        };
        let screen = Vector2::new(1280.0, 720.0);
        for stretch in [1.0, 1.5, 1.25] {
            c.update(0.016, screen, stretch, Vector2::ZERO);
            for _ in 0..200 {
                c.update(0.016, screen, stretch, Vector2::ZERO);
            }
            let at = Vector2::new(300.0, 200.0);
            let before = c.to_world(at);
            c.zoom_by(1, at);
            for _ in 0..200 {
                c.update(0.016, screen, stretch, Vector2::ZERO);
            }
            assert!(((c.zoom * stretch).round() - c.zoom * stretch).abs() < 1e-3);
            assert!((c.to_world(at) - before).length() < 1.0);
            c.zoom_by(-1, at);
        }
    }

    #[test]
    fn moving_the_camera_interrupts_a_zoom() {
        let screen = Vector2::new(1280.0, 720.0);
        let moves: [fn(&mut Camera, Vector2); 3] = [
            |c, to| c.jump(to),
            |c, to| c.go_to(to),
            |c, to| c.drag((c.pos - to) * c.zoom, 0.016),
        ];
        for go in moves {
            let mut c = Camera::default();
            c.jump(Vector2::new(1000.0, 1000.0));
            c.update(0.016, screen, 1.0, Vector2::ZERO);
            c.zoom_by(1, Vector2::new(300.0, 200.0));
            c.update(0.016, screen, 1.0, Vector2::ZERO);
            let to = Vector2::new(3000.0, 3000.0);
            go(&mut c, to);
            c.vel = Vector2::ZERO;
            for _ in 0..60 {
                c.update(0.016, screen, 1.0, Vector2::ZERO);
            }
            assert!((c.pos - to).length() < 1.0, "{}", c.pos);
        }
    }

    #[test]
    fn view_stays_on_the_map() {
        let mut c = Camera::default();
        c.set_map(64, 64);
        c.jump(Vector2::new(-500.0, 9000.0));
        c.update(0.016, Vector2::new(1280.0, 720.0), 1.0, Vector2::ZERO);
        let v = c.view();
        assert!(v.position.x >= -1.0 && v.end().y <= 64.0 * T + 1.0);
        // That is as close to the corner as it gets.
        assert!(c.is_at(Vector2::new(0.0, 64.0 * T), T) && !c.is_at(Vector2::new(64.0 * T, 0.0), T));
    }
}
