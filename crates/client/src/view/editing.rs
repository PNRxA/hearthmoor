//! Drawing on the map in the editor: strokes go to the desk of the workshop, and this shows where they would land.

use super::{
    batch::{Quad, Tint},
    effects::corners,
    input::{Controls, Event, Mode},
    placement::Verdict,
    scene::{Ctx, Layers, T, tile_px},
    stage::Stage,
};
use crate::{mirror::Mirror, workshop::desk::desk};
use godot::builtin::{Rect2, Vector2};
use hm_content::*;
use hm_mods::edit::{Editor, Symmetry, Tool};
use hm_protocol::*;
use hm_words::say;

/// Why this cannot be put down here. Whatever is there already can always be taken away again.
fn trouble(e: &Editor, tool: Tool, p: TilePos) -> Option<String> {
    let m = e.map();
    let there = match tool {
        Tool::Start => m.starts.contains(&p),
        Tool::Site(k) => m.sites.contains(&(k, p)),
        Tool::Herd(k) => m.herds.iter().any(|h| h.at == p && h.kind == k),
        _ => false,
    };
    if there || e.suits(tool, p) {
        return None;
    }
    Some(match tool {
        Tool::Start => say!("A town hall needs three by three tiles of open ground, four tiles from the edge"),
        Tool::Site(PoiKind::PirateCove) => say!("A pirate cove has to lie on the coast of the sea"),
        Tool::Site(_) => say!("Nobody could reach this place"),
        Tool::Herd(_) => say!("No animal can stand here"),
        Tool::Growth(..) => say!("This does not grow or lie on such ground"),
        _ => say!("This is not possible here"),
    })
}

impl Stage {
    /// Puts the tool down. False if it has nothing to do here, or if it is done already: what is put down once has no line that
    /// goes on until the next click.
    pub fn begin_stroke(&mut self, m: &mut Mirror, at: TilePos) -> bool {
        let desk = desk();
        let mut d = desk.borrow_mut();
        let tool = d.tool;
        let Some(e) = &d.editor else { return false };
        if trouble(e, tool, at).is_some() {
            self.refused = 0.3;
            self.sounds.push(("ui_error", tile_px(at)));
            return false;
        }
        d.edit(m, |e| e.press(tool, at));
        if !tool.is_broad() {
            d.edit(m, Editor::release);
        }
        tool.is_broad()
    }

    pub fn end_stroke(&mut self, m: &mut Mirror) {
        if let Some(to) = self.controls.hover.tile {
            desk().borrow_mut().edit(m, |e| e.drag(to));
        }
        desk().borrow_mut().edit(m, Editor::release);
    }

    /// Follows the pointer for as long as the button is down, and lets go when it no longer is, whoever swallowed the news of it.
    pub fn go_on_drawing(&mut self, m: &mut Mirror) {
        if self.controls.mode != Mode::Paint {
            return;
        }
        let desk = desk();
        let mut d = desk.borrow_mut();
        if d.editor.as_ref().and_then(Editor::began).is_none() {
            return;
        }
        if !self.controls.drawing() {
            d.edit(m, Editor::release);
        } else if let Some(to) = self.controls.hover.tile {
            d.edit(m, |e| e.drag(to));
        }
    }

    /// Asks what is under the pointer.
    pub fn look_under(&mut self) {
        if let Some(tile) = self.controls.hover.tile {
            self.controls.events.push(Event::Target {
                tile,
                unit: -1,
                building: -1,
            });
        }
    }
}

/// Tiles the tool would touch, their reflections, and the axes of these.
pub fn draw(c: &Ctx, s: &Controls, l: &mut Layers) -> Option<Verdict> {
    if s.mode != Mode::Paint {
        return None;
    }
    let desk = desk();
    let d = desk.borrow();
    let e = d.editor.as_ref()?;
    let m = e.map();
    let px = c.art.shapes.px;
    let line = (1.5 / c.cam.zoom).max(0.5);
    let (w, h) = (f32::from(m.w) * T, f32::from(m.h) * T);
    let mut rule = |x: f32, y: f32, w: f32, h: f32| l.top.push(Quad::rect(px, x, y, w, h, Tint::White).alpha(0.35));
    if matches!(e.symmetry, Symmetry::LeftRight | Symmetry::Both | Symmetry::Quarters) {
        rule((w - line) / 2.0, 0.0, line, h);
    }
    if matches!(
        e.symmetry,
        Symmetry::TopBottom | Symmetry::Both | Symmetry::Quarters | Symmetry::Turned
    ) {
        rule(0.0, (h - line) / 2.0, w, line);
    }
    // Animals keep out of sight behind trees, and on slow machines there are none.
    for h in m.herds.iter().filter(|h| c.view.contains_point(tile_px(h.at))) {
        corners(
            c.art,
            &mut l.top,
            Rect2::new(tile_px(h.at), Vector2::ONE * T),
            Tint::Warn,
            0.9,
        );
    }
    let at = s.hover.tile?;
    let why = trouble(e, d.tool, at);
    let tint = if why.is_none() { Tint::Good } else { Tint::Bad };
    let mut under = e.under(at, d.tool);
    if d.tool == Tool::Start {
        let hall = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (x, y)));
        under = hall
            .filter_map(|(x, y)| m.has(i32::from(at.x) + x, i32::from(at.y) + y))
            .collect();
    }
    if let (Tool::River, Some(from)) = (d.tool, e.began()) {
        let (a, b) = (from.center(), at.center());
        let n = a.dist(b).ceil().max(1.0);
        let on = |k: f32| Pos::new(a.x + (b.x - a.x) * k / n, a.y + (b.y - a.y) * k / n).tile();
        under.extend((0..=n as u32).map(|k| on(k as f32)));
        under.sort_unstable_by_key(|p| (p.y, p.x));
        under.dedup();
    }
    for p in under {
        for (i, q) in e.symmetry.images(p, m.w, m.h).into_iter().enumerate() {
            let at = tile_px(q);
            if c.view.grow(T).contains_point(at) {
                let alpha = if i == 0 { 0.36 } else { 0.2 };
                l.top.push(Quad::rect(px, at.x, at.y, T, T, tint).alpha(alpha));
            }
        }
    }
    if !s.pad.on {
        corners(
            c.art,
            &mut l.top,
            Rect2::new(tile_px(at), Vector2::ONE * T),
            Tint::White,
            0.8,
        );
    }
    Some(Verdict {
        ok: why.is_none(),
        reason: why.unwrap_or_default(),
        detail: String::new(),
    })
}
