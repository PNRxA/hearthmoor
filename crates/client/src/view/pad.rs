//! The cursor of a gamepad: a place in the world that a stick pushes around, with the camera following. It holds on to squads
//! and buildings when the stick is let go, and stands in for the mouse everywhere else.

use super::{
    input::{Mode, Selection},
    scene::T,
    stage::Stage,
};
use crate::mirror::Mirror;
use godot::builtin::{Vector2, Vector2i};

/// How fast the stick moves the cursor, in canvas units a second, and how much faster after a moment at full tilt.
const SPEED: f32 = 560.0;
const HURRY: f32 = 1.9;
/// A squad this near, in canvas units, catches the cursor.
const REACH: f32 = 26.0;

#[derive(Default)]
pub struct PadCursor {
    pub on: bool,
    /// In art pixels.
    pub at: Vector2,
    push: Vector2,
    /// For how long the stick has been all the way over, and for how long it has been at rest.
    haste: f32,
    rest: f32,
    /// Where a selection box began.
    pub corner: Option<Vector2>,
    /// How far the cursor went since then, in canvas units.
    way: f32,
}

impl Stage {
    /// Puts the cursor into the middle of the view, or puts it away.
    pub fn use_pad(&mut self, m: &Mirror, on: bool) {
        if self.controls.pad.on != on {
            self.controls.drop_line();
            self.controls.pad = PadCursor {
                on,
                at: self.camera.pos,
                ..Default::default()
            };
            self.settle_cursor(m);
        }
    }

    pub fn push_pad(&mut self, dir: Vector2) {
        self.controls.pad.push = dir.limit_length(Some(1.6));
    }

    /// The cursor goes where the camera is sent.
    pub fn send_pad(&mut self, to: Vector2) {
        self.controls.pad.at = to;
        self.controls.pad.rest = 1.0;
    }

    /// The cursor never leaves the map.
    fn settle_cursor(&mut self, m: &Mirror) {
        let at = self.controls.pad.at;
        let max = Vector2::new(f32::from(m.map_w), f32::from(m.map_h)) * T - Vector2::ONE;
        self.controls.pad.at = at.coord_max(Vector2::ZERO).coord_min(max.coord_max(Vector2::ZERO));
    }

    /// Moves the cursor and the camera, and then points the "mouse" at it.
    pub fn move_pad(&mut self, m: &Mirror, dt: f32) {
        if !self.controls.pad.on {
            return;
        }
        let push = self.controls.pad.push;
        let zoom = self.camera.zoom;
        if push != Vector2::ZERO {
            let pad = &mut self.controls.pad;
            pad.rest = 0.0;
            pad.haste = if push.length() > 0.92 { pad.haste + dt } else { 0.0 };
            let hurry = 1.0 + (HURRY - 1.0) * ((pad.haste - 0.35) / 0.5).clamp(0.0, 1.0);
            // Slower over things one may want to stop at. Small pushes are for single tiles.
            let near = self.controls.hover.unit.is_some() || self.controls.hover.building.is_some();
            let grip = if near && pad.haste < 0.35 { 0.62 } else { 1.0 };
            let by = push * (0.35 + 0.65 * push.length().min(1.0)) * SPEED * hurry * grip * dt;
            pad.at += by / zoom;
            pad.way += by.length();
            self.settle_cursor(m);
            let at = self.controls.pad.at;
            self.camera.keep_near(at, dt);
        } else {
            self.controls.pad.haste = 0.0;
            self.controls.pad.rest += dt;
            if self.controls.pad.rest > 0.06 {
                self.rest_pad(dt);
            }
            if !self.camera.gliding() {
                let at = self.controls.pad.at;
                self.camera.keep_near(at, dt);
            }
        }
    }

