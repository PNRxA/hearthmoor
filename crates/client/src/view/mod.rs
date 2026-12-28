//! `WorldView`: draws the whole world and turns mouse and keys into orders. See docs/ARCHITECTURE.md.
//!
//! | module | job |
//! |---|---|
//! | `stage` | owns everything below and runs a frame |
//! | `art` | packs all atlases into one sheet, with placeholders for what is missing |
//! | `wardrobe` | loads the art and prepares the shaders while the title screen is up |
//! | `batch` | sprite batches, one draw call each |
//! | `ground` | per-tile textures for the terrain and fog shaders, light map, minimap |
//! | `pane` | draws the ground and the fog once per art pixel |
//! | `sky` | time of day, season, weather |
//! | `scene`, `units`, `ships`, `ambient`, `effects`, `labels` | what is drawn on top |
//! | `street` | the people of the towns, on their real errands |
//! | `camera`, `input`, `placement`, `preview`, `overlay` | what the player does |
//! | `advice` | where a building would do well |
//! | `earshot` | what there is to hear where the camera is |
//! | `comfort` | reduced motion and flashing, colours for the colour-blind: ask it anywhere |

mod advice;
mod ambient;
mod art;
mod batch;
mod camera;
pub mod comfort;
mod earshot;
mod editing;
mod effects;
#[cfg(feature = "fixture")]
mod fixture;
#[cfg(feature = "fixture")]
mod fixture_wild;
#[cfg(feature = "fixture")]
pub use fixture_wild::rule as rule_fixture;
mod ground;
mod input;
mod labels;
mod life;
mod overlay;
mod pad;
mod pane;
pub mod perf;
mod placement;
mod preview;
mod road;
mod scene;
mod ships;
mod sky;
mod stage;
mod street;
mod units;
mod util;
mod wardrobe;
mod wild;

use crate::{
    dict::{dict_of, shown},
    game_client::GameClient,
    mirror::mirror,
};
use art::Loader;
pub use art::terrain_color;
use godot::{
    classes::{INode2D, Input, InputEvent, Node2D, Texture2D},
    global::MouseButton,
    prelude::*,
};
use hm_content::*;
use hm_protocol::*;
use input::{Event, Mode, Selection};
use overlay::Overlay;
use scene::T;
use stage::{Quality, Stage, Window};
pub use wardrobe::Wardrobe;

#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct WorldView {
    stage: Option<Stage>,
    base: Base<Node2D>,
}

fn vec2i(t: TilePos) -> Vector2i {
    Vector2i::new(t.x as i32, t.y as i32)
}

#[godot_api]
impl INode2D for WorldView {
    fn ready(&mut self) {
        let mut me = self.to_gd().upcast::<Node2D>();
        let art = match self.game().and_then(|g| g.try_cast::<GameClient>().ok()) {
            Some(mut game) => {
                let mut game = game.bind_mut();
                let usual = game.wardrobe.finish();
                let looks = game.looks.clone();
                let plain = looks.buildings.is_empty() && looks.units.is_empty() && looks.repainted.is_empty();
                if plain { usual } else { usual.dressed(&looks) }
            }
            None => Loader::default().finish(),
        };
        self.stage = Some(Stage::new(&mut me, art));
        // Pings arrive as a signal of the GameClient autoload, when there is one.
        if let Some(mut game) = self.game()
            && game.has_signal("map_ping")
        {
            let on_ping = self.to_gd().callable("show_ping");
            game.connect("map_ping", &on_ping);
        }
    }

    fn exit_tree(&mut self) {
        if let Some(mut v) = self.base().get_viewport() {
            v.set_canvas_transform(Transform2D::IDENTITY);
        }
    }

