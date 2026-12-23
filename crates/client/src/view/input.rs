//! Selection, orders and placement: everything the player does to the world with mouse and keys.

use super::{
    effects::MarkerKind,
    pad::PadCursor,
    placement::{self, Verdict},
    scene::{T, building_sprite, depth_of, tile_px},
    ships,
    stage::Stage,
    street,
};
use crate::mirror::Mirror;
use godot::{
    classes::{
        InputEvent, InputEventKey, InputEventMagnifyGesture, InputEventMouseButton, InputEventMouseMotion,
        InputEventPanGesture,
    },
    global::{Key, MouseButton},
    prelude::*,
};
use hm_content::*;
use hm_protocol::*;

/// Mouse travel, in canvas units, that turns a click into a drag.
const DRAG: f32 = 6.0;
const DOUBLE_CLICK: f32 = 0.32;
/// How far two fingers slide on a trackpad, or spread (as a logarithm), for one step of zoom.
const SLIDE_STEP: f32 = 2.5;
const SPREAD_STEP: f32 = 0.3;
/// Actions of the `InputMap` that move the camera, and where to.
const PANS: [(&str, f32, f32); 4] = [
    ("cam_left", -1.0, 0.0),
    ("cam_right", 1.0, 0.0),
    ("cam_up", 0.0, -1.0),
    ("cam_down", 0.0, 1.0),
];
/// Actions for the groups of squads.
const SLOTS: [&str; 9] = [
    "slot_1", "slot_2", "slot_3", "slot_4", "slot_5", "slot_6", "slot_7", "slot_8", "slot_9",
];

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Mode {
    #[default]
    Select,
    Place(BuildingKind),
    Road {
        remove: bool,
    },
    Wall,
    Demolish,
    Target(String),
    /// The map editor. See `editing`.
    Paint,
}

