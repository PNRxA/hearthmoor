//! Owns the renderer's parts and runs a frame.

use super::{
    ambient::{self, Ambient},
    art::Art,
    batch::{Batch, Quad, Tint},
    camera::Camera,
    comfort, editing,
    effects::{Effects, Noise},
    ground::Ground,
    ground::team_of,
    input::{Controls, Event, Mode, Selection},
    labels::Labels,
    overlay::Overlay,
    perf, placement,
    preview::{Preview, draw_selected},
    road::Road,
    scene::{self, Ctx, Layers, T, tile_px},
    ships,
    sky::Sky,
    street::{self, Street},
    units::Squads,
    util::hashf,
    wild::Wild,
};
use crate::mirror::Mirror;
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use std::{collections::HashMap, rc::Rc};

/// How much there is to look at, for machines that struggle. The rules of the game look the same in all of them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Quality {
    /// No clouds, lamplight, weather or life in the streets.
    Low,
    /// Without clouds, and with fewer people, less rain and less snow.
    Medium,
    #[default]
    High,
}

impl Quality {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            _ => return None,
        })
    }
}

pub struct Options {
    pub quality: Quality,
    pub edge_scroll: bool,
    pub screen_shake: bool,
    pub weather: bool,
    pub grid: bool,
    pub show_health: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            quality: Quality::High,
            edge_scroll: true,
            screen_shake: true,
            weather: true,
            grid: false,
            show_health: false,
        }
    }
}

/// What the window looks like this frame.
pub struct Window {
    pub size: Vector2,
    /// Window pixels per canvas unit.
    pub stretch: f32,
    pub mouse: Vector2,
    pub focused: bool,
    /// Pan direction from keys.
    pub push: Vector2,
}

pub struct Stage {
    pub art: Rc<Art>,
    pub sky: Sky,
    pub ground: Ground,
    pub camera: Camera,
    pub controls: Controls,
    pub effects: Effects,
    pub squads: Squads,
    pub options: Options,
    ambient: Ambient,
    wild: Wild,
    road: Road,
    pub street: Street,
    layers: Layers,
    labels: Labels,
    overlay: Overlay,
    overlay_stale: bool,
    /// Buildings the overlay outlines.
    marks: HashMap<BuildingId, Tint>,
    overlay_wait: f32,
    session: Option<u32>,
    /// Banner colours the tile texture was painted with.
    colors: Vec<(CivId, u8)>,
    /// Where roads were when last looked at, one entry per tile.
    roads: Vec<bool>,
    pub wall_clock: f32,
    /// When this session came on screen.
    since: f32,
    pub frame_time: f32,
    /// Counts down after an impossible click, while the preview shakes its head.
    pub refused: f32,
    cursor_wait: f32,
    grid: f32,
    fill: f32,
    /// Heard since the last time anyone listened.
    pub sounds: Vec<Noise>,
    /// Until the next sound of people at work, and of blades.
    work_wait: f32,
    clash_wait: f32,
    torches: super::life::Torches,
    /// Until gulls, a harbour bell and a pirate horn may be heard again.
    gull_wait: f32,
    bell_wait: f32,
    horn_wait: f32,
}

impl Stage {
    pub fn new(parent: &mut Gd<Node2D>, art: Rc<Art>) -> Self {
        if !art.from_disk {
            godot_warn!("no atlases found; drawing placeholders");
        }
        let mut ground = {
            let _span = perf::span("start.ground");
            Ground::new(parent, &art)
        };
        let mat = ground.sprites.clone();
        let flat = Batch::new(parent, &mat, false);
        let sorted = Batch::new(parent, &mat, true);
        let over = Batch::new(parent, &mat, false);
        ground.add_fog(parent);
        let top = Batch::new(parent, &mat, false);
        let wild = Wild::new(&art);
        let road = Road::load(&art);
        Self {
            art,
            sky: Sky::default(),
            ground,
            camera: Camera::default(),
            controls: Controls::default(),
            effects: Effects::default(),
            squads: Squads::default(),
            options: Options::default(),
            ambient: Ambient::default(),
            wild,
            road,
            street: Street::default(),
            layers: Layers {
                flat,
                sorted,
                over,
                top,
            },
            labels: Labels::new(parent),
            overlay: Overlay::None,
            overlay_stale: false,
            marks: HashMap::new(),
            overlay_wait: 0.0,
            session: None,
            colors: Vec::new(),
            roads: Vec::new(),
            wall_clock: 0.0,
            since: 0.0,
            frame_time: 0.016,
            refused: 0.0,
            cursor_wait: 0.0,
            grid: 0.0,
            fill: 0.0,
            sounds: Vec::new(),
            work_wait: 0.0,
            clash_wait: 0.0,
            torches: Default::default(),
            gull_wait: 6.0,
            bell_wait: 0.0,
            horn_wait: 0.0,
        }
    }