    fn process(&mut self, delta: f64) {
        let _span = perf::span("view");
        let window = {
            let _span = perf::span("view.window");
            self.window()
        };
        let Some(stage) = &mut self.stage else { return };
        let input = Input::singleton();
        stage.controls.held.retain(|k| input.is_physical_key_pressed(k.0));
        // Two keys for the same direction do not push twice as hard.
        let toward = |way: Vector2| f32::from(stage.controls.held.iter().any(|k| k.1 == way));
        let push = Vector2::new(
            toward(Vector2::RIGHT) - toward(Vector2::LEFT),
            toward(Vector2::DOWN) - toward(Vector2::UP),
        );
        stage.check_buttons(
            input.is_mouse_button_pressed(MouseButton::LEFT),
            input.is_mouse_button_pressed(MouseButton::MIDDLE),
        );
        let shown = {
            let m = mirror();
            let mut m = m.borrow_mut();
            stage.frame(&mut m, (delta as f32).min(0.1), &Window { push, ..window })
        };
        if !shown {
            stage.ground.rest();
        }
        let span = perf::span("view.show");
        let transform = stage.camera.transform();
        if let Some(mut v) = self.base().get_viewport() {
            v.set_canvas_transform(transform);
        }
        if self.base().is_visible() != shown {
            self.base_mut().set_visible(shown);
        }
        drop(span);
        let _span = perf::span("view.events");
        self.emit_events();
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        let Some(stage) = &mut self.stage else { return };
        let used = {
            let m = mirror();
            let mut m = m.borrow_mut();
            m.map_w > 0 && stage.input(&mut m, &event)
        };
        if used && let Some(mut v) = self.base().get_viewport() {
            v.set_input_as_handled();
        }
        self.emit_events();
    }
}

#[godot_api]
impl WorldView {
    /// `{type:"none"|"building"|"units"|"person"|"tile", ids: PackedInt32Array, tile: Vector2i}`
    #[signal]
    fn selection_changed(sel: VarDictionary);
    /// "" when back to selecting; otherwise "place:<kind>", "road", "remove_road", "wall", "demolish", "paint" or
    /// "target:<purpose>".
    #[signal]
    fn mode_changed(mode: GString);
    #[signal]
    fn placement_info(valid: bool, reason: GString, detail: GString);
    /// `{tile, sight:0..2, terrain, feature, road, owner, building, unit, person}`; ids are -1 when absent.
    #[signal]
    fn hover_changed(info: VarDictionary);
    /// Something was heard: a sound effect id and where, in tiles.
    #[signal]
    fn sound(id: GString, at: Vector2);
    #[signal]
    fn target_picked(tile: Vector2i, unit: i64, building: i64);

    #[func]
    fn begin_placement(&mut self, kind_id: GString) {
        match BuildingKind::from_id(&kind_id.to_string()) {
            Some(BuildingKind::Wall) => self.set_mode(Mode::Wall),
            Some(k) => self.set_mode(Mode::Place(k)),
            None => godot_warn!("unknown building kind '{kind_id}'"),
        }
    }

    #[func]
    fn begin_road(&mut self, remove: bool) {
        self.set_mode(Mode::Road { remove });
    }

    #[func]
    fn begin_wall(&mut self) {
        self.set_mode(Mode::Wall);
    }

    #[func]
    fn begin_demolish(&mut self) {
        self.set_mode(Mode::Demolish);
    }

    /// Draws the map on the desk of the [`Workshop`](crate::workshop::Workshop), with whatever tool it has. The right mouse button
    /// says what lies on a tile, by `target_picked`.
    #[func]
    fn begin_paint(&mut self) {
        self.set_mode(Mode::Paint);
    }

    #[func]
    fn cancel_mode(&mut self) {
        self.set_mode(Mode::Select);
    }

    #[func]
    fn begin_target(&mut self, purpose: GString) {
        self.set_mode(Mode::Target(purpose.to_string()));
    }

    #[func]
    fn focus_tile(&mut self, tile: Vector2i) {
        if let Some(s) = &mut self.stage {
            s.fly_to((Vector2::new(tile.x as f32, tile.y as f32) + Vector2::ONE * 0.5) * T);
        }
    }

    #[func]
    fn focus_home(&mut self) {
        if let Some(s) = &mut self.stage {
            let home = s.home(&mirror().borrow());
            s.fly_to(home);
        }
    }

    /// Whether the camera is where `focus_home` takes it, give or take a few tiles.
    #[func]
    fn is_home(&self) -> bool {
        (self.stage.as_ref()).is_some_and(|s| s.camera.is_at(s.home(&mirror().borrow()), 7.0 * T))
    }

    #[func]
    fn select_units(&mut self, ids: PackedInt32Array) {
        self.select(Selection::Units(
            ids.as_slice().iter().map(|i| UnitId(*i as u32)).collect(),
        ));
    }

    #[func]
    fn select_building(&mut self, id: i64) {
        self.select(Selection::Buildings(vec![BuildingId(id as u32)]));
    }

