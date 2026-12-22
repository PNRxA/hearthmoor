//! Collects sprites for a frame and hands them to the GPU as one MultiMesh.

use super::{art::Sprite, comfort, perf};
use godot::{
    classes::{
        Mesh, MultiMesh, MultiMeshInstance2D, QuadMesh, RenderingServer, ShaderMaterial, multi_mesh::TransformFormat,
    },
    prelude::*,
};

/// Matches the flag constants in `sprite.gdshader`.
pub mod flag {
    pub const UNLIT: u16 = 1;
    pub const SWAY: u16 = 2;
    pub const OUTLINE: u16 = 4;
    pub const SOLID: u16 = 8;
    pub const FLASH: u16 = 16;
    pub const GHOST: u16 = 32;
    pub const SNOWCAP: u16 = 64;
}

/// Index into the shader's tint table.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Tint {
    #[default]
    None = 0,
    Shadow,
    Good,
    Bad,
    Select,
    White,
    Warn,
    Ink,
    Soot,
    Foe,
    Friend,
    Neutral,
}

/// `(rgb, alpha)` for every [`Tint`].
pub const TINTS: [(u32, f32); 12] = [
    (0xffffff, 1.0),
    (0x1f1b2e, 0.34),
    (0x86c95a, 1.0),
    (0xdd4a3e, 1.0),
    (0xfbdf6b, 1.0),
    (0xffffff, 1.0),
    (0xf0b93f, 1.0),
    (0x1f1b2e, 1.0),
    (0x4d4a58, 1.0),
    (0xf0564a, 1.0),
    (0xd6ff8f, 1.0),
    (0xdbdfdf, 1.0),
];

/// The `i`th of [`TINTS`], in colours that the player can tell apart.
pub fn tint(i: usize) -> (u32, f32) {
    let (usual, a) = TINTS.get(i).copied().unwrap_or((0xffffff, 1.0));
    if comfort::palette() == comfort::Palette::Usual {
        return (usual, a);
    }
    let [bad, fair, good] = comfort::verdicts().map(|[r, g, b]| u32::from_be_bytes([0, r, g, b]));
    let is = |t: Tint| i == t as usize;
    let c = if is(Tint::Good) || is(Tint::Friend) {
        good
    } else if is(Tint::Bad) || is(Tint::Foe) {
        bad
    } else if is(Tint::Warn) {
        fair
    } else {
        usual
    };
    (c, a)
}

#[derive(Clone, Copy)]
pub struct Quad {
    pub sprite: Sprite,
    /// Where the sprite's anchor goes, in art pixels.
    pub x: f32,
    pub y: f32,
    pub sx: f32,
    pub sy: f32,
    pub rot: f32,
    /// Lays the sprite down as a cast shadow: how far the top leans east per pixel of height.
    pub lean: f32,
    pub flip: bool,
    /// 0 = leave team colours alone, otherwise banner index + 1.
    pub team: u8,
    pub flags: u16,
    pub tint: Tint,
    pub alpha: f32,
}

impl Quad {
    pub fn new(sprite: Sprite, x: f32, y: f32) -> Self {
        Self {
            sprite,
            x,
            y,
            sx: 1.0,
            sy: 1.0,
            rot: 0.0,
            lean: 0.0,
            flip: false,
            team: 0,
            flags: 0,
            tint: Tint::None,
            alpha: 1.0,
        }
    }
    /// A plain rectangle: `px` is the one-pixel sprite.
    pub fn rect(px: Sprite, x: f32, y: f32, w: f32, h: f32, tint: Tint) -> Self {
        Self {
            sx: w,
            sy: h,
            tint,
            flags: flag::SOLID | flag::UNLIT,
            ..Self::new(px, x, y)
        }
    }
    pub fn tint(mut self, tint: Tint) -> Self {
        self.tint = tint;
        self
    }
    pub fn team(mut self, team: u8) -> Self {
        self.team = team;
        self
    }
    pub fn flags(mut self, flags: u16) -> Self {
        self.flags |= flags;
        self
    }
    pub fn alpha(mut self, a: f32) -> Self {
        self.alpha = a;
        self
    }
    pub fn flip(mut self, f: bool) -> Self {
        self.flip = f;
        self
    }
    pub fn scale(mut self, sx: f32, sy: f32) -> Self {
        (self.sx, self.sy) = (sx, sy);
        self
    }

    /// Whether any of it can be inside `view`. Generous rather than exact.
    fn touches(&self, view: Rect2) -> bool {
        let s = &self.sprite;
        let (w, h) = (s.w as f32 * self.sx.abs(), s.h as f32 * self.sy.abs());
        let (ox, oy) = (s.ox as f32 * self.sx.abs(), s.oy as f32 * self.sy.abs());
        // Room for outlines and swaying.
        let mut left = ox.max(w - ox).max(ox.abs()) + 3.0;
        let (mut up, mut down) = (oy.max(0.0) + 3.0, (h - oy).max(0.0) + 3.0);
        left += self.lean.abs() * (h + oy.abs());
        if self.rot != 0.0 {
            let reach = left + up + down;
            (left, up, down) = (reach, reach, reach);
        }
        let (a, b) = (view.position, view.end());
        self.x + left > a.x && self.x - left < b.x && self.y + down > a.y && self.y - up < b.y
    }
}

const STRIDE: usize = 16;

