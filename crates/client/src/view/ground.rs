//! Everything the ground and fog shaders read: per-tile textures, light map, minimap and materials.

use super::{
    art::{Art, Ground as Sheet, SHEET_W, terrain_color},
    batch::tint,
    camera::Camera,
    comfort,
    pane::Pane,
    perf,
    sky::Sky,
    stage::Quality,
    util::fbm,
};
use crate::mirror::Mirror;
use godot::{
    classes::{Image, ImageTexture, Shader, ShaderMaterial, image::Format},
    prelude::*,
};
use hm_content::*;
use hm_protocol::*;
use std::collections::HashMap;

/// Light map texels per tile.
const LIGHT_RES: usize = 2;
const NOISE: usize = 256;
const ROAD: u8 = 1;
const BRIDGE: u8 = 2;

/// A byte image that lives on both sides.
struct Buffer {
    data: Vec<u8>,
    w: usize,
    h: usize,
    format: Format,
    texture: Gd<ImageTexture>,
    dirty: bool,
}

impl Buffer {
    fn new(w: usize, h: usize, format: Format, bytes: usize) -> Self {
        let data = vec![0; w * h * bytes];
        let image = Self::image(&data, w, h, format);
        let texture = ImageTexture::create_from_image(&image).expect("a valid image");
        Self {
            data,
            w,
            h,
            format,
            texture,
            dirty: true,
        }
    }
    fn image(data: &[u8], w: usize, h: usize, format: Format) -> Gd<Image> {
        Image::create_from_data(w as i32, h as i32, false, format, &PackedByteArray::from(data)).expect("size matches")
    }
    fn flush(&mut self) {
        if std::mem::take(&mut self.dirty) {
            perf::count("upload.bytes", self.data.len() as f64);
            perf::count("uploads", 1.0);
            self.texture
                .update(&Self::image(&self.data, self.w, self.h, self.format));
        }
    }
}

/// A lamp in the light map, in its texels.
#[derive(Clone, Copy, PartialEq)]
struct Light {
    x: f32,
    y: f32,
    reach: f32,
    power: f32,
}

impl Light {
    /// `[x0, y0, x1, y1]` of what it may reach.
    fn area(&self, w: usize, h: usize) -> [usize; 4] {
        let from = |c: f32| (c - self.reach).max(0.0) as usize;
        let to = |c: f32, n: usize| ((c + self.reach) as usize + 1).min(n);
        [from(self.x).min(w), from(self.y).min(h), to(self.x, w), to(self.y, h)]
    }
}

/// Tiles of the minimap to paint again. More than this many might as well be all.
const MANY: usize = 20_000;

/// `None` stands for all of them.
#[derive(Default)]
struct Stale(Option<Vec<usize>>);

impl Stale {
    fn push(&mut self, i: usize) {
        if let Some(tiles) = &mut self.0 {
            tiles.push(i);
            if tiles.len() > MANY {
                self.0 = None;
            }
        }
    }
    fn all(&mut self) {
        self.0 = None;
    }
    fn any(&self) -> bool {
        self.0.as_ref().is_none_or(|t| !t.is_empty())
    }
    fn take(&mut self) -> Option<Vec<usize>> {
        self.0.replace(Vec::new())
    }
}

/// What the fog over a tile is moving towards: explored, in view.
fn fog_goal(m: &Mirror, i: usize) -> [u8; 2] {
    match m.sight.get(i).copied().unwrap_or_default() {
        Sight::Unknown => [0, 0],
        Sight::Explored => [255, 0],
        Sight::Visible => [255, 255],
    }
}

pub struct Ground {
    pub sprites: Gd<ShaderMaterial>,
    ground: Gd<ShaderMaterial>,
    fog: Gd<ShaderMaterial>,
    ground_pane: Pane,
    /// Missing until everything under the fog is in the tree.
    fog_pane: Option<Pane>,
    w: usize,
    h: usize,
    tiles: Buffer,
    overlay: Buffer,
    sight: Buffer,
    light: Buffer,
    minimap: Buffer,
    /// Building id + 1 on each tile.
    pub occupied: Vec<u32>,
    /// Tiles whose fog is still easing.
    sight_moving: Vec<u32>,
    lights: HashMap<BuildingId, Light>,
    seen_sight: u32,
    seen_buildings: u32,
    minimap_wait: f32,
    minimap_stale: Stale,
    seasons: Option<(Season, Season)>,
    pub overlay_alpha: f32,
}