    /// Somebody who lives in a town, in the street or not.
    #[func]
    fn select_person(&mut self, id: i64) {
        self.select(Selection::Person(PersonId(id as u32)));
    }

    /// Where somebody is walking right now, in tiles, or (-1, -1) if they are not to be seen.
    #[func]
    fn person_spot(&self, id: i64) -> Vector2 {
        let spot = self.stage.as_ref().and_then(|s| s.street.find(PersonId(id as u32)));
        spot.map_or(-Vector2::ONE, |s| s / T)
    }

    #[func]
    fn clear_selection(&mut self) {
        self.select(Selection::None);
    }

    /// One pixel per tile. The same texture is updated in place until the next session.
    #[func]
    fn minimap_texture(&self) -> Option<Gd<Texture2D>> {
        self.stage.as_ref().map(|s| s.ground.minimap().upcast())
    }

    /// Visible area in tiles.
    #[func]
    fn camera_rect(&self) -> Rect2 {
        let v = self.stage.as_ref().map(|s| s.camera.view()).unwrap_or_default();
        Rect2::new(v.position / T, v.size / T)
    }

    /// What there is to hear in the visible area, see docs/ARCHITECTURE.md.
    #[func]
    fn earshot(&self) -> VarDictionary {
        let area = self.camera_rect();
        let e = earshot::listen(&mirror().borrow(), area);
        let mut places = VarDictionary::new();
        for (kind, near) in e.places {
            places.set(kind, near);
        }
        dict_of! { "water": e.water, "woods": e.woods, "sand": e.sand, "snow": e.snow, "places": places }
    }

    #[func]
    fn set_overlay(&mut self, name: GString) {
        match (Overlay::parse(&name.to_string()), &mut self.stage) {
            (Some(o), Some(s)) => s.set_overlay(o),
            _ => godot_warn!("unknown overlay '{name}'"),
        }
    }

    #[func]
    fn set_option(&mut self, name: GString, value: Variant) {
        let Some(s) = &mut self.stage else { return };
        if name == "quality" {
            match Quality::parse(&value.to_string()) {
                Some(q) => s.options.quality = q,
                None => godot_warn!("unknown quality '{value}'"),
            }
            return;
        }
        if name == "palette" {
            match comfort::Palette::parse(&value.to_string()) {
                Some(p) => comfort::set_palette(p),
                None => godot_warn!("unknown palette '{value}'"),
            }
            s.repaint();
            return;
        }
        if name == "text_size" {
            comfort::set_text_scale(value.try_to::<f64>().unwrap_or(1.0) as f32);
            return;
        }
        let on = value.booleanize();
        match name.to_string().as_str() {
            "edge_scroll" => s.options.edge_scroll = on,
            "screen_shake" => s.options.screen_shake = on,
            "weather" => s.options.weather = on,
            "grid" => s.options.grid = on,
            "show_health" => s.options.show_health = on,
            "tap_drag" => s.controls.tap_drag = on,
            "reduced_motion" => comfort::set_motion(on),
            "reduced_flashing" => comfort::set_flashing(on),
            "markers" => {
                comfort::set_marks(on);
                s.overlay_changed();
            }
            _ => godot_warn!("unknown option '{name}'"),
        }
    }

    // A gamepad has a cursor of its own on the map. `MapPad` in the interface decides which button does what.

    /// Shows the cursor of a gamepad instead of following the mouse, or the other way round.
    #[func]
    fn set_pad(&mut self, on: bool) {
        if let Some(s) = &mut self.stage {
            s.use_pad(&mirror().borrow(), on);
        }
        self.emit_events();
    }

    /// The stick, up to 1 in length, every frame.
    #[func]
    fn pad_push(&mut self, dir: Vector2) {
        if let Some(s) = &mut self.stage {
            s.push_pad(dir);
        }
    }

    /// What the left mouse button does: selects, builds, or begins and ends a line.
    #[func]
    fn pad_press(&mut self, down: bool) {
        if let Some(s) = &mut self.stage {
            s.press_pad(&mut mirror().borrow_mut(), down);
        }
        self.emit_events();
    }

    /// What the right mouse button does to whoever is selected.
    #[func]
    fn pad_order(&mut self) {
        if let Some(s) = &mut self.stage {
            s.order_pad(&mut mirror().borrow_mut());
        }
        self.emit_events();
    }