    pub fn set_overlay(&mut self, o: Overlay) {
        self.overlay = o;
        self.marks.clear();
        self.overlay_stale = true;
        self.overlay_wait = 0.0;
    }

    /// The colours of the overlay are out of date.
    pub fn overlay_changed(&mut self) {
        self.overlay_stale = true;
        self.overlay_wait = 0.0;
    }

    /// The colours of banners, marks and overlays are different now.
    pub fn repaint(&mut self) {
        self.ground.recolor(&self.art);
        self.overlay_changed();
    }

    fn restart(&mut self, m: &Mirror) {
        self.session = Some(m.session);
        self.since = self.wall_clock;
        self.ground.reset(m);
        self.effects.clear();
        self.squads.clear();
        self.ambient.clear();
        self.wild.clear();
        self.street = Street::default();
        self.sky = Sky::default();
        self.camera.set_map(m.map_w, m.map_h);
        let start = tile_px(m.start) + Vector2::ONE * T / 2.0;
        self.camera.jump(start);
        // Or the cursor of a gamepad would drag the view back to where it was.
        self.send_pad(start);
        // Another map on the desk is still for drawing on.
        if self.controls.mode != Mode::Paint || m.my_civ.is_some() {
            self.controls.set_mode(Mode::Select);
        }
        self.controls.select(Selection::None);
        self.colors.clear();
        self.roads.clear();
    }