fn material(path: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    match try_load::<Shader>(path) {
        Ok(s) => m.set_shader(&s),
        Err(e) => godot_error!("cannot load {path}: {e}"),
    }
    m
}

fn set(m: &mut Gd<ShaderMaterial>, key: &str, v: &Variant) {
    m.set_shader_parameter(key, v);
}

pub fn noise_texture() -> Gd<ImageTexture> {
    let mut data = vec![0u8; NOISE * NOISE * 2];
    for y in 0..NOISE {
        for x in 0..NOISE {
            let (u, v) = (x as f32 / NOISE as f32, y as f32 / NOISE as f32);
            // Stretch towards the full range; fractal noise bunches around the middle.
            let wide = |n: f32| ((n - 0.5) * 1.55 + 0.5).clamp(0.0, 1.0);
            let i = (y * NOISE + x) * 2;
            data[i] = (wide(fbm(u, v, 4, 4, 11)) * 255.0) as u8;
            data[i + 1] = (wide(fbm(u, v, 6, 4, 47)) * 255.0) as u8;
        }
    }
    ImageTexture::create_from_image(&Buffer::image(&data, NOISE, NOISE, Format::RG8)).expect("a valid image")
}

impl Ground {
    /// Adds the ground now; call [`Self::add_fog`] once everything under the fog is in the tree.
    pub fn new(parent: &mut Gd<Node2D>, art: &Art) -> Self {
        let sprites = material("res://assets/shaders/sprite.gdshader");
        let ground = material("res://assets/shaders/ground.gdshader");
        let fog = material("res://assets/shaders/fog.gdshader");
        let ground_pane = Pane::new(parent, &ground, false);
        let mut g = Self {
            sprites,
            ground,
            fog,
            ground_pane,
            fog_pane: None,
            w: 1,
            h: 1,
            tiles: Buffer::new(1, 1, Format::RGBA8, 4),
            overlay: Buffer::new(1, 1, Format::RGBA8, 4),
            sight: Buffer::new(1, 1, Format::RG8, 2),
            light: Buffer::new(1, 1, Format::R8, 1),
            minimap: Buffer::new(1, 1, Format::RGB8, 3),
            occupied: vec![0],
            sight_moving: Vec::new(),
            lights: HashMap::new(),
            seen_sight: u32::MAX,
            seen_buildings: u32::MAX,
            minimap_wait: 0.0,
            minimap_stale: Stale::default(),
            seasons: None,
            overlay_alpha: 0.0,
        };
        g.fixed_params(art);
        g
    }

    pub fn add_fog(&mut self, parent: &mut Gd<Node2D>) {
        self.fog_pane = Some(Pane::new(parent, &self.fog, true));
    }

    pub fn follow(&mut self, camera: &Camera) {
        self.ground_pane.follow(camera);
        if let Some(fog) = &mut self.fog_pane {
            fog.follow(camera);
        }
    }

    /// Something to draw without a world.
    pub fn rehearse(&mut self) {
        let all = Rect2::new(Vector2::ZERO, Vector2::ONE * 16.0);
        self.ground_pane.cover(all);
        if let Some(fog) = &mut self.fog_pane {
            fog.cover(all);
        }
    }

    /// Stops drawing while there is no world to show.
    pub fn rest(&mut self) {
        self.ground_pane.rest();
        if let Some(fog) = &mut self.fog_pane {
            fog.rest();
        }
    }

    fn all(&mut self) -> [&mut Gd<ShaderMaterial>; 3] {
        [&mut self.sprites, &mut self.ground, &mut self.fog]
    }