    /// Spans a selection box while held. A tap selects every soldier in view.
    #[func]
    fn pad_box(&mut self, down: bool) {
        if let Some(s) = &mut self.stage {
            s.box_pad(&mut mirror().borrow_mut(), down);
        }
        self.emit_events();
    }

    /// Moves the cursor by whole tiles.
    #[func]
    fn pad_nudge(&mut self, by: Vector2i) {
        if let Some(s) = &mut self.stage {
            s.nudge_pad(&mirror().borrow(), by);
        }
        self.emit_events();
    }

    /// Zooms around the cursor.
    #[func]
    fn pad_zoom(&mut self, steps: i32) {
        if let Some(s) = &mut self.stage {
            let at = s.controls.mouse;
            s.camera.zoom_by(steps, at);
        }
    }

    /// Forgets a line or box that was begun. False if there was none.
    #[func]
    fn pad_cancel(&mut self) -> bool {
        (self.stage.as_mut()).is_some_and(|s| s.controls.drop_line())
    }

    /// One end of a road or wall has been set.
    #[func]
    fn pad_drawing(&self) -> bool {
        (self.stage.as_ref()).is_some_and(|s| s.controls.drawing())
    }

    /// Where the cursor is, in tiles. With a mouse, what it points at.
    #[func]
    fn pad_tile(&self) -> Vector2 {
        let at = (self.stage.as_ref()).map_or(Vector2::ZERO, |s| s.camera.to_world(s.controls.mouse));
        at / T
    }

    /// Where the cursor is on the screen, in canvas units.
    #[func]
    fn pad_screen(&self) -> Vector2 {
        self.stage.as_ref().map_or(Vector2::ZERO, |s| s.controls.mouse)
    }

    /// Begins a selection box at the pointer. The next click ends it, so nothing has to be held.
    #[func]
    fn begin_box(&mut self) {
        self.set_mode(Mode::Select);
        if let Some(s) = &mut self.stage
            && let Some(tile) = s.controls.hover.tile
        {
            s.controls.start_box(tile);
        }
    }

    /// Zoom level, 1 to 5.
    #[func]
    fn set_zoom_level(&mut self, level: i32) {
        if let Some(s) = &mut self.stage {
            s.camera.set_level(level);
        }
    }

    #[func]
    fn zoom_level(&self) -> i32 {
        self.stage.as_ref().map_or(3, |s| s.camera.level())
    }

    /// Where `trader` had better start a route to the building `goal`: one of our places of trade, or -1.
    #[func]
    fn route_start(&self, trader: i64, goal: i64) -> i64 {
        let m = mirror();
        let m = m.borrow();
        let trader = m.units.get(&UnitId(trader as u32)).map(|t| &t.view);
        let goal = m.buildings.get(&BuildingId(goal as u32));
        let start = trader
            .zip(goal)
            .and_then(|(u, b)| input::route_start(&m, u.pos, u.kind.is_ship(), b));
        start.map_or(-1, |b| i64::from(b.0))
    }

    /// A good place near our capital for a building of this kind, or (-1, -1): the north-west tile of its footprint.
    #[func]
    fn suggest_site(&self, kind_id: GString) -> Vector2i {
        let m = mirror();
        let m = m.borrow();
        let kind = BuildingKind::from_id(&kind_id.to_string());
        let found = kind.zip(self.stage.as_ref()).and_then(|(kind, s)| {
            let home = s.home(&m) / T;
            advice::site(&m, &s.ground, kind, Pos::new(home.x, home.y))
        });
        found.map_or(Vector2i::new(-1, -1), vec2i)
    }

    /// Raiders and pirates that are in sight, the nearest to our capital first.
    #[func]
    fn foes_in_sight(&self) -> PackedInt32Array {
        let m = mirror();
        let m = m.borrow();
        let home = self.stage.as_ref().map_or(Vector2::ZERO, |s| s.home(&m)) / T;
        let mut foes: Vec<_> = (m.units.values())
            .filter(|u| u.view.owner.is_none())
            .map(|u| (Pos::new(home.x, home.y).dist(u.view.pos), u.view.id.0 as i32))
            .collect();
        foes.sort_by(|a, b| a.0.total_cmp(&b.0));
        foes.into_iter().map(|f| f.1).collect::<Vec<_>>().into()
    }