pub struct Batch {
    /// What can be seen, in art pixels.
    view: Rect2,
    quads: Vec<Quad>,
    /// Sort depth and insertion order of each quad.
    order: Vec<u64>,
    sorted: bool,
    floats: Vec<f32>,
    mesh: Gd<MultiMesh>,
    capacity: usize,
}

impl Batch {
    /// Adds a child node of `parent` that draws this batch. `sorted` batches draw by depth.
    pub fn new(parent: &mut Gd<Node2D>, material: &Gd<ShaderMaterial>, sorted: bool) -> Self {
        let mut quad = QuadMesh::new_gd();
        quad.set_size(Vector2::ONE);
        quad.set_center_offset(Vector3::new(0.5, 0.5, 0.0));
        let mut mesh = MultiMesh::new_gd();
        mesh.set_transform_format(TransformFormat::TRANSFORM_2D);
        mesh.set_use_colors(true);
        mesh.set_use_custom_data(true);
        mesh.set_mesh(&quad.upcast::<Mesh>());
        mesh.set_custom_aabb(Aabb::new(Vector3::new(-1e5, -1e5, -1.0), Vector3::new(2e5, 2e5, 2.0)));
        let mut node = MultiMeshInstance2D::new_alloc();
        node.set_multimesh(&mesh);
        node.set_material(material);
        parent.add_child(&node);
        RenderingServer::singleton()
            .canvas_item_set_custom_rect_ex(node.get_canvas_item(), true)
            .rect(Rect2::new(Vector2::new(-1e5, -1e5), Vector2::new(2e5, 2e5)))
            .done();
        Self {
            view: Rect2::default(),
            quads: Vec::new(),
            order: Vec::new(),
            sorted,
            floats: Vec::new(),
            mesh,
            capacity: 0,
        }
    }

    /// Starts over. Whatever lies outside `view` will be left out.
    pub fn clear(&mut self, view: Rect2) {
        self.view = view;
        self.quads.clear();
        self.order.clear();
    }

    /// Unsorted batches draw in push order.
    pub fn push(&mut self, q: Quad) {
        debug_assert!(!self.sorted);
        if q.touches(self.view) {
            self.quads.push(q);
        }
    }

    /// `depth` is the world y (art pixels) where the thing touches the ground.
    pub fn push_at(&mut self, depth: f32, q: Quad) {
        debug_assert!(self.sorted);
        if !q.touches(self.view) {
            return;
        }
        let d = ((depth + 4096.0).max(0.0) * 16.0) as u64;
        self.order.push(d << 32 | self.quads.len() as u64);
        self.quads.push(q);
    }

    pub fn upload(&mut self) {
        let n = self.quads.len();
        // The whole buffer goes to the graphics card every frame, so keep little to spare.
        if n > self.capacity || self.capacity > n + n / 2 + 1024 {
            self.capacity = (n + n / 8 + 1).next_multiple_of(256);
            self.mesh.set_instance_count(self.capacity as i32);
        }
        self.mesh.set_visible_instance_count(n as i32);
        if n == 0 {
            return;
        }
        self.floats.clear();
        self.floats.reserve(self.capacity * STRIDE);
        if self.sorted {
            self.order.sort_unstable();
            for o in &self.order {
                write(&mut self.floats, &self.quads[(*o & 0xffff_ffff) as usize], self.view);
            }
        } else {
            for q in &self.quads {
                write(&mut self.floats, q, self.view);
            }
        }
        self.floats.resize(self.capacity * STRIDE, 0.0);
        perf::count("quads", n as f64);
        perf::count("upload.bytes", (self.floats.len() * 4) as f64);
        perf::count("uploads", 1.0);
        self.mesh.set_buffer(&PackedFloat32Array::from(&self.floats[..]));
    }
}

fn write(out: &mut Vec<f32>, q: &Quad, #[allow(unused)] view: Rect2) {
    let s = q.sprite;
    let (w, h) = (s.w as f32 * q.sx, s.h as f32 * q.sy);
    let (ox, oy) = (s.ox as f32 * q.sx, s.oy as f32 * q.sy);
    // Column vectors of the unit quad, and its origin.
    let (mut xx, mut xy, mut yx, mut yy) = (w, 0.0, 0.0, h);
    let (mut px, mut py) = (-ox, -oy);
    if q.flip {
        (xx, px) = (-w, ox);
    }
    if q.rot != 0.0 {
        let (sin, cos) = q.rot.sin_cos();
        (xx, xy, yx, yy) = (xx * cos, xx * sin, -yy * sin, yy * cos);
        (px, py) = (px * cos - py * sin, px * sin + py * cos);
    }
    if q.lean != 0.0 {
        yx -= yy * q.lean;
        px -= py * q.lean;
    }
    let page = (s.y >> 10) as f32;
    #[cfg(feature = "fixture")]
    {
        let part = Rect2::new(Vector2::new(q.x - ox, q.y - oy), Vector2::new(w, h));
        let part = part.intersect(view).unwrap_or_default();
        perf::count("quads.pixels", f64::from(part.size.x * part.size.y));
    }
    out.extend_from_slice(&[
        xx,
        yx,
        0.0,
        q.x + px,
        xy,
        yy,
        0.0,
        q.y + py,
        page + 16.0 * q.team as f32,
        q.flags as f32,
        q.tint as u8 as f32,
        q.alpha,
        s.x as f32,
        (s.y & 1023) as f32,
        s.w as f32,
        s.h as f32,
    ]);
}