    /// Hands the shaders the colours that depend on the player's eyes.
    pub fn recolor(&mut self, art: &Art) {
        let mut banner_px = Vec::new();
        for row in art.banners() {
            for c in row {
                banner_px.extend_from_slice(&[c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8));
                banner_px.push(255);
            }
        }
        let banners = ImageTexture::create_from_image(&Buffer::image(&banner_px, 4, 17, Format::RGBA8))
            .expect("a valid image")
            .to_variant();
        for m in self.all() {
            set(m, "banners", &banners);
        }
        let tints: PackedVector4Array = (0..24)
            .map(|i| {
                let (c, a) = tint(i);
                let ch = |s: u32| ((c >> s) & 255) as f32 / 255.0;
                Vector4::new(ch(16), ch(8), ch(0), a)
            })
            .collect();
        set(&mut self.sprites, "tints", &tints.to_variant());
        self.minimap_stale.all();
    }

    fn fixed_params(&mut self, art: &Art) {
        self.recolor(art);
        let noise = art.noise.to_variant();
        for m in self.all() {
            set(m, "noise_tex", &noise);
        }
        let sheet = art.texture.to_variant();
        set(&mut self.sprites, "sheet", &sheet);
        set(&mut self.ground, "sheet", &sheet);
        let full: PackedVector4Array = art
            .terrain_full
            .iter()
            .map(|(p, n)| Vector4::new(p.x, p.y, *n as f32, 0.0))
            .collect();
        set(&mut self.ground, "terrain_full", &full.to_variant());
        if let Some(s) = art.shore {
            set(&mut self.ground, "shore", &sheet_param(&s, false).to_variant());
        }
        set(&mut self.ground, "road_row", &art.road_row.to_variant());
        set(&mut self.ground, "bridge_row", &art.bridge_row.to_variant());
        set(&mut self.ground, "border_row", &art.border_row.to_variant());
        debug_assert!(art.height < 16 * 1024 && SHEET_W == 2048);
    }

    /// Starts over for a new session.
    pub fn reset(&mut self, m: &Mirror) {
        (self.w, self.h) = (m.map_w.max(1) as usize, m.map_h.max(1) as usize);
        let (w, h) = (self.w, self.h);
        self.tiles = Buffer::new(w, h, Format::RGBA8, 4);
        self.overlay = Buffer::new(w, h, Format::RGBA8, 4);
        self.sight = Buffer::new(w, h, Format::RG8, 2);
        self.light = Buffer::new(w * LIGHT_RES, h * LIGHT_RES, Format::R8, 1);
        self.minimap = Buffer::new(w, h, Format::RGB8, 3);
        self.occupied = vec![0; w * h];
        self.seen_sight = u32::MAX;
        self.seen_buildings = u32::MAX;
        self.minimap_stale.all();
        self.minimap_wait = 0.0;
        self.sight_moving.clear();
        self.lights.clear();
        for i in 0..w * h {
            self.write_tile(m, i % w, i / w);
        }
        let size = Vector2::new(w as f32, h as f32) * TILE_PX as f32;
        self.ground_pane.cover(Rect2::new(Vector2::ZERO, size));
        let margin = Vector2::ONE * 3000.0;
        if let Some(fog) = &mut self.fog_pane {
            fog.cover(Rect2::new(-margin, size + margin * 2.0));
        }
        let light = self.light.texture.to_variant();
        for mat in self.all() {
            set(mat, "map_px", &size.to_variant());
            set(mat, "light_map", &light);
        }
        let (t, o, s) = (&self.tiles.texture, &self.overlay.texture, &self.sight.texture);
        set(&mut self.ground, "tiles", &t.to_variant());
        set(&mut self.ground, "overlay", &o.to_variant());
        set(&mut self.fog, "sight", &s.to_variant());
    }

    /// Whether the textures fit the mirror's map.
    pub fn is_for(&self, m: &Mirror) -> bool {
        (self.w, self.h) == (m.map_w as usize, m.map_h as usize)
    }

    pub fn minimap(&self) -> Gd<ImageTexture> {
        self.minimap.texture.clone()
    }