    /// Runs one frame. `false` when there is no world to show.
    pub fn frame(&mut self, m: &mut Mirror, dt: f32, w: &Window) -> bool {
        self.wall_clock += dt;
        self.frame_time = dt;
        let size = m.map_w as usize * m.map_h as usize;
        if size == 0 || m.tiles.len() < size {
            return false;
        }
        if self.session != Some(m.session) || !self.ground.is_for(m) {
            let _span = perf::span("start.map");
            self.restart(m);
        }
        let span = perf::span("view.news");
        let dirty = std::mem::take(&mut m.dirty_tiles);
        self.watch_roads(m, &dirty);
        for fx in std::mem::take(&mut m.fx) {
            if let Fx::Shot { from, siege, .. } = fx {
                let kind = self.squads.strike(m, from);
                let id = match (siege, kind) {
                    (true, Some(UnitKind::Cannon)) => "cannon",
                    (true, Some(UnitKind::Frigate)) => "ship_cannon",
                    (true, _) => "catapult",
                    _ => "arrow_shot",
                };
                self.sounds.push((id, Vector2::new(from.x, from.y) * T));
            }
            if let Fx::UnitDied { at, kind } = fx
                && kind.is_ship()
            {
                let (left, owner) = ships::wreck(&self.squads, at, kind).unwrap_or_default();
                self.effects.sink(&self.art, at, kind, left, team_of(m, owner));
                self.sounds.push(("ship_sink", Vector2::new(at.x, at.y) * T));
                continue;
            }
            self.ring_bell(m, fx);
            if let Some(hit) = self.effects.handle(&self.art, fx) {
                self.shake(hit);
            }
        }
        for hit in self.effects.update(&self.art, dt, &mut self.sounds) {
            self.shake(hit);
        }

        drop(span);
        if !self.controls.pad.on {
            self.controls.mouse = w.mouse;
            self.pan();
        }
        self.move_pad(m, dt);
        let mut push = w.push;
        if self.options.edge_scroll && w.focused && !self.controls.pad.on {
            push += edge_push(w);
        }
        self.camera.update(dt, w.size, w.stretch, push);
        self.aim_pad();
        let quality = self.options.quality;
        self.sky
            .update(&m.world, dt, self.options.weather && quality > Quality::Low);
        if self.sky.bolt {
            self.sounds.push(("thunder", self.camera.pos));
        }
        {
            let _span = perf::span("view.listen");
            self.listen(m, dt);
        }

        if let Some(quake) = self.wild.update(m, dt) {
            self.effects.dust(&self.art, quake.0, 60.0, 40);
            self.sounds.push(("earth_rumble", quake.0));
            self.shake(quake);
        }
        self.wild.listen(m, self.camera.view(), dt, &mut self.sounds);

        let colors: Vec<(CivId, u8)> = m.civs.iter().map(|c| (c.id, c.color)).collect();
        let recolor = colors != self.colors;
        self.colors = colors;
        let built = {
            let _span = perf::span("view.sync");
            self.ground.sync(m, &dirty, recolor, dt)
        };
        self.overlay_stale |= built || !dirty.is_empty();
        {
            let _span = perf::span("view.march");
            self.squads.update(m, dt);
        }
        {
            let _span = perf::span("view.rest");
            self.greet_ships(m, dt);
            self.controls.prune(m);
            self.update_hover(m);
            self.go_on_drawing(m);
        }
        self.refresh_overlay(m, dt);

        self.cursor_wait -= dt;
        if self.cursor_wait <= 0.0 {
            self.cursor_wait = 0.2;
            let p = self.camera.to_world(self.controls.mouse) / T;
            m.cursor_out = Some(Pos::new(p.x.clamp(0.0, m.map_w as f32), p.y.clamp(0.0, m.map_h as f32)));
        }
        let asks = self.draw(m, dt);
        if !asks.is_empty() {
            m.ask_out.push(FolkQuery::Places(asks));
        }
        true
    }

    /// Kicks up dust where the road gang has just laid a tile.
    fn watch_roads(&mut self, m: &Mirror, dirty: &[u32]) {
        self.roads.resize(m.tiles.len(), false);
        for &i in dirty {
            let at = TilePos::new((i % u32::from(m.map_w)) as u16, (i / u32::from(m.map_w)) as u16);
            let road = m.tile(at).is_some_and(|t| t.road);
            let new = road && !std::mem::replace(&mut self.roads[i as usize], road);
            // Whole landscapes coming into sight at once are old news.
            if new && dirty.len() < 40 && m.sight_at(at) == Sight::Visible {
                self.effects
                    .dust(&self.art, tile_px(at) + Vector2::ONE * T / 2.0, 5.0, 4);
            }
        }
    }

    /// A new harbour, or a trader putting in at one.
    fn ring_bell(&mut self, m: &Mirror, fx: Fx) {
        let at = match fx {
            Fx::Built {
                at,
                kind: BuildingKind::Dock | BuildingKind::Shipyard,
            } => tile_px(at),
            Fx::Coins { at, .. } if self.bell_wait <= 0.0 => {
                let trader = |t: &crate::mirror::UnitTrack| {
                    t.view.kind == UnitKind::TradeShip && t.view.owner == m.my_civ && t.view.pos.dist(at) < 1.0
                };
                if !m.units.values().any(trader) {
                    return;
                }
                Vector2::new(at.x, at.y) * T
            }
            _ => return,
        };
        self.bell_wait = 25.0;
        self.sounds.push(("harbour_bell", at));
    }

