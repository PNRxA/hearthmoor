//! Loads every atlas into one big texture so the whole world draws from a single sheet.
//!
//! Sprites that are missing from the manifests are replaced with flat placeholders, so the
//! renderer never has to care whether the art exists.

use super::{comfort, ground::noise_texture, perf};
use godot::{
    classes::{FileAccess, Image, ImageTexture, Json, ResourceLoader, Texture2D, image::Format},
    prelude::*,
};
use hm_content::{Resource, *};
use hm_mods::{Look, Looks, art::Picture};
use std::{collections::HashMap, rc::Rc};

/// Kept at 2048 so that texel coordinates survive the half floats of instance data.
pub const SHEET_W: usize = 2048;
const COL: usize = 1024;
const ATLASES: [&str; 7] = ["terrain", "features", "buildings", "units", "fx", "nature", "ui"];
const DIR: &str = "res://assets/atlas/";

/// A region of the sheet holding `n` frames side by side.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sprite {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub ox: i16,
    pub oy: i16,
    pub n: u16,
    /// From the left edge of one frame to the next; 0 when that is the width.
    pub pitch: u16,
    pub fps: f32,
    pub smoke: Option<(i16, i16)>,
}

impl Sprite {
    pub fn frame(mut self, i: usize) -> Self {
        let pitch = if self.pitch > 0 { self.pitch } else { self.w };
        self.x += pitch * (i % self.n.max(1) as usize) as u16;
        self.n = 1;
        self
    }
    /// The frame showing `t` seconds into a loop.
    pub fn at(self, t: f32) -> Self {
        let fps = if self.fps > 0.0 { self.fps } else { 6.0 };
        self.frame((t.max(0.0) * fps) as usize)
    }
    /// The frame for a one-shot animation at `p` in 0..1.
    pub fn once(self, p: f32) -> Self {
        self.frame(((p * self.n as f32) as usize).min(self.n.max(1) as usize - 1))
    }
    /// The lowest `rows` pixel rows.
    pub fn bottom(mut self, rows: u16) -> Self {
        let cut = self.h - rows.min(self.h);
        self.y += cut;
        self.h -= cut;
        self.oy -= cut as i16;
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    South = 0,
    East = 1,
    North = 2,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Anim {
    Idle = 0,
    Walk = 1,
    Attack = 2,
}

#[derive(Clone, Default)]
pub struct FxArt {
    pub smoke: Sprite,
    pub fire: Sprite,
    pub dust: Sprite,
    pub arrow: Sprite,
    pub boulder: Sprite,
    pub sparkle: Sprite,
    pub coin: Sprite,
    pub splash: Sprite,
    pub puff: Sprite,
    pub ping: Sprite,
    /// Selection rings 16, 32, 48 and 64 px wide.
    pub ring: [Sprite; 4],
    /// Footprint corners for 1 to 4 tiles.
    pub frame: [Sprite; 4],
    pub blast: Sprite,
    pub hit: Sprite,
    pub flag: Sprite,
    pub rain: Sprite,
    pub snow: Sprite,
    pub leaf: Sprite,
    pub bird: Sprite,
    pub badge_idle: Sprite,
    pub badge_paused: Sprite,
    pub badge_full: Sprite,
    pub badge_missing: Sprite,
    pub badge_fire: Sprite,
    pub badge_settle: Sprite,
    pub rank: [Sprite; 3],
    /// Over a squad that a hero leads.
    pub captain: Sprite,
    pub life: super::life::LifeArt,
    pub stones: super::street::StoneArt,
}

/// Sprites drawn here rather than by the art pipeline.
#[derive(Clone, Default)]
pub struct Shapes {
    pub px: Sprite,
    /// Soft shadow ellipses, 8 to 80 px wide in steps of 8.
    pub shadow: Vec<Sprite>,
    pub bubble: Sprite,
    pub corner: Sprite,
}

pub type Facings = [Sprite; 3];

#[derive(Clone, Copy)]
pub struct Animal {
    pub idle: Sprite,
    pub walk: Facings,
}

/// A dual-grid sheet: 16 mask cells laid out 4x4, or 4x4 blocks of those when `wide`.
#[derive(Clone, Copy, PartialEq)]
pub struct Ground {
    pub at: Vector2,
    pub frames: u16,
    pub wide: bool,
    /// Drawn for this very season rather than shared by all of them.
    pub seasonal: bool,
}

#[derive(Clone)]
pub struct Art {
    pub texture: Gd<ImageTexture>,
    pub height: usize,
    /// Which pixels of the sheet are drawn, for picking.
    opaque: Vec<u8>,
    pub noise: Gd<ImageTexture>,
    ids: HashMap<String, Sprite>,
    /// `[feature][season][variant]`
    pub feature: Vec<[Vec<Sprite>; 4]>,
    pub deco: HashMap<String, Sprite>,
    pub building: Vec<Sprite>,
    pub night: Vec<Option<Sprite>>,
    pub house: Vec<Vec<Sprite>>,
    pub house_night: Vec<Vec<Option<Sprite>>>,
    pub wall: Vec<Sprite>,
    pub gate: [Sprite; 2],
    pub farm: Vec<Sprite>,
    pub scaffold: Vec<Sprite>,
    pub rubble: Vec<Sprite>,
    /// `[kind][anim][direction]`
    pub unit: Vec<[Facings; 3]>,
    /// `[variant][walk or work][direction]`
    pub villager: Vec<[Facings; 2]>,
    pub sheep: Animal,
    pub deer: Animal,
    pub chicken: Animal,
    pub dog: Animal,
    pub gull: Animal,
    pub poi: Vec<[Sprite; 2]>,
    pub fx: FxArt,
    /// Interface icons shrunk to world scale.
    pub resource: Vec<Option<Sprite>>,
    pub shapes: Shapes,
    /// `[terrain][season]`
    pub terrain: Vec<[Ground; 4]>,
    /// Foam and wet sand, masked by land.
    pub shore: Option<Ground>,
    /// Top-left of four 16x16 full cells for each terrain, and their frame count.
    pub terrain_full: Vec<(Vector2, i32)>,
    /// Rows of sixteen 16x16 cells.
    pub road_row: Vector2,
    pub bridge_row: Vector2,
    pub border_row: Vector2,
    /// 17 rows of 4 colours: the team key, then the banners.
    usual_banners: Vec<[Color; 4]>,
    /// The same in colours that hold up under colour blindness.
    safe_banners: Vec<[Color; 4]>,
    pub from_disk: bool,
}

type Rgb = (u8, u8, u8);

/// The growing sheet while it is being assembled.
struct Sheet {
    px: Vec<u8>,
    h: usize,
    /// Shelf cursor for sprites added by hand.
    cx: usize,
    cy: usize,
    row: usize,
}

impl Sheet {
    fn set(&mut self, x: usize, y: usize, c: Rgb, a: u8) {
        let i = (y * SHEET_W + x) * 4;
        self.px[i..i + 4].copy_from_slice(&[c.0, c.1, c.2, a]);
    }
    fn get(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * SHEET_W + x) * 4;
        self.px[i..i + 4].try_into().unwrap()
    }
    /// Cuts away the margin that all frames leave empty.
    fn trimmed(&self, s: Sprite) -> Sprite {
        let (mut x0, mut y0, mut x1, mut y1) = (s.w, s.h, 0, 0);
        for i in 0..s.n {
            for y in 0..s.h {
                for x in 0..s.w {
                    let px = (s.x + i * s.w + x) as usize;
                    if self.get(px, (s.y + y) as usize)[3] > 0 {
                        (x0, y0) = (x0.min(x), y0.min(y));
                        (x1, y1) = (x1.max(x + 1), y1.max(y + 1));
                    }
                }
            }
        }
        if x1 == 0 {
            return s;
        }
        Sprite {
            x: s.x + x0,
            y: s.y + y0,
            w: x1 - x0,
            h: y1 - y0,
            ox: s.ox - x0 as i16,
            oy: s.oy - y0 as i16,
            pitch: s.w,
            ..s
        }
    }
    fn alloc(&mut self, w: usize, h: usize) -> (usize, usize) {
        if self.cx + w > SHEET_W {
            (self.cx, self.cy, self.row) = (0, self.cy + self.row, 0);
        }
        let at = (self.cx, self.cy);
        self.cx += w + 2;
        self.row = self.row.max(h + 2);
        let need = at.1 + h + 2;
        if need > self.h {
            self.h = need;
            self.px.resize(self.h * SHEET_W * 4, 0);
        }
        at
    }
    /// Draws a new sprite from a function of its pixels.
    fn paint(&mut self, w: usize, h: usize, f: impl Fn(i32, i32) -> Option<(Rgb, u8)>) -> Sprite {
        let (x, y) = self.alloc(w, h);
        for py in 0..h {
            for px in 0..w {
                if let Some((c, a)) = f(px as i32, py as i32) {
                    self.set(x + px, y + py, c, a);
                }
            }
        }
        Sprite {
            x: x as u16,
            y: y as u16,
            w: w as u16,
            h: h as u16,
            n: 1,
            ..Default::default()
        }
    }
    fn paint_text(&mut self, rows: &[&str], colors: &[(char, Rgb)]) -> Sprite {
        let grid: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
        self.paint(grid[0].len(), grid.len(), |x, y| {
            let ch = grid[y as usize][x as usize];
            colors.iter().find(|c| c.0 == ch).map(|c| (c.1, 255))
        })
    }
    /// Copies a 16x16 ground cell of `s` (which may be larger than a tile).
    fn copy_cell(&mut self, s: Sprite, x: usize, y: usize) {
        for py in 0..16i32 {
            for px in 0..16i32 {
                let (sx, sy) = (px + s.ox as i32, py + s.oy as i32);
                if (0..s.w as i32).contains(&sx) && (0..s.h as i32).contains(&sy) {
                    let [r, g, b, a] = self.get(s.x as usize + sx as usize, s.y as usize + sy as usize);
                    self.set(x + px as usize, y + py as usize, (r, g, b), a);
                }
            }
        }
    }
}

fn rgb(hex: u32) -> Rgb {
    ((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

const INK: Rgb = (0x1f, 0x1b, 0x2e);

pub fn terrain_color(t: Terrain) -> (u8, u8, u8) {
    rgb([
        0x22466f, 0x4394b5, 0xe3c48a, 0x6b8a5c, 0xc9a957, 0x79a753, 0x86b956, 0xa3ab90, 0xeef6f7, 0x9c7a58, 0x6b7085,
    ][t.index()])
}

fn feature_color(f: Feature) -> Rgb {
    rgb([
        0, 0x3f7443, 0x2d6150, 0x5d9447, 0xb8414a, 0xb9d166, 0x8d94a3, 0xbf5a35, 0xbd9c70, 0xf0b93f, 0x6bbccb,
        0x82533f, 0x86b34f, 0x34354a, 0x5c3a37,
    ][f.index()])
}

fn building_color(k: BuildingKind) -> Rgb {
    rgb(match k.def().category {
        BuildCategory::Civic => 0xcc6549,
        BuildCategory::Gathering => 0xb38a45,
        BuildCategory::Industry => 0x7a5a48,
        BuildCategory::Military => 0x6b7085,
        BuildCategory::Infrastructure => 0x5a88bd,
        BuildCategory::Wonder => 0xfbdf6b,
    })
}

fn load_image(path: &str) -> Option<Gd<Image>> {
    if !ResourceLoader::singleton().exists(path) {
        return None;
    }
    let mut img = try_load::<Texture2D>(path).ok()?.get_image()?;
    if img.is_compressed() {
        img.decompress();
    }
    img.convert(Format::RGBA8);
    Some(img)
}

fn load_json(path: &str) -> Option<VarDictionary> {
    if !FileAccess::file_exists(path) {
        return None;
    }
    let text = FileAccess::get_file_as_string(path);
    Json::parse_string(&text).try_to::<VarDictionary>().ok()
}

fn num(d: &VarDictionary, key: &str) -> f32 {
    d.get(key).and_then(|v| v.try_to::<f64>().ok()).unwrap_or(0.0) as f32
}

/// Loads the art in pieces of a few milliseconds each, so that it can be done behind the title screen.
#[derive(Default)]
pub struct Loader {
    ids: HashMap<String, Sprite>,
    /// Pixels, place on the sheet and size.
    images: Vec<(PackedByteArray, usize, usize, usize, usize)>,
    heights: [usize; 2],
    /// Interface icons are not for the sheet. A few are copied over at world scale.
    icons: Option<Icons>,
    noise: Option<Gd<ImageTexture>>,
    next: usize,
    done: Option<Rc<Art>>,
}

struct Icons {
    ids: HashMap<String, Sprite>,
    pixels: PackedByteArray,
    w: usize,
}

impl Loader {
    /// Does the next piece. True once there is nothing left.
    pub fn step(&mut self) -> bool {
        match self.next {
            n if n < ATLASES.len() => self.load(ATLASES[n]),
            n if n == ATLASES.len() => self.noise = Some(noise_texture()),
            _ if self.done.is_none() => {
                let _span = perf::span("start.art.assemble");
                self.done = Some(Rc::new(self.pack()));
            }
            _ => return true,
        }
        self.next += 1;
        self.done.is_some()
    }

    /// All of it, now.
    pub fn finish(&mut self) -> Rc<Art> {
        while !self.step() {}
        self.done.clone().expect("the last step makes it")
    }

    fn load(&mut self, name: &str) {
        let manifest = {
            let _span = perf::span("start.art.json");
            load_json(&format!("{DIR}{name}.json"))
        };
        let img = {
            let _span = perf::span("start.art.image");
            load_image(&format!("{DIR}{name}.png"))
        };
        let (Some(manifest), Some(img)) = (manifest, img) else {
            return;
        };
        let (w, h) = (img.get_width() as usize, img.get_height() as usize);
        if w > SHEET_W {
            godot_warn!("atlas {name} is wider than {SHEET_W} px and was skipped");
            return;
        }
        if name == "ui" {
            let mut ids = HashMap::new();
            read_frames(&manifest, (0, 0, w, h), &mut ids);
            let pixels = img.get_data();
            self.icons = Some(Icons { ids, pixels, w });
            return;
        }
        let heights = &mut self.heights;
        let (x, y) = if w > COL {
            let y = heights[0].max(heights[1]);
            *heights = [y + h; 2];
            (0, y)
        } else {
            let c = usize::from(heights[1] < heights[0]);
            heights[c] += h;
            (c * COL, heights[c] - h)
        };
        read_frames(&manifest, (x, y, w, h), &mut self.ids);
        self.images.push((img.get_data(), x, y, w, h));
    }

    fn pack(&mut self) -> Art {
        let top = self.heights[0].max(self.heights[1]);
        let mut sheet = Sheet {
            px: vec![0; SHEET_W * top * 4],
            h: top,
            cx: 0,
            cy: top,
            row: 0,
        };
        let images = std::mem::take(&mut self.images);
        for (data, x, y, w, h) in &images {
            for (r, row) in data.as_slice().chunks_exact(w * 4).take(*h).enumerate() {
                let at = ((y + r) * SHEET_W + x) * 4;
                sheet.px[at..at + w * 4].copy_from_slice(row);
            }
        }
        let mut ids = std::mem::take(&mut self.ids);
        // Lit windows come as large as the building around them, and most of that is empty.
        for (id, s) in &mut ids {
            if id.starts_with("b/") && id.ends_with("/night") {
                *s = sheet.trimmed(*s);
            }
        }
        let noise = self.noise.take().unwrap_or_else(noise_texture);
        Art::assemble(ids, self.icons.take(), sheet, noise, !images.is_empty())
    }
}

/// Reads the frames of an atlas that lies at `(x, y)` and is `w` by `h` pixels big.
fn read_frames(
    manifest: &VarDictionary,
    (x, y, w, h): (usize, usize, usize, usize),
    ids: &mut HashMap<String, Sprite>,
) {
    let frames = manifest
        .get("frames")
        .and_then(|v| v.try_to::<VarDictionary>().ok())
        .unwrap_or_default();
    for (id, f) in frames.iter_shared() {
        let Ok(f) = f.try_to::<VarDictionary>() else { continue };
        let smoke = f.get("smoke").and_then(|v| v.try_to::<VarArray>().ok()).and_then(|a| {
            let p = |i| a.get(i).and_then(|v: Variant| v.try_to::<f64>().ok());
            Some((p(0)? as i16, p(1)? as i16))
        });
        let s = Sprite {
            x: x as u16 + num(&f, "x") as u16,
            y: y as u16 + num(&f, "y") as u16,
            w: num(&f, "w") as u16,
            h: num(&f, "h") as u16,
            ox: num(&f, "ox") as i16,
            oy: num(&f, "oy") as i16,
            n: (num(&f, "n") as u16).max(1),
            pitch: num(&f, "w") as u16,
            fps: num(&f, "fps"),
            smoke,
        };
        let inside = s.x as usize + s.w as usize * s.n as usize <= x + w && (s.y + s.h) as usize <= y + h;
        if inside && s.w > 0 && s.h > 0 {
            ids.insert(id.to_string(), s);
        }
    }
}

impl Art {
    /// The same with everything that mods have added or painted over.
    pub fn dressed(&self, looks: &Looks) -> Rc<Art> {
        let mut art = self.clone();
        let own = |l: &Look<BuildingKind>| if let Look::Own(p) = l { Some(p.clone()) } else { None };
        let pictures: Vec<Picture> = looks
            .buildings
            .iter()
            .filter_map(own)
            .chain(looks.repainted.iter().map(|r| r.1.clone()))
            .collect();
        let mut sprites = art.hang(&pictures).into_iter();
        // Repainted ones first, so that whoever looks like them does.
        let added = sprites
            .by_ref()
            .take(pictures.len() - looks.repainted.len())
            .collect::<Vec<_>>();
        for ((k, p), s) in looks.repainted.iter().zip(sprites) {
            art.building[k.index()] = anchored(s, 0, p.h as i16 - 16 * k.def().size as i16);
            art.night[k.index()] = None;
        }
        let mut added = added.into_iter();
        for (l, k) in looks.buildings.iter().zip(BuildingKind::SPARE) {
            let (s, night) = match l {
                Look::Like(BuildingKind::House) => (art.house[0][0], art.house_night[0].first().copied().flatten()),
                Look::Like(BuildingKind::Farm) => (art.farm[Season::Summer.index()], None),
                Look::Like(a) => (art.building[a.index()], art.night[a.index()]),
                Look::Own(p) => {
                    let s = added.next().unwrap_or_default();
                    (anchored(s, 0, p.h as i16 - 16 * k.def().size as i16), None)
                }
            };
            (art.building[k.index()], art.night[k.index()]) = (s, night);
        }
        for (like, k) in looks.units.iter().zip(UnitKind::SPARE) {
            art.unit[k.index()] = art.unit[like.index()];
        }
        Rc::new(art)
    }

    /// Puts pictures below everything else on a sheet of our own.
    fn hang(&mut self, pictures: &[Picture]) -> Vec<Sprite> {
        let Some(img) = self.texture.get_image().filter(|_| !pictures.is_empty()) else {
            return vec![Sprite::default(); pictures.len()];
        };
        let mut sh = Sheet {
            px: img.get_data().to_vec(),
            h: self.height,
            cx: 0,
            cy: self.height,
            row: 0,
        };
        let done = pictures.iter().map(|p| {
            sh.paint(p.w as usize, p.h as usize, |x, y| {
                let at = (y as usize * p.w as usize + x as usize) * 4;
                let [r, g, b, a] = p.px[at..at + 4].try_into().ok()?;
                (a > 0).then_some(((r, g, b), a))
            })
        });
        let done = done.collect();
        let sheet = finished(sh);
        (self.texture, self.height, self.opaque) = (sheet.0, sheet.1, sheet.2);
        done
    }

    fn assemble(
        ids: HashMap<String, Sprite>,
        icons: Option<Icons>,
        mut sh: Sheet,
        noise: Gd<ImageTexture>,
        from_disk: bool,
    ) -> Self {
        let get = |id: &str| ids.get(id).copied();
        let seasons: Vec<&str> = Season::ALL.iter().map(|s| s.id()).collect();

        let mut feature = Vec::new();
        for &f in Feature::ALL {
            let c = feature_color(f);
            let (w, h) = if f.is_tree() { (16, 24) } else { (14, 12) };
            let blob = (f != Feature::None).then(|| anchored(blob(&mut sh, w, h, c), 0, h as i16 - 16));
            feature.push(std::array::from_fn(|s| {
                let of = |prefix: String| {
                    (0..4)
                        .filter_map(|v| get(&format!("{prefix}/v{v}")))
                        .collect::<Vec<_>>()
                };
                let mut v = of(format!("f/{}/{}", f.id(), seasons[s]));
                if v.is_empty() {
                    v = of(format!("f/{}", f.id()));
                }
                if v.is_empty() {
                    v.extend(blob);
                }
                v
            }));
        }

        let deco = ids
            .iter()
            .filter_map(|(k, s)| Some((k.strip_prefix("d/")?.to_string(), *s)))
            .collect::<HashMap<_, _>>();

        let mut boxes = HashMap::new();
        let mut house_box = |sh: &mut Sheet, size: u32, c: Rgb| {
            *boxes.entry((size, c)).or_insert_with(|| {
                let (w, h) = (size as usize * 16, size as usize * 16 + 8);
                let s = sh.paint(w, h, |x, y| {
                    let edge = x == 0 || y == 0 || x == w as i32 - 1 || y == h as i32 - 1;
                    let wall = y > h as i32 - 9;
                    Some((
                        if edge {
                            INK
                        } else if wall {
                            (0xe0, 0xd0, 0xb2)
                        } else {
                            c
                        },
                        255,
                    ))
                });
                anchored(s, 0, 8)
            })
        };
        let mut building = Vec::new();
        let mut night = Vec::new();
        // Spare places as well, so that every kind has its number here. See `dressed`.
        for k in BuildingKind::every() {
            let id = format!("b/{}", k.id());
            building.push(get(&id).unwrap_or_else(|| house_box(&mut sh, k.def().size, building_color(k))));
            night.push(get(&format!("{id}/night")));
        }
        let mut house = Vec::new();
        let mut house_night = Vec::new();
        for t in 1..=4 {
            let id = |v: u32| format!("b/house/t{t}/v{v}");
            let mut v: Vec<_> = (0..3).filter_map(|v| get(&id(v))).collect();
            house_night.push(
                (0..3)
                    .filter(|v| get(&id(*v)).is_some())
                    .map(|v| get(&format!("{}/night", id(v))))
                    .collect(),
            );
            if v.is_empty() {
                v.push(building[BuildingKind::House.index()]);
            }
            house.push(v);
        }
        let wall_box = house_box(&mut sh, 1, (0x8d, 0x94, 0xa3));
        let wall = (0..16)
            .map(|m| get(&format!("b/wall/{m}")).unwrap_or(wall_box))
            .collect();
        let gate = ["h", "v"].map(|d| get(&format!("b/gate/{d}")).unwrap_or(building[BuildingKind::Gate.index()]));
        let farm = seasons
            .iter()
            .map(|s| get(&format!("b/farm/{s}")).unwrap_or(building[BuildingKind::Farm.index()]))
            .collect();
        let mut by_size = |sh: &mut Sheet, name: &str, c: Rgb| {
            (1..=4)
                .map(|n| get(&format!("b/{name}/{n}")).unwrap_or_else(|| house_box(sh, n, c)))
                .collect::<Vec<_>>()
        };
        let scaffold = by_size(&mut sh, "scaffold", (0xa8, 0x73, 0x4a));
        let rubble = by_size(&mut sh, "rubble", (0x58, 0x40, 0x3c));

        let mut figure = |id: String, anims: &[&str], c: Rgb| -> Vec<Facings> {
            let mut fallback = None;
            anims
                .iter()
                .map(|a| {
                    ["s", "e", "n"].map(|d| {
                        let mut found = get(&format!("{id}/{a}/{d}"));
                        for (fa, fd) in [(*a, "s"), (anims[0], d), (anims[0], "s"), ("walk", d), ("walk", "s")] {
                            found = found.or_else(|| get(&format!("{id}/{fa}/{fd}")));
                        }
                        found.unwrap_or_else(|| {
                            *fallback.get_or_insert_with(|| anchored(blob(&mut sh, 8, 12, c), 4, 11))
                        })
                    })
                })
                .collect()
        };
        let unit = UnitKind::every()
            .map(|k| {
                let c = if k.is_military() {
                    (0x90, 0x00, 0x90)
                } else {
                    (0xc9, 0x97, 0x5d)
                };
                figure(format!("u/{}", k.id()), &["idle", "walk", "attack"], c)
                    .try_into()
                    .unwrap()
            })
            .collect();
        let villager = (0..FIGURES)
            .map(|v| {
                figure(format!("u/villager/v{v}"), &["walk", "work"], (0xb8, 0x7a, 0x58))
                    .try_into()
                    .unwrap()
            })
            .collect();
        let mut animal = |name: &str, w: usize, h: usize, c: u32| {
            let id = |a: &str| get(&format!("u/{name}/{a}"));
            let any = id("walk/e")
                .or_else(|| id("fly"))
                .unwrap_or_else(|| anchored(blob(&mut sh, w, h, rgb(c)), w as i16 / 2, h as i16 - 1));
            Animal {
                idle: id("idle").unwrap_or(any.frame(0)),
                walk: ["s", "e", "n"].map(|d| id(&format!("walk/{d}")).unwrap_or(any)),
            }
        };
        let sheep = animal("sheep", 9, 7, 0xeef6f7);
        let deer = animal("deer", 9, 10, 0xa8734a);
        let chicken = animal("chicken", 5, 5, 0xfcf8e8);
        let dog = animal("dog", 7, 6, 0x82533f);
        let gull = animal("gull", 8, 4, 0xeef6f7);
        let poi_box = anchored(blob(&mut sh, 16, 16, (0x7a, 0x5b, 0xbd)), 0, 0);
        let poi = PoiKind::ALL
            .iter()
            .map(|k| {
                let live = get(&format!("poi/{}", k.id())).unwrap_or(poi_box);
                [live, get(&format!("poi/{}/spent", k.id())).unwrap_or(live)]
            })
            .collect();

        let mut fx = |name: &str, w: usize, h: usize, c: u32| {
            get(&format!("fx/{name}"))
                .or_else(|| get(name))
                .unwrap_or_else(|| anchored(blob(&mut sh, w, h, rgb(c)), w as i16 / 2, h as i16 / 2))
        };
        let fx = FxArt {
            smoke: fx("smoke", 6, 6, 0xb3bac2),
            fire: fx("fire", 8, 10, 0xf58f3a),
            dust: fx("dust", 8, 6, 0xdcc394),
            arrow: fx("arrow", 6, 3, 0x5c3a37),
            boulder: fx("boulder", 6, 6, 0x6b7085),
            sparkle: fx("sparkle", 5, 5, 0xfff6b8),
            coin: fx("coin", 6, 6, 0xf0b93f),
            splash: fx("splash", 5, 3, 0xa6e0dc),
            puff: fx("puff", 8, 8, 0xdbdfdf),
            ping: fx("ping", 16, 16, 0xfbdf6b),
            ring: ["16", "32", "48", "64"].map(|n| fx(&format!("select_ring/{n}"), 12, 6, 0xdbdfdf)),
            frame: ["16", "32", "48", "64"].map(|n| fx(&format!("select_box/{n}"), 12, 6, 0xdbdfdf)),
            blast: fx("explosion", 16, 16, 0xf58f3a),
            hit: fx("hit", 8, 8, 0xfff6b8),
            flag: fx("flag", 8, 12, 0x900090),
            rain: fx("rain", 3, 8, 0xa6e0dc),
            snow: fx("snow", 3, 3, 0xffffff),
            leaf: fx("leaf", 4, 4, 0xe08a3c),
            badge_idle: fx("badge/no_workers", 12, 12, 0xb8414a),
            badge_paused: fx("badge/paused", 12, 12, 0x3f609c),
            badge_full: fx("badge/storage_full", 12, 12, 0xcf8b32),
            badge_missing: fx("badge/missing_input", 12, 12, 0x7a5a48),
            badge_fire: fx("badge/burning", 12, 12, 0xdd5633),
            badge_settle: fx("badge/settle", 12, 12, 0x2f5140),
            rank: ["1", "2", "3"].map(|n| fx(&format!("badge/rank{n}"), 5, 5, 0xf0b93f)),
            captain: fx("badge/captain", 11, 11, 0xf0b93f),
            life: super::life::LifeArt::load(&get),
            stones: super::street::StoneArt::load(&get),
            bird: fx("bird", 7, 4, 0x3a3150),
        };

        let resource = Resource::ALL
            .iter()
            .map(|r| {
                let icons = icons.as_ref()?;
                let icon = icons.ids.get(&format!("icon/{}", r.id()))?;
                Some(half(&mut sh, icons, *icon))
            })
            .collect();
        let shapes = shapes(&mut sh);

        // Ground cells are re-laid in regular rows so the terrain shader can find them by arithmetic.
        let ground = |id: &str, seasonal: bool| {
            let wide = get(&format!("{id}/wide")).filter(|s| s.w == 256 && s.h == 256);
            let s = wide.or_else(|| get(id).filter(|s| s.w == 64 && s.h == 64))?;
            Some(Ground {
                at: corner_of(s),
                frames: s.n,
                wide: wide.is_some(),
                seasonal,
            })
        };
        let shore = ground("t/shore", false);
        let mut terrain = Vec::new();
        let mut terrain_full = Vec::new();
        for &t in Terrain::ALL {
            let c = terrain_color(t);
            let s = get(&format!("t/{}", t.id()))
                .filter(|s| s.w == 64 && s.h == 64)
                .unwrap_or_else(|| {
                    sh.paint(64, 64, |x, y| {
                        let mask = (y / 16) * 4 + x / 16;
                        let (fx, fy) = ((x % 16) as f32 / 15.0, (y % 16) as f32 / 15.0);
                        let on = |bit: i32| if mask & bit != 0 { 1.0 } else { 0.0 };
                        let v = (on(1) * (1.0 - fx) + on(2) * fx) * (1.0 - fy) + (on(4) * (1.0 - fx) + on(8) * fx) * fy;
                        (v > 0.49).then_some((c, 255))
                    })
                });
            terrain.push(std::array::from_fn(|i| {
                let id = format!("t/{}", t.id());
                ground(&format!("{id}/{}", seasons[i]), true)
                    .or_else(|| ground(&id, false))
                    .unwrap_or(Ground {
                        at: corner_of(s),
                        frames: s.n,
                        wide: false,
                        seasonal: false,
                    })
            }));
            let mut n = 0;
            let cells: Vec<Sprite> = (0..4)
                .map(|v| {
                    let cell = get(&format!("t/{}/v{v}", t.id())).filter(|s| s.w == 16 && s.h == 16);
                    n = n.max(cell.map_or(s.n, |c| c.n));
                    cell.unwrap_or(Sprite {
                        x: s.x + 48,
                        y: s.y + 48,
                        w: 16,
                        h: 16,
                        ox: 0,
                        oy: 0,
                        ..s
                    })
                })
                .collect();
            let (x, y) = sh.alloc(64, 16 * n as usize);
            for (v, cell) in cells.iter().enumerate() {
                for f in 0..n as usize {
                    // Sheet frames sit 64 px apart, standalone cells 16 px.
                    let step = if cell.w == 16 && cell.x >= s.x && cell.x < s.x + 64 * s.n && cell.y == s.y + 48 {
                        64
                    } else {
                        16
                    };
                    let src = Sprite {
                        x: cell.x + (step * (f % cell.n as usize)) as u16,
                        ox: 0,
                        oy: 0,
                        ..*cell
                    };
                    sh.copy_cell(src, x + v * 16, y + f * 16);
                }
            }
            terrain_full.push((Vector2::new(x as f32, y as f32), n as i32));
        }
        let mut row = |name: &str, fallback: &dyn Fn(i32, i32, i32) -> Option<(Rgb, u8)>| {
            let blank: Vec<Sprite> = (0..16)
                .map(|m| get(&format!("{name}/{m}")).unwrap_or_else(|| sh.paint(16, 16, |x, y| fallback(m, x, y))))
                .collect();
            let (x, y) = sh.alloc(256, 16);
            for (m, s) in blank.iter().enumerate() {
                sh.copy_cell(*s, x + m * 16, y);
            }
            Vector2::new(x as f32, y as f32)
        };
        let arm = |m: i32, x: i32, y: i32, r: i32| {
            let (cx, cy) = (x - 8, y - 8);
            (cx.abs() < r && cy.abs() < r)
                || (m & 1 != 0 && cy < 0 && cx.abs() < r)
                || (m & 2 != 0 && cx >= 0 && cy.abs() < r)
                || (m & 4 != 0 && cy >= 0 && cx.abs() < r)
                || (m & 8 != 0 && cx < 0 && cy.abs() < r)
        };
        let road_row = row("road", &|m, x, y| arm(m, x, y, 5).then_some((rgb(0xbd9c70), 255)));
        let bridge_row = row("bridge", &|m, x, y| arm(m, x, y, 6).then_some((rgb(0xa8734a), 255)));
        let border_row = row("border", &|m, x, y| {
            let hit =
                (m & 1 != 0 && y == 0) || (m & 2 != 0 && x == 15) || (m & 4 != 0 && y == 15) || (m & 8 != 0 && x == 0);
            (hit && (x + y) % 6 < 4).then_some(((0xd0, 0, 0xd0), 255))
        });

        let (texture, height, opaque) = finished(sh);
        Self {
            texture,
            height,
            opaque,
            noise,
            ids,
            feature,
            deco,
            building,
            night,
            house,
            house_night,
            wall,
            gate,
            farm,
            scaffold,
            rubble,
            unit,
            villager,
            sheep,
            deer,
            chicken,
            dog,
            gull,
            poi,
            fx,
            resource,
            shapes,
            terrain,
            shore,
            terrain_full,
            road_row,
            bridge_row,
            border_row,
            usual_banners: load_banners("banners"),
            safe_banners: load_banners("banners_safe"),
            from_disk,
        }
    }

    /// 17 rows of 4 colours: the team key, then the banners as the player wants to see them.
    pub fn banners(&self) -> &[[Color; 4]] {
        if comfort::palette() == comfort::Palette::Usual {
            &self.usual_banners
        } else {
            &self.safe_banners
        }
    }

    pub fn get(&self, id: &str) -> Option<Sprite> {
        self.ids.get(id).copied()
    }

    /// Is the pixel of `s` at `(x, y)` inside its frame drawn?
    pub fn opaque(&self, s: Sprite, x: i32, y: i32) -> bool {
        (0..s.w as i32).contains(&x)
            && (0..s.h as i32).contains(&y)
            && self.opaque[(s.y as usize + y as usize) * SHEET_W + s.x as usize + x as usize] > 0
    }
}

/// The texture, how high it is, and which of its pixels are drawn.
fn finished(sh: Sheet) -> (Gd<ImageTexture>, usize, Vec<u8>) {
    let px = PackedByteArray::from(&sh.px[..]);
    let image = Image::create_from_data(SHEET_W as i32, sh.h as i32, false, Format::RGBA8, &px)
        .expect("sheet size matches its data");
    let texture = ImageTexture::create_from_image(&image).expect("a valid image");
    (texture, sh.h, sh.px.as_chunks::<4>().0.iter().map(|c| c[3]).collect())
}

fn corner_of(s: Sprite) -> Vector2 {
    Vector2::new(s.x as f32, s.y as f32)
}

fn anchored(mut s: Sprite, ox: i16, oy: i16) -> Sprite {
    (s.ox, s.oy) = (ox, oy);
    s
}

/// A lit, outlined lump.
fn blob(sh: &mut Sheet, w: usize, h: usize, c: Rgb) -> Sprite {
    let (rx, ry) = (w as f32 / 2.0, h as f32 / 2.0);
    let light = (c.0.saturating_add(28), c.1.saturating_add(28), c.2.saturating_add(20));
    let mut s = sh.paint(w, h, |x, y| {
        let (dx, dy) = ((x as f32 + 0.5 - rx) / rx, (y as f32 + 0.5 - ry) / ry);
        let d = dx * dx + dy * dy;
        if d > 1.0 {
            None
        } else if d > 0.72 && w > 4 {
            Some((INK, 255))
        } else {
            Some((if dx + dy < -0.2 { light } else { c }, 255))
        }
    });
    (s.ox, s.oy) = (w as i16 / 2, h as i16 / 2);
    s
}

/// Interface icons are exported at 2x; world badges want them at 1x.
fn half(sh: &mut Sheet, icons: &Icons, s: Sprite) -> Sprite {
    let (w, h) = (s.w as usize / 2, s.h as usize / 2);
    let src: Vec<[u8; 4]> = (0..w * h)
        .map(|i| {
            let (x, y) = (s.x as usize + (i % w) * 2, s.y as usize + (i / w) * 2);
            icons.pixels.as_slice().as_chunks::<4>().0[y * icons.w + x]
        })
        .collect();
    let mut out = sh.paint(w, h, |x, y| {
        let [r, g, b, a] = src[y as usize * w + x as usize];
        (a > 0).then_some(((r, g, b), a))
    });
    (out.ox, out.oy) = (w as i16 / 2, h as i16 / 2);
    out
}

fn shapes(sh: &mut Sheet) -> Shapes {
    let px = sh.paint(1, 1, |_, _| Some(((255, 255, 255), 255)));
    let shadow = (1..=10)
        .map(|i| {
            let (w, h) = (i * 8, i * 4 + 2);
            let mut s = sh.paint(w, h, |x, y| {
                let (dx, dy) = (
                    (x as f32 + 0.5) / w as f32 * 2.0 - 1.0,
                    (y as f32 + 0.5) / h as f32 * 2.0 - 1.0,
                );
                let d = dx * dx + dy * dy;
                let core = 1.0 - 3.0 / w as f32;
                (d < 1.0).then_some(((0x1f, 0x1b, 0x2e), if d < core { 255 } else { 130 }))
            });
            (s.ox, s.oy) = (w as i16 / 2, h as i16 / 2);
            s
        })
        .collect();
    let (ink, cream, shade) = (INK, rgb(0xfcf8e8), rgb(0xc2ad98));
    let mut bubble = sh.paint(20, 22, |x, y| {
        let (dx, dy) = ((x - 10).min(9 - x).abs().max(0), y);
        let corner = |r: i32| {
            let cx = if x < 10 { x } else { 19 - x };
            let cy = if y < 9 { y } else { 17 - y };
            cx + cy < r
        };
        if (0..18).contains(&dy) && !corner(3) {
            let edge = x == 0 || x == 19 || y == 0 || y == 17 || corner(4);
            Some((
                if edge {
                    ink
                } else if y >= 15 {
                    shade
                } else {
                    cream
                },
                255,
            ))
        } else if (18..21).contains(&y) {
            let half = 20 - y;
            let d = if x < 10 { 9 - x } else { x - 10 };
            let _ = dx;
            (d <= half).then_some((if d == half { ink } else { shade }, 255))
        } else {
            None
        }
    });
    (bubble.ox, bubble.oy) = (10, 21);
    let corner = sh.paint_text(&["wwww", "w...", "w...", "w..."], &[('w', (255, 255, 255))]);
    Shapes {
        px,
        shadow,
        bubble,
        corner,
    }
}

fn load_banners(kind: &str) -> Vec<[Color; 4]> {
    let hex = |v: Variant| {
        let a = v.try_to::<VarArray>().unwrap_or_default();
        std::array::from_fn(|i| {
            a.get(i)
                .and_then(|c| c.try_to::<GString>().ok())
                .and_then(|c| Color::from_html(&c))
                .unwrap_or(Color::MAGENTA)
        })
    };
    let mut out = Vec::new();
    if let Some(d) = load_json(&format!("{DIR}palette.json")) {
        out.push(hex(d.get("team").unwrap_or_default()));
        for b in d
            .get(kind)
            .and_then(|v| v.try_to::<VarArray>().ok())
            .unwrap_or_default()
            .iter_shared()
        {
            let ramp = b.try_to::<VarDictionary>().ok().and_then(|b| b.get("ramp"));
            out.push(hex(ramp.unwrap_or_default()));
        }
    }
    out.resize(
        17,
        [0x4a4f5e, 0x6b7085, 0x8d94a3, 0xdbdfdf].map(|c| {
            let (r, g, b) = rgb(c);
            Color::from_rgba8(r, g, b, 255)
        }),
    );
    out
}