    pub fn building_on(&self, x: i32, y: i32) -> Option<BuildingId> {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return None;
        }
        self.occupied[y as usize * self.w + x as usize]
            .checked_sub(1)
            .map(BuildingId)
    }

    fn write_tile(&mut self, m: &Mirror, x: usize, y: usize) {
        let i = y * self.w + x;
        let at = |dx: i32, dy: i32| {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            (nx >= 0 && ny >= 0).then(|| m.tile(TilePos::new(nx as u16, ny as u16)))?
        };
        let out = &mut self.tiles.data[i * 4..i * 4 + 4];
        let Some(t) = at(0, 0) else {
            out.copy_from_slice(&[255, 0, 0, 0]);
            return;
        };
        let sides = [(0, -1, 1u8), (1, 0, 2), (0, 1, 4), (-1, 0, 8)];
        let (mut roads, mut border) = (0, 0);
        for (dx, dy, bit) in sides {
            let n = at(dx, dy);
            if t.road && n.is_some_and(|n| n.road) {
                roads |= bit;
            }
            // Unknown neighbours are left open: a dash there would hint at nothing real.
            if t.owner.is_some() && n.is_some_and(|n| n.owner != t.owner) {
                border |= bit;
            }
        }
        let banner = t.owner.map_or(0, |o| team_of(m, Some(o)));
        let flags = if t.road {
            ROAD | if t.terrain.is_water() { BRIDGE } else { 0 }
        } else {
            0
        };
        out.copy_from_slice(&[t.terrain as u8, roads | border << 4, banner, flags]);
    }

    /// Applies map changes. `dirty` are tile indices drained from the mirror.
    pub fn sync(&mut self, m: &Mirror, dirty: &[u32], recolor: bool, dt: f32) -> bool {
        let buildings_changed = self.seen_buildings != m.buildings_revision;
        // Each change touches five tiles, so a lot of them cost more than doing all.
        if recolor || dirty.len() > self.w * self.h / 5 {
            for i in 0..self.w * self.h {
                self.write_tile(m, i % self.w, i / self.w);
            }
            self.tiles.dirty = true;
            self.minimap_stale.all();
        } else if !dirty.is_empty() {
            for &i in dirty {
                let (x, y) = (i as usize % self.w, i as usize / self.w);
                for (nx, ny) in [
                    (x, y),
                    (x + 1, y),
                    (x, y + 1),
                    (x.wrapping_sub(1), y),
                    (x, y.wrapping_sub(1)),
                ] {
                    if nx < self.w && ny < self.h {
                        self.write_tile(m, nx, ny);
                        self.minimap_stale.push(ny * self.w + nx);
                    }
                }
            }
            self.tiles.dirty = true;
        }
        if buildings_changed {
            self.seen_buildings = m.buildings_revision;
            self.index_buildings(m);
            self.relight(m);
        }
        if self.seen_sight != m.sight_revision {
            self.seen_sight = m.sight_revision;
            self.compare_sight(m);
        }
        if !self.sight_moving.is_empty() {
            self.ease_sight(m, dt);
        }
        self.minimap_wait -= dt;
        if self.minimap_stale.any() && self.minimap_wait <= 0.0 {
            self.minimap_wait = 0.4;
            self.paint_minimap(m);
        }
        for b in [
            &mut self.tiles,
            &mut self.overlay,
            &mut self.sight,
            &mut self.light,
            &mut self.minimap,
        ] {
            b.flush();
        }
        buildings_changed
    }

    fn index_buildings(&mut self, m: &Mirror) {
        let old = std::mem::replace(&mut self.occupied, vec![0; self.w * self.h]);
        for b in m.buildings.values() {
            let size = b.kind.def().size as usize;
            for y in b.at.y as usize..(b.at.y as usize + size).min(self.h) {
                for x in b.at.x as usize..(b.at.x as usize + size).min(self.w) {
                    self.occupied[y * self.w + x] = b.id.0 + 1;
                }
            }
        }
        for (i, (a, b)) in old.iter().zip(&self.occupied).enumerate() {
            if a != b {
                self.minimap_stale.push(i);
            }
        }
    }

    /// Redraws the light map around the lights that have changed. In a big world some building or other changes with
    /// every update, but few of them are lamps going on or off.
    fn relight(&mut self, m: &Mirror) {
        let r = LIGHT_RES as f32;
        let now: HashMap<BuildingId, Light> = (m.buildings.values())
            .filter_map(|b| {
                let (radius, power) = glow(b)?;
                let size = b.kind.def().size as f32;
                // Light spills from the front of a building, a little south of its middle.
                let light = Light {
                    x: (b.at.x as f32 + size / 2.0) * r,
                    y: (b.at.y as f32 + size * 0.72) * r,
                    reach: radius * r,
                    power,
                };
                Some((b.id, light))
            })
            .collect();
        let gone = self.lights.iter().filter(|(id, l)| now.get(id) != Some(l));
        let new = now.iter().filter(|(id, l)| self.lights.get(id) != Some(l));
        let changed: Vec<Light> = gone.chain(new).map(|(_, l)| *l).collect();
        self.lights = now;
        if changed.is_empty() {
            return;
        }
        let (lw, lh) = (self.w * LIGHT_RES, self.h * LIGHT_RES);
        let areas: Vec<[usize; 4]> = if changed.len() > 40 {
            vec![[0, 0, lw, lh]]
        } else {
            changed.iter().map(|l| l.area(lw, lh)).collect()
        };
        for [x0, y0, x1, y1] in areas {
            for y in y0..y1 {
                self.light.data[y * lw + x0..y * lw + x1].fill(0);
            }
            for l in self.lights.values() {
                let [a, b, c, d] = l.area(lw, lh);
                for y in b.max(y0)..d.min(y1) {
                    for x in a.max(x0)..c.min(x1) {
                        let (dx, dy) = ((x as f32 + 0.5 - l.x) / l.reach, (y as f32 + 0.5 - l.y) / l.reach);
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < 1.0 {
                            let shine = (1.0 - d * d).powf(1.4) * l.power;
                            let old = &mut self.light.data[y * lw + x];
                            let sum = 1.0 - (1.0 - *old as f32 / 255.0) * (1.0 - shine);
                            *old = (sum * 255.0) as u8;
                        }
                    }
                }
            }
        }
        self.light.dirty = true;
    }

    /// Lists the tiles whose fog has yet to lift or settle.
    fn compare_sight(&mut self, m: &Mirror) {
        self.sight_moving.clear();
        for (i, px) in self.sight.data.as_chunks::<2>().0.iter().enumerate() {
            if *px != fog_goal(m, i) {
                self.sight_moving.push(i as u32);
                self.minimap_stale.push(i);
            }
        }
    }

    fn ease_sight(&mut self, m: &Mirror, dt: f32) {
        let step = (dt * 480.0).clamp(1.0, 255.0) as u8;
        let data = self.sight.data.as_chunks_mut::<2>().0;
        self.sight_moving.retain(|&i| {
            let px = &mut data[i as usize];
            let goal = fog_goal(m, i as usize);
            for (p, w) in px.iter_mut().zip(goal) {
                *p = if *p < w {
                    p.saturating_add(step).min(w)
                } else {
                    p.saturating_sub(step).max(w)
                };
            }
            *px != goal
        });
        self.sight.dirty = true;
    }

    fn paint_minimap(&mut self, m: &Mirror) {
        let winter = m.world.season == Season::Winter;
        match self.minimap_stale.take() {
            None => (0..self.w * self.h).for_each(|i| self.paint_minimap_tile(m, i, winter)),
            Some(tiles) => tiles.into_iter().for_each(|i| self.paint_minimap_tile(m, i, winter)),
        }
        self.minimap.dirty = true;
    }

    fn paint_minimap_tile(&mut self, m: &Mirror, i: usize, winter: bool) {
        let unknown = [0x2a, 0x24, 0x38];
        let p = TilePos::new((i % self.w) as u16, (i / self.w) as u16);
        let sight = m.sight_at(p);
        let px = match (m.tile(p), sight) {
            (None, _) | (_, Sight::Unknown) => unknown,
            (Some(t), _) => {
                let (r, g, b) = terrain_color(t.terrain);
                let mut c = [r, g, b];
                if winter && !t.terrain.is_water() {
                    c = mix(c, [0xee, 0xf6, 0xf7], 0.6);
                }
                c = match t.feature {
                    Feature::None | Feature::Fish => c,
                    f if f.is_tree() => mix(c, [0x2a, 0x55, 0x40], 0.55),
                    Feature::GoldDeposit => [0xf0, 0xb9, 0x3f],
                    Feature::Stumps | Feature::Saplings => mix(c, [0x3f, 0x74, 0x43], 0.25),
                    Feature::Charred => mix(c, [0x1f, 0x1b, 0x2e], 0.5),
                    _ => mix(c, [0x4d, 0x50, 0x66], 0.45),
                };
                c = match t.cover {
                    Cover::None => c,
                    Cover::Flood => [0x2f, 0x70, 0x9b],
                    Cover::Silt => mix(c, [0x7a, 0x5a, 0x48], 0.5),
                    Cover::Fire if sight == Sight::Visible => [0xf5, 0x8f, 0x3a],
                    // What burnt when somebody last looked will have burnt down since.
                    Cover::Fire | Cover::Ash => mix(c, [0x34, 0x35, 0x4a], 0.6),
                };
                if t.road {
                    c = mix(c, [0xdc, 0xc3, 0x94], 0.8);
                }
                let banner = self.tiles.data[i * 4 + 2];
                if banner > 0 {
                    let edge = self.tiles.data[i * 4 + 1] >> 4 != 0;
                    c = mix(c, banner_rgb(banner), if edge { 0.95 } else { 0.3 });
                }
                if self.occupied[i] > 0 {
                    c = mix(banner_rgb(banner), [255, 255, 255], 0.35);
                }
                if sight == Sight::Explored {
                    mix(c, unknown, 0.45)
                } else {
                    c
                }
            }
        };
        self.minimap.data[i * 3..i * 3 + 3].copy_from_slice(&px);
    }

    pub fn clear_overlay(&mut self) {
        self.overlay.data.fill(0);
        self.overlay.dirty = true;
    }

    /// Paints some tiles of the overlay. Those off the map are skipped.
    pub fn paint_tiles(&mut self, tiles: impl IntoIterator<Item = (i32, i32)>, c: [u8; 4]) {
        for (x, y) in tiles {
            if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
                let i = (y as usize * self.w + x as usize) * 4;
                self.overlay.data[i..i + 4].copy_from_slice(&c);
            }
        }
        self.overlay.dirty = true;
    }

    /// Repaints the overlay from a function of each tile. `None` leaves it clear.
    pub fn paint_overlay(&mut self, f: impl Fn(TilePos) -> Option<[u8; 4]>) {
        for y in 0..self.h {
            for x in 0..self.w {
                let c = f(TilePos::new(x as u16, y as u16)).unwrap_or([0; 4]);
                let i = (y * self.w + x) * 4;
                self.overlay.data[i..i + 4].copy_from_slice(&c);
            }
        }
        self.overlay.dirty = true;
    }

    pub fn set_sky(&mut self, sky: &Sky, art: &Art, quality: Quality) {
        let clouds = if quality == Quality::High { sky.cloud_cover } else { 0.0 };
        let lamps = if quality > Quality::Low { sky.lamps } else { 0.0 };
        let shift = Vector2::new(sky.cloud_shift, sky.cloud_shift * 0.35);
        for m in self.all() {
            set(m, "ambient", &sky.ambient.to_variant());
            set(m, "lamp_power", &lamps.to_variant());
            set(m, "cloud_cover", &clouds.to_variant());
            set(m, "cloud_shift", &shift.to_variant());
            set(m, "saturation", &sky.saturation.to_variant());
            set(m, "snow", &sky.snow.to_variant());
            set(m, "clock", &sky.clock.to_variant());
            set(m, "wind", &comfort::sway(sky.wind).to_variant());
        }
        set(&mut self.fog, "mist", &sky.mist.to_variant());
        set(&mut self.fog, "flash", &sky.flash.to_variant());
        set(&mut self.ground, "turn", &sky.turn.to_variant());
        let pair = (sky.last_season, sky.season);
        if self.seasons != Some(pair) {
            self.seasons = Some(pair);
            self.minimap_stale.all();
            for (key, season) in [("ground_was", pair.0), ("ground_now", pair.1)] {
                let v: PackedVector4Array = art
                    .terrain
                    .iter()
                    .map(|t| sheet_param(&t[season.index()], season == Season::Winter))
                    .collect();
                set(&mut self.ground, key, &v.to_variant());
            }
        }
    }

    /// Grid and territory strengths, and the radius circle as `(x, y, radius)` in tiles.
    pub fn set_aids(&mut self, grid: f32, fill: f32, ring: Option<(Vector3, Color)>) {
        set(&mut self.ground, "grid", &grid.to_variant());
        set(&mut self.ground, "owner_fill", &fill.to_variant());
        set(&mut self.ground, "overlay_alpha", &self.overlay_alpha.to_variant());
        let r = ring.map_or(Vector4::ZERO, |(r, _)| {
            let r = r * TILE_PX as f32;
            Vector4::new(r.x, r.y, r.z, 1.0)
        });
        set(&mut self.ground, "ring", &r.to_variant());
        if let Some((_, c)) = ring {
            set(&mut self.ground, "ring_color", &c.to_variant());
        }
    }
}