    /// Launches, pirates on the horizon, and gulls wherever there is a coast to look at.
    fn greet_ships(&mut self, m: &Mirror, dt: f32) {
        self.bell_wait -= dt;
        self.horn_wait -= dt;
        self.gull_wait -= dt;
        let settled = self.wall_clock - self.since > 3.0;
        for id in std::mem::take(&mut self.squads.sails) {
            let Some(u) = m.units.get(&id).map(|t| &t.view).filter(|_| settled) else {
                continue;
            };
            match ships::hail(m, u) {
                Some("pirate_horn") if self.horn_wait > 0.0 => {}
                Some(noise) => {
                    if noise == "pirate_horn" {
                        self.horn_wait = 45.0;
                    }
                    self.sounds.push((noise, Vector2::new(u.pos.x, u.pos.y) * T));
                }
                None => {}
            }
        }
        if self.gull_wait <= 0.0 && m.world.speed > 0 {
            self.gull_wait = 14.0 + hashf(self.wall_clock as i32, 8, 94) * 18.0;
            if self.sky.night < 0.4 && ships::coast(m, self.camera.view()) > 0.08 {
                self.sounds.push(("seagulls", self.camera.pos));
            }
        }
    }

    /// Hammers, axes, flames and blades: now and then something going on in view is heard.
    fn listen(&mut self, m: &Mirror, dt: f32) {
        // Not while paused, and not from high above.
        if m.world.speed == 0 || self.camera.level() < 2 {
            return;
        }
        let view = self.camera.view();
        self.clash_wait -= dt;
        if self.clash_wait <= 0.0 {
            self.clash_wait = 0.18 + hashf((self.wall_clock * 60.0) as i32, 5, 91) * 0.3;
            let duel = m.units.values().find(|t| {
                let u = &t.view;
                u.activity == UnitActivity::Fighting
                    && u.kind.def().range < 2.0
                    && u.target.is_some_and(|p| p.dist(u.pos) < 2.5)
                    && view.contains_point(Vector2::new(u.pos.x, u.pos.y) * T)
            });
            if let Some(t) = duel {
                self.sounds
                    .push(("sword_hit", Vector2::new(t.view.pos.x, t.view.pos.y) * T));
            }
        }
        if let Some(at) = self.torches.lit(m, self.sky.lamps, view) {
            self.sounds.push(("torch", at));
        }
        self.work_wait -= dt;
        if self.work_wait > 0.0 {
            return;
        }
        let tick = (self.wall_clock * 60.0) as i32;
        self.work_wait = 0.35 + hashf(tick, 6, 92) * 0.7;
        let busy: Vec<Noise> = (m.buildings.values())
            .filter(|b| view.contains_point(tile_px(b.at)) && m.sight_at(b.at) == Sight::Visible)
            .filter_map(|b| {
                let id = match (&b.state, b.kind) {
                    (BuildingState::Constructing(_), _) => "hammer",
                    (BuildingState::Burning, _) => "fire",
                    (BuildingState::Working, BuildingKind::LumberCamp) => "chop",
                    _ => return None,
                };
                Some((id, tile_px(b.at)))
            })
            .collect();
        if !busy.is_empty() {
            let i = (hashf(tick, 7, 93) * busy.len() as f32) as usize;
            self.sounds.push(busy[i.min(busy.len() - 1)]);
        }
    }

    fn shake(&mut self, (at, power): (Vector2, f32)) {
        if self.options.screen_shake && !comfort::reduced_motion() && self.camera.view().grow(40.0).contains_point(at) {
            self.camera.bump(power);
        }
    }

    fn refresh_overlay(&mut self, m: &Mirror, dt: f32) {
        let want = if self.overlay.paints() { 0.75 } else { 0.0 };
        self.ground.overlay_alpha += (want - self.ground.overlay_alpha) * (1.0 - (-dt * 12.0).exp());
        self.overlay_wait -= dt;
        // Workers come and go without anything on the map changing.
        let stale = self.overlay_stale || self.overlay == Overlay::Workers;
        if self.overlay.paints() && stale && self.overlay_wait <= 0.0 {
            self.overlay_stale = false;
            self.overlay_wait = 0.4;
            self.marks = self.overlay.paint(m, &mut self.ground);
        }
    }