impl Mode {
    /// What `mode_changed` reports; empty when nothing special is going on.
    pub fn name(&self) -> String {
        match self {
            Mode::Select => String::new(),
            Mode::Place(k) => format!("place:{}", k.id()),
            Mode::Road { remove: false } => "road".into(),
            Mode::Road { remove: true } => "remove_road".into(),
            Mode::Wall => "wall".into(),
            Mode::Demolish => "demolish".into(),
            Mode::Target(p) => format!("target:{p}"),
            Mode::Paint => "paint".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Selection {
    #[default]
    None,
    Buildings(Vec<BuildingId>),
    Units(Vec<UnitId>),
    Person(PersonId),
    Tile(TilePos),
}

impl Selection {
    pub fn buildings(&self) -> &[BuildingId] {
        if let Selection::Buildings(b) = self { b } else { &[] }
    }
    pub fn units(&self) -> &[UnitId] {
        if let Selection::Units(u) = self { u } else { &[] }
    }
    pub fn person(&self) -> Option<PersonId> {
        if let Selection::Person(p) = self {
            Some(*p)
        } else {
            None
        }
    }
}

/// Signals to emit once every borrow has ended.
#[derive(Clone, Debug)]
pub enum Event {
    Selection,
    Mode(String),
    Placement(Verdict),
    Hover,
    Target {
        tile: TilePos,
        unit: i64,
        building: i64,
    },
    /// Alt-click: ask `GameClient` to ping the map.
    Ping(Pos),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hover {
    pub tile: Option<TilePos>,
    pub unit: Option<UnitId>,
    pub building: Option<BuildingId>,
    /// Somebody in the street. Only while selecting.
    pub person: Option<PersonId>,
}

#[derive(Default)]
pub struct Controls {
    pub mode: Mode,
    pub selection: Selection,
    pub hover: Hover,
    pub mouse: Vector2,
    /// Left button went down here (screen), over this tile.
    press: Option<(Vector2, TilePos)>,
    /// Middle button held: where the pointer was when the camera last followed it.
    panning: Option<Vector2>,
    /// Part of a zoom step made with a trackpad so far.
    zooming: f32,
    /// Pan keys that reached the world rather than a text field, and where they push.
    pub held: Vec<(Key, Vector2)>,
    groups: [Vec<UnitId>; 9],
    last_click: Option<(f32, Hover)>,
    last_group: Option<(f32, usize)>,
    shift: bool,
    ctrl: bool,
    verdict: Option<Verdict>,
    pub pad: PadCursor,
    /// Lines and boxes begin with one click and end with the next, for players who cannot drag.
    pub tap_drag: bool,
    /// The next click ends a box that began without one.
    boxing: bool,
    pub events: Vec<Event>,
}

impl Controls {
    /// The box being dragged out, in screen space.
    pub fn band(&self) -> Option<Rect2> {
        let (from, _) = self.press?;
        let dragging = self.mode == Mode::Select && (self.mouse - from).length() > DRAG;
        dragging.then(|| Rect2::from_position_end(from.coord_min(self.mouse), from.coord_max(self.mouse)))
    }

    /// Adds up small trackpad movements, and returns the whole zoom steps they make.
    fn zoom_steps(&mut self, by: f32) -> i32 {
        if self.zooming * by < 0.0 {
            self.zooming = 0.0;
        }
        self.zooming += by;
        let steps = self.zooming.trunc();
        self.zooming -= steps;
        steps as i32
    }

    pub fn set_shift(&mut self, on: bool) {
        self.shift = on;
    }

    pub fn set_ctrl(&mut self, on: bool) {
        self.ctrl = on;
    }

    /// A line of road or wall has been begun.
    pub fn drawing(&self) -> bool {
        self.press.is_some() && self.mode != Mode::Select
    }

    /// Whether what was begun goes on without a button being held.
    fn holds(&self) -> bool {
        self.pad.on || self.boxing || self.tap_drag && self.drawing()
    }

    /// Begins a box under the pointer that the next click, or the button of a gamepad, will end.
    pub fn start_box(&mut self, tile: TilePos) {
        self.press = Some((self.mouse, tile));
        self.boxing = true;
    }

    pub fn move_corner(&mut self, to: Vector2) {
        if let Some(p) = &mut self.press {
            p.0 = to;
        }
    }

    /// Forgets a line or a box that was begun. True if there was one.
    pub fn drop_line(&mut self) -> bool {
        self.boxing = false;
        self.pad.corner = None;
        self.press.take().is_some()
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.drop_line();
        self.verdict = None;
        if self.mode != mode {
            self.events.push(Event::Mode(mode.name()));
            self.mode = mode;
        }
    }

    pub fn select(&mut self, s: Selection) {
        let s = match s {
            Selection::Buildings(b) if b.is_empty() => Selection::None,
            Selection::Units(u) if u.is_empty() => Selection::None,
            s => s,
        };
        if s != self.selection {
            self.selection = s;
            self.events.push(Event::Selection);
        }
    }

    /// Drops things that died or vanished.
    pub fn prune(&mut self, m: &Mirror) {
        let kept = match &self.selection {
            Selection::Buildings(b) => {
                Selection::Buildings(b.iter().copied().filter(|b| m.buildings.contains_key(b)).collect())
            }
            Selection::Units(u) => Selection::Units(u.iter().copied().filter(|u| m.units.contains_key(u)).collect()),
            _ => return,
        };
        self.select(kept);
    }

    pub fn report(&mut self, v: Verdict) {
        if self.verdict.as_ref() != Some(&v) {
            self.events.push(Event::Placement(v.clone()));
            self.verdict = Some(v);
        }
    }
}

fn hostile(m: &Mirror, owner: Option<CivId>) -> bool {
    match owner {
        None => true,
        Some(o) => Some(o) != m.my_civ && m.civ(o).is_some_and(|c| c.relation == Relation::War),
    }
}

fn mine(m: &Mirror, u: UnitId) -> bool {
    m.units
        .get(&u)
        .is_some_and(|t| t.view.owner.is_some() && t.view.owner == m.my_civ)
}

fn kind_of(m: &Mirror, u: UnitId) -> Option<UnitKind> {
    m.units.get(&u).map(|t| t.view.kind)
}

/// Where goods can be carried to and from.
fn trades(k: BuildingKind) -> bool {
    matches!(
        k,
        BuildingKind::TownCenter | BuildingKind::Market | BuildingKind::Dock | BuildingKind::TradingPost
    )
}

/// Routes shorter than this are refused by the server.
const MIN_ROUTE: f32 = 12.0;

/// The place of ours from which a trader at `here` should start a route to `goal`: the nearest finished one, unless it
/// is too close to the goal, and for ships only docks on the same water.
pub fn route_start(m: &Mirror, here: Pos, by_sea: bool, goal: &BuildingView) -> Option<BuildingId> {
    let mid = |b: &BuildingView| {
        let half = b.kind.def().size as f32 / 2.0;
        Pos::new(f32::from(b.at.x) + half, f32::from(b.at.y) + half)
    };
    let sea = by_sea.then(|| ships::waters(m, here));
    let stop = |b: &&BuildingView| match &sea {
        Some(sea) => b.kind == BuildingKind::Dock && ships::on_waters(m, sea, b),
        None => trades(b.kind),
    };
    let key = |b: &BuildingView| (mid(b).dist(mid(goal)) < MIN_ROUTE, mid(b).dist(here));
    (m.buildings.values())
        .filter(|b| Some(b.owner) == m.my_civ && b.id != goal.id)
        .filter(|b| !matches!(b.state, BuildingState::Constructing(_)))
        .filter(stop)
        .min_by(|a, b| {
            let ((x, d), (y, e)) = (key(a), key(b));
            x.cmp(&y).then(d.total_cmp(&e)).then(a.id.cmp(&b.id))
        })
        .map(|b| b.id)
}

impl Stage {
    /// Tiles covered by the current road or wall drag.
    pub fn drag_line(&self, m: &Mirror) -> Vec<TilePos> {
        let Some(to) = self.controls.hover.tile else {
            return Vec::new();
        };
        let from = self.controls.press.map_or(to, |p| p.1);
        let wall = self.controls.mode == Mode::Wall;
        placement::run(from, to, |p| {
            if wall {
                placement::tile_problem(m, &self.ground, BuildingKind::Wall, p.x as i32, p.y as i32).is_some()
            } else {
                placement::road_problem(m, &self.ground, p).is_some()
            }
        })
    }

    fn pick_building(&self, m: &Mirror, p: Vector2) -> Option<BuildingId> {
        // The footprint always counts. Roofs reach over the tiles behind, so their pixels count too,
        // but not the heights of towers, which would swallow whole streets.
        let mut best: Option<(f32, BuildingId)> = None;
        for b in m.buildings.values() {
            let at = tile_px(b.at);
            let size = b.kind.def().size as f32 * T;
            if p.x < at.x - 4.0 || p.x > at.x + size + 4.0 || p.y > at.y + size + 4.0 || p.y < at.y - 28.0 {
                continue;
            }
            let (s, _) = building_sprite(&self.art, &self.sky, b.kind, b.at, b.tier, 0);
            let local = p - at + Vector2::new(s.ox as f32, s.oy as f32);
            let on = Rect2::new(at, Vector2::ONE * size).contains_point(p)
                || self.art.opaque(s, local.x.floor() as i32, local.y.floor() as i32);
            let d = depth_of(b.kind, b.at);
            if on && best.is_none_or(|b| d > b.0) {
                best = Some((d, b.id));
            }
        }
        best.map(|b| b.1)
    }

    pub fn update_hover(&mut self, m: &Mirror) {
        let p = self.camera.to_world(self.controls.mouse);
        let inside = p.x >= 0.0 && p.y >= 0.0 && p.x < m.map_w as f32 * T && p.y < m.map_h as f32 * T;
        let hover = if inside {
            let unit = self.squads.pick(p);
            // A thumb is less exact than a mouse, and people do not stand still.
            let reach = if self.controls.pad.on { 5.0 } else { 0.0 };
            let building = unit.is_none().then(|| self.pick_building(m, p)).flatten();
            let over = building
                .and_then(|b| m.buildings.get(&b))
                .map(|b| (b.id, depth_of(b.kind, b.at)));
            let looking = unit.is_none() && self.controls.mode == Mode::Select;
            let person = looking.then(|| self.street.pick(p, reach, over)).flatten();
            let stone = (looking && person.is_none())
                .then(|| street::stone_under(m, &self.art.fx.stones, p, over.map(|o| o.1)))
                .flatten();
            Hover {
                tile: Some(stone.unwrap_or(TilePos::new((p.x / T) as u16, (p.y / T) as u16))),
                unit,
                building: building.filter(|_| person.is_none() && stone.is_none()),
                person,
            }
        } else {
            Hover::default()
        };
        if hover != self.controls.hover {
            self.controls.hover = hover;
            self.controls.events.push(Event::Hover);
        }
    }

    /// Handles input the interface left alone. True if the world used it.
    pub fn input(&mut self, m: &mut Mirror, event: &Gd<InputEvent>) -> bool {
        if let Ok(e) = event.clone().try_cast::<InputEventMouseMotion>() {
            self.controls.mouse = e.get_position();
            return self.controls.panning.is_some();
        }
        if let Ok(e) = event.clone().try_cast::<InputEventPanGesture>() {
            self.pinch(e.get_position(), -e.get_delta().y / SLIDE_STEP);
            return true;
        }
        if let Ok(e) = event.clone().try_cast::<InputEventMagnifyGesture>() {
            self.pinch(e.get_position(), e.get_factor().max(0.01).ln() / SPREAD_STEP);
            return true;
        }
        if let Ok(e) = event.clone().try_cast::<InputEventMouseButton>() {
            self.controls.mouse = e.get_position();
            self.controls.shift = e.is_shift_pressed();
            self.controls.ctrl = e.is_ctrl_pressed();
            self.update_hover(m);
            return self.button(m, e.get_button_index(), e.is_pressed(), e.is_alt_pressed());
        }
        if let Ok(e) = event.clone().try_cast::<InputEventKey>() {
            return self.key(m, &e);
        }
        false
    }

    fn pinch(&mut self, at: Vector2, by: f32) {
        self.controls.mouse = at;
        let steps = self.controls.zoom_steps(by);
        self.camera.zoom_by(steps, at);
    }

    /// Follows the pointer while the middle button is held. Done once a frame rather than for each event, because
    /// events that cross a panel never get here.
    pub fn pan(&mut self) {
        let mouse = self.controls.mouse;
        if let Some(last) = &mut self.controls.panning {
            let by = mouse - std::mem::replace(last, mouse);
            if by != Vector2::ZERO {
                self.camera.drag(by, self.frame_time);
            }
        }
    }

    /// The interface can swallow a release; polling notices.
    pub fn check_buttons(&mut self, left: bool, middle: bool) {
        if !middle && self.controls.panning.take().is_some() {
            self.camera.end_drag();
        }
        if !left && !self.controls.holds() {
            self.controls.press = None;
        }
    }

    fn button(&mut self, m: &mut Mirror, b: MouseButton, down: bool, alt: bool) -> bool {
        match b {
            MouseButton::WHEEL_UP if down => self.camera.zoom_by(1, self.controls.mouse),
            MouseButton::WHEEL_DOWN if down => self.camera.zoom_by(-1, self.controls.mouse),
            MouseButton::MIDDLE => {
                if down {
                    self.controls.panning = Some(self.controls.mouse);
                } else {
                    self.pan();
                    self.controls.panning = None;
                    self.camera.end_drag();
                }
            }
            MouseButton::LEFT if down => {
                let Some(tile) = self.controls.hover.tile else {
                    return true;
                };
                // The second click of a line or a box ends it.
                if self.controls.boxing || self.controls.tap_drag && self.controls.drawing() {
                    self.release(m);
                    self.controls.boxing = false;
                } else if alt {
                    let p = self.camera.to_world(self.controls.mouse) / T;
                    self.controls.events.push(Event::Ping(Pos::new(p.x, p.y)));
                } else {
                    self.press(m, tile);
                }
            }
            MouseButton::LEFT if self.controls.holds() => {}
            MouseButton::LEFT => self.release(m),
            MouseButton::RIGHT if down => {
                if self.controls.boxing {
                    self.controls.drop_line();
                } else if self.controls.mode == Mode::Paint {
                    self.look_under();
                } else if self.controls.mode == Mode::Select {
                    self.order(m);
                } else if self.controls.press.take().is_none() {
                    // The first right click only drops a line being dragged.
                    self.controls.set_mode(Mode::Select);
                }
            }
            _ => return false,
        }
        true
    }

    pub fn press_at(&mut self, m: &mut Mirror, tile: TilePos) {
        self.press(m, tile);
    }

    pub fn release_at(&mut self, m: &mut Mirror) {
        self.release(m);
    }

    /// Our soldiers in an area, or everybody if there are none.
    pub fn army_in(&self, m: &Mirror, area: Rect2) -> Vec<UnitId> {
        let ids = self.visible_units(area, |u| mine(m, u));
        // Soldiers first: a caravan caught in the box should not march to war.
        let army: Vec<UnitId> = ids
            .iter()
            .copied()
            .filter(|u| kind_of(m, *u).is_some_and(|k| k.is_military()))
            .collect();
        if army.is_empty() { ids } else { army }
    }

    fn press(&mut self, m: &mut Mirror, tile: TilePos) {
        match self.controls.mode.clone() {
            Mode::Paint => {
                if self.begin_stroke(m, tile) {
                    self.controls.press = Some((self.controls.mouse, tile));
                }
            }
            Mode::Place(kind) => {
                let p = self.camera.to_world(self.controls.mouse);
                let size = kind.def().size;
                let at = placement::snap(m, size, p.x, p.y);
                if !placement::check(m, &self.ground, kind, at).ok {
                    self.refused = 0.3;
                    return;
                }
                m.outbox.push(Command::Build { kind, at });
                let mid = tile_px(at) + Vector2::ONE * size as f32 * T / 2.0;
                self.effects.dust(&self.art, mid, size as f32 * 6.0, 6);
                if !self.controls.shift {
                    self.controls.set_mode(Mode::Select);
                }
            }
            Mode::Demolish => {
                let owned = |b: &BuildingId| m.buildings.get(b).is_some_and(|b| Some(b.owner) == m.my_civ);
                if let Some(id) = self.controls.hover.building.filter(owned) {
                    m.outbox.push(Command::Demolish { building: id });
                } else if m.tile(tile).is_some_and(|t| t.road) {
                    m.outbox.push(Command::RemoveRoad { tiles: vec![tile] });
                } else {
                    self.refused = 0.3;
                    return;
                }
                if !self.controls.shift {
                    self.controls.set_mode(Mode::Select);
                }
            }
            Mode::Target(_) => {
                let mut h = self.controls.hover;
                if h.unit.is_some() {
                    // Masts and sails hide a good part of a dock. Whoever asked takes what they need.
                    let p = self.camera.to_world(self.controls.mouse);
                    h.building = self.pick_building(m, p);
                }
                self.controls.events.push(Event::Target {
                    tile,
                    unit: h.unit.map_or(-1, |u| u.0 as i64),
                    building: h.building.map_or(-1, |b| b.0 as i64),
                });
                self.controls.set_mode(Mode::Select);
            }
            Mode::Select | Mode::Road { .. } | Mode::Wall => {
                self.controls.press = Some((self.controls.mouse, tile));
            }
        }
    }

    fn release(&mut self, m: &mut Mirror) {
        if self.controls.press.is_none() {
            return;
        }
        match self.controls.mode {
            Mode::Road { remove: true } => {
                let tiles = self.drag_line(m);
                m.outbox.push(Command::RemoveRoad { tiles });
            }
            Mode::Road { remove: false } | Mode::Wall => {
                let wall = self.controls.mode == Mode::Wall;
                let tiles = self.drag_line(m);
                if !placement::line_verdict(m, &self.ground, &tiles, wall).ok {
                    self.refused = 0.3;
                } else if wall {
                    m.outbox.push(Command::BuildWall { tiles });
                } else {
                    m.outbox.push(Command::BuildRoad { tiles });
                }
            }
            Mode::Paint => self.end_stroke(m),
            Mode::Select => match self.controls.band() {
                Some(band) => self.box_select(m, band),
                None => self.click(m),
            },
            _ => {}
        }
        self.controls.press = None;
    }

    fn box_select(&mut self, m: &Mirror, band: Rect2) {
        let r = Rect2::from_position_end(self.camera.to_world(band.position), self.camera.to_world(band.end()));
        let mut ids = self.army_in(m, r);
        if self.controls.shift {
            ids.extend_from_slice(self.controls.selection.units());
        }
        ids.sort();
        ids.dedup();
        self.controls.select(Selection::Units(ids));
    }

    fn visible_units(&self, area: Rect2, want: impl Fn(UnitId) -> bool) -> Vec<UnitId> {
        let inside = self
            .squads
            .map
            .iter()
            .filter(|(id, s)| area.contains_point(s.pos) && want(**id));
        let mut ids: Vec<UnitId> = inside.map(|(id, _)| *id).collect();
        ids.sort();
        ids
    }

    fn click(&mut self, m: &Mirror) {
        let h = self.controls.hover;
        let double = self.controls.last_click.is_some_and(|(t, was)| {
            self.wall_clock - t < DOUBLE_CLICK && was.unit == h.unit && was.building == h.building
        });
        self.controls.last_click = Some((self.wall_clock, h));
        let view = self.camera.view();
        let held = self.controls.selection.units();
        let next = if let Some(u) = h.unit {
            if mine(m, u) && double {
                let kind = kind_of(m, u);
                Selection::Units(self.visible_units(view, |o| mine(m, o) && kind_of(m, o) == kind))
            } else if mine(m, u) && self.controls.shift && held.iter().all(|u| mine(m, *u)) {
                let mut ids = held.to_vec();
                match ids.iter().position(|x| *x == u) {
                    Some(i) => drop(ids.remove(i)),
                    None => ids.push(u),
                }
                Selection::Units(ids)
            } else {
                Selection::Units(vec![u])
            }
        } else if let Some(p) = h.person {
            Selection::Person(p)
        } else if let Some(b) = h.building.and_then(|id| m.buildings.get(&id)) {
            if double && Some(b.owner) == m.my_civ {
                let same =
                    |o: &&BuildingView| o.kind == b.kind && o.owner == b.owner && view.contains_point(tile_px(o.at));
                let mut ids: Vec<BuildingId> = m.buildings.values().filter(same).map(|o| o.id).collect();
                ids.sort();
                Selection::Buildings(ids)
            } else {
                Selection::Buildings(vec![b.id])
            }
        } else {
            match h.tile {
                Some(t) if m.sight_at(t) != Sight::Unknown && self.controls.selection != Selection::Tile(t) => {
                    Selection::Tile(t)
                }
                _ => Selection::None,
            }
        };
        self.controls.select(next);
    }

    /// Right click with something selected.
    pub fn order(&mut self, m: &mut Mirror) {
        let p = self.camera.to_world(self.controls.mouse);
        let to = Pos::new(p.x / T, p.y / T);
        let h = self.controls.hover;
        if h.tile.is_none() {
            return;
        }
        if let [id] = self.controls.selection.buildings() {
            let trains = m
                .buildings
                .get(id)
                .is_some_and(|b| Some(b.owner) == m.my_civ && !b.kind.def().trains.is_empty());
            if trains {
                m.outbox.push(Command::SetRally {
                    building: *id,
                    at: Some(to),
                });
                self.effects.marker(p, MarkerKind::Rally);
            }
            return;
        }
        let units: Vec<UnitId> = self
            .controls
            .selection
            .units()
            .iter()
            .copied()
            .filter(|u| mine(m, *u))
            .collect();
        if units.is_empty() {
            return;
        }
        if let Some(target) = h
            .unit
            .filter(|u| m.units.get(u).is_some_and(|t| hostile(m, t.view.owner)))
        {
            self.effects
                .marker(self.squads.map.get(&target).map_or(p, |s| s.pos), MarkerKind::Attack);
            m.outbox.push(Command::AttackUnit { units, target });
            return;
        }
        // Onto one of our transports.
        let hold = |u: &UnitId| {
            m.units
                .get(u)
                .is_some_and(|t| t.view.kind.hold() > 0 && !units.contains(u))
        };
        let squads: Vec<UnitId> = (units.iter().copied())
            .filter(|u| kind_of(m, *u).is_some_and(|k| !k.is_ship()))
            .collect();
        if let Some(ship) = h.unit.filter(|u| mine(m, *u) && hold(u))
            && !squads.is_empty()
        {
            self.effects
                .marker(self.squads.map.get(&ship).map_or(p, |s| s.pos), MarkerKind::Rally);
            m.outbox.push(Command::Embark { units: squads, ship });
            return;
        }
        // The unit under the pointer is no target, so whatever stands behind it may be.
        let building = h.building.or_else(|| self.pick_building(m, p));
        // And off it, when a shore is pointed at, built over or not.
        let ashore = building.is_some() || (h.tile.and_then(|t| m.tile(t))).is_some_and(|t| !t.terrain.is_water());
        let laden = |u: &UnitId| m.units.get(u).is_some_and(|t| !t.view.cargo.is_empty());
        let (ships, units): (Vec<UnitId>, Vec<UnitId>) = units.into_iter().partition(|u| ashore && laden(u));
        if !ships.is_empty() {
            self.effects.marker(p, MarkerKind::Move);
            m.outbox.push(Command::Disembark {
                ships,
                at: to,
                only: None,
            });
            if units.is_empty() {
                return;
            }
        }
        if let Some(b) = building.and_then(|b| m.buildings.get(&b)) {
            let mid = tile_px(b.at) + Vector2::ONE * b.kind.def().size as f32 * T / 2.0;
            let target = b.id;
            if hostile(m, Some(b.owner)) {
                self.effects.marker(mid, MarkerKind::Attack);
                m.outbox.push(Command::AttackBuilding { units, target });
                return;
            }
            // Caravans sent to a trading place, and trade ships sent to a dock, start a route.
            let all = |k: UnitKind| units.iter().all(|u| kind_of(m, *u) == Some(k));
            let by_sea = all(UnitKind::TradeShip);
            let trades = |k: BuildingKind| if by_sea { k == BuildingKind::Dock } else { trades(k) };
            if trades(b.kind)
                && (by_sea || all(UnitKind::Caravan))
                && let Some(from) = route_start(m, m.units[&units[0]].view.pos, by_sea, b)
            {
                self.effects.marker(mid, MarkerKind::Rally);
                let route = |caravan| Command::CreateRoute {
                    caravan,
                    from,
                    to: target,
                };
                m.outbox.extend(units.into_iter().map(route));
                return;
            }
        }
        let attack = self.controls.ctrl;
        self.effects
            .marker(p, if attack { MarkerKind::Attack } else { MarkerKind::Move });
        m.outbox.push(Command::Move { units, to, attack });
    }

    fn key(&mut self, m: &Mirror, e: &Gd<InputEventKey>) -> bool {
        let key = e.get_physical_keycode();
        self.controls.shift = e.is_shift_pressed();
        self.controls.ctrl = e.is_ctrl_pressed();
        if !e.is_pressed() {
            return false;
        }
        // Wherever the player has put them.
        let way = PANS.iter().find(|p| e.is_action(p.0)).map(|p| Vector2::new(p.1, p.2));
        if let Some(way) = way.filter(|_| !e.is_ctrl_pressed()) {
            if !self.controls.held.iter().any(|h| h.0 == key) {
                self.controls.held.push((key, way));
            }
            return true;
        }
        if e.is_echo() {
            return false;
        }
        if e.is_action("back") {
            if self.controls.boxing {
                self.controls.drop_line();
            } else if self.controls.mode == Mode::Paint {
                // Leaving the editor is up to the interface.
                return false;
            } else if self.controls.mode != Mode::Select {
                self.controls.set_mode(Mode::Select);
            } else if self.controls.selection != Selection::None {
                self.controls.select(Selection::None);
            } else {
                return false;
            }
            return true;
        }
        let Some(i) = SLOTS.iter().position(|a| e.is_action(*a)) else {
            return false;
        };
        if e.is_ctrl_pressed() {
            self.controls.groups[i] = self
                .controls
                .selection
                .units()
                .iter()
                .copied()
                .filter(|u| mine(m, *u))
                .collect();
            return true;
        }
        let ids: Vec<UnitId> = self.controls.groups[i]
            .iter()
            .copied()
            .filter(|u| mine(m, *u))
            .collect();
        if ids.is_empty() {
            return false;
        }
        // Tapping a group's key twice flies to it.
        let twice = self
            .controls
            .last_group
            .is_some_and(|(t, g)| g == i && self.wall_clock - t < 0.4);
        self.controls.last_group = Some((self.wall_clock, i));
        if let (true, Some(s)) = (twice, self.squads.map.get(&ids[0])) {
            self.camera.go_to(s.pos);
        }
        self.controls.select(Selection::Units(ids));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A coast at x = 40 with the sea to its right, and a pond inland.
    fn coast() -> Mirror {
        let tile = |x: u16, y: u16| Tile {
            terrain: if x >= 40 || (10..14).contains(&x) && (10..14).contains(&y) {
                Terrain::Water
            } else {
                Terrain::Grass
            },
            feature: Feature::None,
            road: false,
            owner: None,
            cover: Cover::None,
        };
        let mut m = Mirror {
            map_w: 64,
            map_h: 64,
            my_civ: Some(CivId(0)),
            ..Mirror::default()
        };
        m.tiles = (0..64 * 64).map(|i| Some(tile(i % 64, i / 64))).collect();
        m
    }
    fn dock(m: &mut Mirror, id: u32, x: u16, y: u16, state: BuildingState) -> BuildingView {
        let b = BuildingView {
            id: BuildingId(id),
            kind: BuildingKind::Dock,
            owner: CivId(0),
            at: TilePos::new(x, y),
            tier: 1,
            hp: 1.0,
            max_hp: 1.0,
            state,
            name: None,
            focus: None,
            faith: None,
            detail: None,
        };
        m.buildings.insert(b.id, b.clone());
        b
    }

    #[test]
    fn sea_routes_start_at_a_dock_that_the_ship_can_use() {
        let mut m = coast();
        let here = Pos::new(41.5, 12.5);
        let goal = dock(&mut m, 1, 37, 50, BuildingState::Working);
        assert_eq!(route_start(&m, here, true, &goal), None);
        dock(&mut m, 2, 37, 44, BuildingState::Working);
        assert_eq!(
            route_start(&m, here, true, &goal),
            Some(BuildingId(2)),
            "better too close than none"
        );
        dock(&mut m, 3, 37, 26, BuildingState::Working);
        dock(&mut m, 4, 37, 12, BuildingState::Constructing(0.5));
        // Beside the pond, and much closer.
        dock(&mut m, 5, 14, 10, BuildingState::Working);
        assert_eq!(route_start(&m, Pos::new(41.5, 6.5), true, &goal), Some(BuildingId(3)));
        assert_eq!(
            route_start(&m, Pos::new(18.5, 10.5), false, &goal),
            Some(BuildingId(5)),
            "caravans do not care"
        );
    }

    #[test]
    fn trackpad_movements_add_up_to_whole_zoom_steps() {
        let mut c = Controls::default();
        let mut feed = |by: &[f32]| by.iter().map(|b| c.zoom_steps(*b)).collect::<Vec<_>>();
        assert_eq!(feed(&[0.4, 0.4, 0.4]), [0, 0, 1]);
        assert_eq!(feed(&[2.5]), [2]);
        // Turning around starts afresh.
        assert_eq!(feed(&[-0.6, -0.6, 0.5]), [0, -1, 0]);
    }
}