fn sheet_param(s: &Sheet, winter: bool) -> Vector4 {
    let bits = u8::from(s.wide) + 2 * u8::from(s.seasonal && winter);
    Vector4::new(s.at.x, s.at.y, s.frames as f32, bits as f32)
}

/// Radius in tiles and strength of the light around a building at night.
fn glow(b: &BuildingView) -> Option<(f32, f32)> {
    use BuildingKind::*;
    if matches!(
        b.state,
        BuildingState::Constructing(_) | BuildingState::Paused | BuildingState::NoWorkers
    ) {
        return None;
    }
    let size = b.kind.def().size as f32;
    if b.state == BuildingState::Burning {
        return Some((size + 3.0, 1.0));
    }
    match b.kind {
        Wall | Farm | Pasture | Garden | Monument | Well | Quarry | ClayPit => None,
        Gate | Watchtower => Some((2.6, 0.6)),
        House => Some((2.3 + 0.25 * b.tier as f32, 0.55 + 0.08 * b.tier as f32)),
        TownCenter => Some((5.5, 1.0)),
        Tavern | Temple | Smelter | Brickworks => Some((size * 0.7 + 2.4, 0.95)),
        k if k.is_wonder() => Some((6.0, 1.0)),
        _ => Some((size * 0.6 + 1.8, 0.7)),
    }
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8)
}

