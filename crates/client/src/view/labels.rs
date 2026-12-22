//! Text in the world: town names, other rulers' cursors, floating numbers. Drawn at the scale of the screen so it
//! stays crisp.

use super::{art::Art, camera::Camera, comfort, effects::Effects, ground::team_of, scene::T, util::ramp};
use crate::mirror::Mirror;
use godot::{
    classes::{Font, Node2D, RenderingServer, ResourceLoader, ThemeDb},
    prelude::*,
};
use hm_content::*;
use hm_protocol::*;

const FONT_DIR: &str = "res://assets/fonts/";
const INK: Color = Color::from_rgb(0.122, 0.106, 0.180);

pub struct Labels {
    node: Gd<Node2D>,
    font: Option<Gd<Font>>,
    size: i32,
}

struct Pen {
    rs: Gd<RenderingServer>,
    item: Rid,
    font: Gd<Font>,
    size: i32,
}

impl Pen {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        self.rs
            .canvas_item_add_rect(self.item, Rect2::new(Vector2::new(x, y), Vector2::new(w, h)), c);
    }
    fn width(&self, text: &str) -> f32 {
        self.font.get_string_size_ex(text).font_size(self.size).done().x
    }
    /// Outlined text centred on `x`, its baseline at `y`.
    fn text(&mut self, text: &str, x: f32, y: f32, c: Color) {
        let at = Vector2::new((x - self.width(text) / 2.0).round(), y.round());
        let ink = Color { a: c.a, ..INK };
        self.font
            .draw_string_outline_ex(self.item, at, text)
            .font_size(self.size)
            .size(4)
            .modulate(ink)
            .done();
        self.font
            .draw_string_ex(self.item, at, text)
            .font_size(self.size)
            .modulate(c)
            .done();
    }
}

impl Labels {
    pub fn new(parent: &mut Gd<Node2D>) -> Self {
        let node = Node2D::new_alloc();
        parent.add_child(&node);
        // The game's own theme font first, then anything in the font folder, then the engine's.
        let db = ThemeDb::singleton();
        let theme = db.get_project_theme();
        let themed = theme.as_ref().and_then(|t| t.get_default_font());
        let on_disk = || {
            let files = ResourceLoader::singleton().list_directory(FONT_DIR);
            let is_font = |f: &String| [".ttf", ".otf", ".fnt", ".woff2"].iter().any(|e| f.ends_with(e));
            let names: Vec<String> = files.as_slice().iter().map(|f| f.to_string()).filter(is_font).collect();
            names
                .iter()
                .find_map(|f| try_load::<Font>(&format!("{FONT_DIR}{f}")).ok())
        };
        let size = theme
            .map(|t| t.get_default_font_size())
            .filter(|s| *s > 0)
            .unwrap_or(16);
        Self {
            node,
            font: themed.or_else(on_disk).or_else(|| db.get_fallback_font()),
            size,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        m: &Mirror,
        cam: &Camera,
        fx: &Effects,
        art: &Art,
        hovered: Option<BuildingId>,
        tag: &Option<(Vector2, String)>,
    ) {
        let Some(font) = self.font.clone() else { return };
        let size = (self.size as f32 * comfort::text_scale()).round() as i32;
        // Undo only the zoom. The renderer rounds a node's origin to whole art pixels, so one that cancelled the
        // camera's position would make the text wobble against the map.
        let k = 1.0 / cam.zoom;
        self.node.set_transform(Transform2D::from_cols(
            Vector2::new(k, 0.0),
            Vector2::new(0.0, k),
            Vector2::ZERO,
        ));
        let on_map = |at: Vector2| at * cam.zoom;
        let mut pen = Pen {
            rs: RenderingServer::singleton(),
            item: self.node.get_canvas_item(),
            font,
            size,
        };
        pen.rs.canvas_item_clear(pen.item);
        let view = cam.view().grow(5.0 * T);
        let banner = |team: u8, shade: usize| art.banners()[(team as usize).min(16)][shade];

        if let Some((at, name)) = tag {
            let p = on_map(*at);
            pen.text(name, p.x, p.y, Color::from_rgb(0.988, 0.972, 0.909));
        }
        for b in m.buildings.values().filter(|b| b.kind == BuildingKind::TownCenter) {
            let at = Vector2::new(b.at.x as f32 + 1.5, b.at.y as f32) * T;
            let Some(name) = b.name.as_ref().filter(|n| !n.is_empty() && view.contains_point(at)) else {
                continue;
            };
            if m.sight_at(b.at) == Sight::Unknown {
                continue;
            }
            // Without its colours, a plate still says whose side a town is on.
            let relation = m.civ(b.owner).filter(|_| Some(b.owner) != m.my_civ).map(|c| c.relation);
            let marked = match relation.filter(|_| comfort::marks()) {
                Some(Relation::War) => format!("x {name} x"),
                Some(Relation::Allied) => format!("+ {name} +"),
                _ => name.clone(),
            };
            let name = &marked;
            let team = team_of(m, Some(b.owner));
            let p = on_map(at + Vector2::new(0.0, 3.0 * T + 5.0));
            let (w, h) = ((pen.width(name) + 22.0).round(), size as f32 + 8.0);
            let (x, y) = ((p.x - w / 2.0).round(), p.y.round());
            let a = if hovered == Some(b.id) { 1.0 } else { 0.86 };
            let cloth = |shade| Color {
                a,
                ..banner(team, shade)
            };
            // A small nameplate: ink edge, banner cloth, lighter hem and tails.
            pen.rect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, Color { a, ..INK });
            pen.rect(x, y, w, h, cloth(1));
            pen.rect(x, y, w, 2.0, cloth(2));
            pen.rect(x, y, 5.0, h, cloth(2));
            pen.rect(x + w - 5.0, y, 5.0, h, cloth(2));
            pen.text(
                name,
                p.x,
                y + h / 2.0 + size as f32 * 0.36,
                Color::from_rgb(0.99, 0.97, 0.91),
            );
        }

        for t in fx.texts.iter().filter(|t| view.contains_point(t.at)) {
            let p = on_map(t.at);
            pen.text(
                &t.text,
                p.x,
                p.y,
                Color {
                    a: 1.0 - ramp(0.8, 1.3, t.age),
                    ..t.color
                },
            );
        }
        for g in &fx.pings {
            let p = on_map(g.at);
            pen.text(
                &g.from,
                p.x,
                p.y + 26.0,
                Color {
                    a: 1.0 - ramp(3.4, 4.0, g.age),
                    ..banner(g.team, 3)
                },
            );
        }
        let team = team_of(m, m.my_civ);
        for (_, name, at) in &m.cursors {
            let p = on_map(Vector2::new(at.x, at.y) * T).round();
            // A little arrow in the realm's colour.
            for i in 0..8 {
                pen.rect(p.x - 2.0, p.y + i as f32 * 2.0 - 2.0, i as f32 * 2.0 + 4.0, 6.0, INK);
            }
            for i in 0..8 {
                pen.rect(p.x, p.y + i as f32 * 2.0, i as f32 * 2.0, 2.0, banner(team, 3));
            }
            pen.text(name, p.x + 12.0 + pen.width(name) / 2.0, p.y + 32.0, banner(team, 3));
        }
    }
}