    /// Holds on to a squad on the march or somebody in the street, or slides to the middle of the tile.
    fn rest_pad(&mut self, dt: f32) {
        let picks = matches!(self.controls.mode, Mode::Select | Mode::Target(_)) && self.controls.pad.corner.is_none();
        let at = self.controls.pad.at;
        let hover = self.controls.hover;
        let unit = hover.unit.and_then(|u| self.squads.map.get(&u)).map(|s| s.pos);
        // Whoever strolls by can be stopped and spoken to, instead of being chased down the street.
        let walker = || hover.person.and_then(|p| self.street.find(p));
        let near = |p: Vector2| (p - at).length() * self.camera.zoom < REACH;
        let to = match unit.or_else(walker).filter(|p| picks && near(*p)) {
            Some(p) => p,
            None => Vector2::new((at.x / T).floor() + 0.5, (at.y / T).floor() + 0.5) * T,
        };
        self.controls.pad.at = at.lerp(to, 1.0 - (-dt * 14.0).exp());
    }

    /// Once the camera has moved, the cursor is somewhere else on the screen.
    pub fn aim_pad(&mut self) {
        if !self.controls.pad.on {
            return;
        }
        self.controls.mouse = self.camera.to_screen(self.controls.pad.at);
        if let Some(corner) = self.controls.pad.corner {
            let corner = self.camera.to_screen(corner);
            self.controls.move_corner(corner);
        }
    }

    /// By whole tiles, for work that has to be exact.
    pub fn nudge_pad(&mut self, m: &Mirror, by: Vector2i) {
        let at = self.controls.pad.at / T;
        self.controls.pad.at = Vector2::new(at.x.floor() + 0.5 + by.x as f32, at.y.floor() + 0.5 + by.y as f32) * T;
        self.settle_cursor(m);
        self.controls.pad.rest = 0.0;
        self.aim_pad();
        self.update_hover(m);
    }

    /// The accept button. Lines take two presses, one for each end, and the next line begins where the last one stopped.
    pub fn press_pad(&mut self, m: &mut Mirror, down: bool) {
        self.aim_pad();
        self.update_hover(m);
        if self.controls.mode == Mode::Paint && !down {
            self.release_at(m);
            return;
        }
        let Some(tile) = self.controls.hover.tile.filter(|_| down) else {
            return;
        };
        self.controls.set_shift(false);
        match self.controls.mode.clone() {
            Mode::Road { .. } | Mode::Wall => {
                if self.controls.drawing() {
                    self.release_at(m);
                }
                if self.refused <= 0.0 {
                    self.press_at(m, tile);
                }
            }
            Mode::Place(kind) => {
                // Whoever builds one often wants another, unless there can only be one.
                self.controls.set_shift(kind.def().limit != 1 && !kind.is_wonder());
                self.press_at(m, tile);
                self.controls.set_shift(false);
            }
            Mode::Demolish => {
                self.controls.set_shift(true);
                self.press_at(m, tile);
                self.controls.set_shift(false);
            }
            Mode::Target(_) | Mode::Paint => self.press_at(m, tile),
            Mode::Select => {
                self.press_at(m, tile);
                self.release_at(m);
            }
        }
    }

    pub fn order_pad(&mut self, m: &mut Mirror) {
        self.aim_pad();
        self.update_hover(m);
        self.controls.set_ctrl(false);
        self.order(m);
    }

    /// Holding the button spans a box from here. A tap takes every soldier in view.
    pub fn box_pad(&mut self, m: &mut Mirror, down: bool) {
        self.aim_pad();
        self.update_hover(m);
        if down {
            self.controls.pad.corner = Some(self.controls.pad.at);
            self.controls.pad.way = 0.0;
            if let Some(tile) = self.controls.hover.tile {
                self.controls.start_box(tile);
            }
            return;
        }
        if self.controls.pad.corner.take().is_none() {
            return;
        }
        if self.controls.pad.way > 14.0 {
            self.release_at(m);
        } else {
            let view = self.camera.view();
            let army = self.army_in(m, view);
            if !army.is_empty() {
                self.controls.select(Selection::Units(army));
            }
        }
        self.controls.drop_line();
    }
}