    /// Flashes a marker on the map. Connected to `GameClient.map_ping`.
    #[func]
    fn show_ping(&mut self, from: GString, color: i64, at: Vector2) {
        if let Some(s) = &mut self.stage {
            s.effects
                .ping(Pos::new(at.x, at.y), color.clamp(0, 15) as u8, from.to_string());
        }
    }

    fn game(&self) -> Option<Gd<Node>> {
        self.base().get_node_or_null("/root/Game")
    }

    fn set_mode(&mut self, mode: Mode) {
        if let Some(s) = &mut self.stage {
            s.controls.set_mode(mode);
        }
        self.emit_events();
    }

    fn select(&mut self, sel: Selection) {
        if let Some(s) = &mut self.stage {
            s.controls.select(sel);
        }
        self.emit_events();
    }

    fn window(&self) -> Window {
        let size = self.base().get_viewport_rect().size;
        let win = self.base().get_window();
        let real = win.as_ref().map_or(size.x, |w| w.get_size().x as f32);
        Window {
            size,
            stretch: if size.x > 0.0 { real / size.x } else { 1.0 },
            mouse: self
                .base()
                .get_viewport()
                .map_or(Vector2::ZERO, |v| v.get_mouse_position()),
            focused: win.is_some_and(|w| w.has_focus()),
            push: Vector2::ZERO,
        }
    }

    /// Emits what piled up. Nothing may be borrowed here: handlers are free to call back in.
    fn emit_events(&mut self) {
        let Some(events) = self.stage.as_mut().map(|s| s.take_events()) else {
            return;
        };
        let heard = self.stage.as_mut().map(|s| std::mem::take(&mut s.sounds));
        for (id, at) in heard.into_iter().flatten() {
            self.signals().sound().emit(&GString::from(id), at / T);
        }
        for e in events {
            match e {
                Event::Selection => {
                    let d = self.selection_info();
                    self.signals().selection_changed().emit(&d);
                }
                Event::Hover => {
                    let d = self.hover_info();
                    self.signals().hover_changed().emit(&d);
                }
                Event::Mode(name) => self.signals().mode_changed().emit(&GString::from(&name)),
                Event::Placement(v) => {
                    self.signals()
                        .placement_info()
                        .emit(v.ok, &shown(&v.reason), &shown(&v.detail));
                }
                Event::Target { tile, unit, building } => {
                    self.signals().target_picked().emit(vec2i(tile), unit, building);
                }
                Event::Ping(p) => {
                    if let Some(mut game) = self.game()
                        && game.has_method("ping_map")
                    {
                        game.call("ping_map", vslice![Vector2::new(p.x, p.y)]);
                    }
                }
            }
        }
    }

    fn selection_info(&self) -> VarDictionary {
        let sel = self
            .stage
            .as_ref()
            .map(|s| s.controls.selection.clone())
            .unwrap_or_default();
        let mut tile = Vector2i::new(-1, -1);
        let (kind, ids): (&str, Vec<i32>) = match sel {
            Selection::None => ("none", vec![]),
            Selection::Buildings(b) => ("building", b.iter().map(|b| b.0 as i32).collect()),
            Selection::Units(u) => ("units", u.iter().map(|u| u.0 as i32).collect()),
            Selection::Person(p) => ("person", vec![p.0 as i32]),
            Selection::Tile(t) => {
                tile = vec2i(t);
                ("tile", vec![])
            }
        };
        vdict! { "type" => kind, "ids" => &PackedInt32Array::from(ids), "tile" => tile }
    }

    fn hover_info(&self) -> VarDictionary {
        let h = self.stage.as_ref().map(|s| s.controls.hover).unwrap_or_default();
        let m = mirror();
        let m = m.borrow();
        let known = h.tile.and_then(|t| m.tile(t));
        vdict! {
            "tile" => h.tile.map_or(Vector2i::new(-1, -1), vec2i),
            "sight" => h.tile.map_or(0, |t| m.sight_at(t) as i32),
            "terrain" => known.map_or("", |t| t.terrain.id()),
            "cover" => known.map_or("", |t| t.cover.id()),
            "feature" => known.map_or("", |t| t.feature.id()),
            "road" => known.is_some_and(|t| t.road),
            "owner" => known.and_then(|t| t.owner).map_or(-1, |o| o.0 as i64),
            "building" => h.building.map_or(-1, |b| b.0 as i64),
            "unit" => h.unit.map_or(-1, |u| u.0 as i64),
            "person" => h.person.map_or(-1, |p| p.0 as i64),
        }
    }
}