    /// Returns the places whose people nobody has told us about.
    fn draw(&mut self, m: &Mirror, dt: f32) -> Vec<BuildingId> {
        let asks;
        let _span = perf::span("view.draw");
        let seen = self.camera.view();
        for b in self.layers.all() {
            b.clear(seen);
        }
        let preview = Preview::of(self, m);
        let planning = !matches!(self.controls.mode, Mode::Select | Mode::Target(_));
        let ease = 1.0 - (-dt * 10.0).exp();
        let want = match (planning, self.options.grid) {
            (true, _) => 0.34,
            (false, true) => 0.22,
            _ => 0.0,
        };
        self.grid += (want - self.grid) * ease;
        let want = if self.overlay == Overlay::Borders { 1.0 } else { 0.0 };
        self.fill += (want - self.fill) * ease;

        let ring = match (&preview, self.controls.selection.buildings()) {
            (Some(p), _) => {
                let good = match (comfort::palette(), p.verdict.ok) {
                    (comfort::Palette::Usual, true) => Color::from_rgb(0.65, 0.88, 0.45),
                    (comfort::Palette::Usual, false) => Color::from_rgb(0.94, 0.42, 0.36),
                    (_, ok) => {
                        let [r, g, b] = comfort::verdicts()[if ok { 2 } else { 0 }];
                        Color::from_rgba8(r, g, b, 255)
                    }
                };
                p.reach.map(|r| (r, good))
            }
            (None, [id]) => {
                let reach = m.buildings.get(id).and_then(|b| placement::reach(b.kind, b.at));
                reach.map(|r| (r, Color::from_rgb(0.984, 0.875, 0.42)))
            }
            _ => None,
        };
        {
            let _span = perf::span("view.uniforms");
            self.ground.set_sky(&self.sky, &self.art, self.options.quality);
            self.ground.set_aids(self.grid, self.fill, ring);
            self.ground.follow(&self.camera);
        }

        let mut view = self.camera.view();
        // Reach out for things standing beyond the edge: far down, because they are tall.
        view.position -= Vector2::new(2.5 * T, 2.0 * T);
        view.size += Vector2::new(5.0 * T, 6.0 * T);
        // Whatever the player is attending to should not hide behind a tower.
        let mut focus = vec![self.camera.to_world(self.controls.mouse)];
        focus.extend(
            self.controls
                .selection
                .units()
                .iter()
                .filter_map(|u| self.squads.map.get(u))
                .map(|s| s.pos),
        );
        for b in self
            .controls
            .selection
            .buildings()
            .iter()
            .filter_map(|b| m.buildings.get(b))
        {
            focus.push(tile_px(b.at) + Vector2::ONE * b.kind.def().size as f32 * T / 2.0);
        }
        let hovering = matches!(self.controls.mode, Mode::Select | Mode::Demolish | Mode::Target(_));
        let c = Ctx {
            m,
            art: &self.art,
            sky: &self.sky,
            ground: &self.ground,
            cam: &self.camera,
            effects: &self.effects,
            view,
            dt,
            t: self.sky.clock,
            wall: self.wall_clock,
            picked: self.controls.selection.buildings(),
            hovered: self.controls.hover.building.filter(|_| hovering),
            chosen: self.controls.selection.units(),
            hovered_unit: self.controls.hover.unit.filter(|_| hovering),
            person: self.controls.selection.person(),
            hovered_person: self.controls.hover.person,
            focus: &focus,
            marks: &self.marks,
            show_health: self.options.show_health,
            quality: self.options.quality,
            planning,
        };
        {
            let _span = perf::span("view.people");
            self.ambient.update(&c);
            let dt = if m.world.speed == 0 { 0.0 } else { dt };
            asks = self.street.update(&c, dt);
        }
        let l = &mut self.layers;
        {
            let _span = perf::span("view.nature");
            self.wild.draw_ground(&c, l);
            scene::draw_nature(&c, l);
        }
        {
            let _span = perf::span("view.buildings");
            scene::draw_buildings(&c, l);
        }
        {
            let _span = perf::span("view.squads");
            self.squads.draw(&c, l);
        }
        {
            let _span = perf::span("view.ambient");
            self.ambient.draw(&c, l);
            self.wild.draw(&c, l);
            self.road.draw(&c, l, &self.wild);
            self.street.draw(&c, l);
        }
        self.effects
            .draw(&self.art, view, &mut l.flat, &mut l.sorted, &mut l.over);
        {
            let _span = perf::span("view.weather");
            ambient::weather(&c, l);
        }
        draw_selected(&c, &self.controls, l);
        let trouble = editing::draw(&c, &self.controls, l);
        if let Some(p) = &preview {
            p.draw(&c, self.refused, l);
        }
        self.effects.draw_marks(&self.art, &mut l.top);
        if let Some(band) = self.controls.band() {
            let (a, b) = (self.camera.to_world(band.position), self.camera.to_world(band.end()));
            let line = 2.0 / self.camera.zoom;
            let (px, size) = (self.art.shapes.px, b - a);
            l.top
                .push(Quad::rect(px, a.x, a.y, size.x, size.y, Tint::Good).alpha(0.14));
            let sides = [
                (a.x, a.y, size.x, line),
                (a.x, b.y - line, size.x, line),
                (a.x, a.y, line, size.y),
                (b.x - line, a.y, line, size.y),
            ];
            for (x, y, w, h) in sides {
                l.top.push(Quad::rect(px, x, y, w, h, Tint::Good));
            }
        }
        {
            let _span = perf::span("view.upload");
            for b in l.all() {
                b.upload();
            }
        }
        let _span = perf::span("view.labels");
        let tag = self.name_tag(m);
        self.labels.draw(
            m,
            &self.camera,
            &self.effects,
            &self.art,
            self.controls.hover.building,
            &tag,
        );
        self.refused = (self.refused - dt).max(0.0);
        if let Some(p) = preview {
            self.controls.report(p.verdict);
        }
        if let Some(v) = trouble {
            self.controls.report(v);
        }
        asks
    }