/// Mid shade of a banner for the minimap; `team` is the banner index + 1.
fn banner_rgb(team: u8) -> [u8; 3] {
    const C: [u32; 17] = [
        0x8d94a3, 0xc94450, 0x4a80c8, 0xe0a435, 0x4f944a, 0x8b66c8, 0xe0763a, 0x389a92, 0xd3719b, 0xdccbb0, 0x7888a0,
        0x9dbb3f, 0x62bccf, 0x97684a, 0xa04a80, 0x48b378, 0x4a4860,
    ];
    const SAFE: [u32; 17] = [
        0x8d94a3, 0xd55e00, 0x1272b2, 0xf0e442, 0x109e73, 0x52308c, 0xe69f00, 0x1e505a, 0xcc79a7, 0xf6f2e6, 0x9298a6,
        0xe4eca4, 0x56b4e9, 0x643a1c, 0x7a1e52, 0xb2e2d2, 0x36344a,
    ];
    let usual = comfort::palette() == comfort::Palette::Usual;
    let c = if usual { C } else { SAFE }[(team as usize).min(16)];
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

/// Banner row for the shaders. Raiders and strangers fly black.
pub fn team_of(m: &Mirror, owner: Option<CivId>) -> u8 {
    owner.and_then(|o| m.civ(o)).map_or(16, |c| c.color.min(15) + 1)
}