    /// Whom the pointer is on, or whose stone, and where to write it.
    fn name_tag(&self, m: &Mirror) -> Option<(Vector2, String)> {
        let h = self.controls.hover;
        if let Some(p) = h.person {
            let (at, name) = (self.street.find(p)?, street::name_of(m, p)?);
            return Some((at - Vector2::new(0.0, 19.0), name.to_string()));
        }
        let bare = h.unit.is_none() && h.building.is_none() && self.controls.mode == Mode::Select;
        let stone = h.tile.filter(|_| bare).and_then(|t| street::stone_at(m, t))?;
        let up = if stone.statue { 36.0 } else { 17.0 };
        Some((tile_px(stone.at) + Vector2::new(8.0, 13.0 - up), stone.name.clone()))
    }

    /// Sends the townsfolk home and settles eased values.
    #[cfg(feature = "fixture")]
    pub fn pose(&mut self) {
        self.ambient.clear();
        self.street = Street::default();
        self.effects.clear();
        self.squads.clear();
    }

    pub fn home(&self, m: &Mirror) -> Vector2 {
        let capital = m.my_civ.and_then(|c| m.civ(c)).and_then(|c| c.capital);
        let is_mine = |b: &&BuildingView| b.kind == BuildingKind::TownCenter && Some(b.owner) == m.my_civ;
        let town = || {
            m.buildings
                .values()
                .find(is_mine)
                .map(|b| tile_px(b.at) + Vector2::ONE * 1.5 * T)
        };
        // The capital is given by its middle tile.
        (capital.map(|at| tile_px(at) + Vector2::ONE * 0.5 * T))
            .or_else(town)
            .unwrap_or(tile_px(m.start))
    }

    /// Sends the camera somewhere, and the cursor of a gamepad with it.
    pub fn fly_to(&mut self, to: Vector2) {
        self.camera.go_to(to);
        self.send_pad(to);
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.controls.events)
    }
}

fn edge_push(w: &Window) -> Vector2 {
    const EDGE: f32 = 5.0;
    let axis = |v: f32, max: f32| match v {
        v if v < EDGE => -1.0,
        v if v > max - EDGE => 1.0,
        _ => 0.0,
    };
    let inside = Rect2::new(Vector2::ZERO, w.size).grow(1.0).contains_point(w.mouse);
    if inside {
        Vector2::new(axis(w.mouse.x, w.size.x), axis(w.mouse.y, w.size.y))
    } else {
        Vector2::ZERO
    }
}
