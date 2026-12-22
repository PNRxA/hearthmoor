//! A full-screen shader drawn once per art pixel instead of once per screen pixel.
//!
//! The ground and the fog are worked out for whole art pixels, so on a big screen many neighbours come out the same.
//! A pane draws them into a texture with one texel for each art pixel in view and enlarges that, which looks no
//! different and costs a fraction: a quarter at the widest zoom on a full HD screen, a sixty-fourth at the closest.

use super::camera::Camera;
use godot::{
    classes::{
        CanvasItemMaterial, Mesh, MeshInstance2D, QuadMesh, ShaderMaterial, Sprite2D, SubViewport,
        canvas_item::TextureFilter, canvas_item_material::BlendMode, sub_viewport::UpdateMode,
    },
    prelude::*,
};

/// Below this many screen pixels for each art pixel the detour is not worth it.
const WORTH_IT: f32 = 1.5;
/// Sizes are rounded up to this, so that zooming does not ask for a new texture every frame.
const GRAIN: i32 = 64;

pub struct Pane {
    /// Straight onto the screen, when an art pixel is about as big as a screen pixel.
    direct: Gd<MeshInstance2D>,
    viewport: Gd<SubViewport>,
    /// The same quad, inside the viewport.
    inside: Gd<MeshInstance2D>,
    enlarged: Gd<Sprite2D>,
    size: Vector2i,
}

impl Pane {
    /// `clear` panes let through what lies beneath them.
    pub fn new(parent: &mut Gd<Node2D>, material: &Gd<ShaderMaterial>, clear: bool) -> Self {
        let mut direct = MeshInstance2D::new_alloc();
        direct.set_material(material);
        parent.add_child(&direct);
        let mut inside = MeshInstance2D::new_alloc();
        inside.set_material(material);
        let size = Vector2i::new(GRAIN, GRAIN);
        let mut viewport = SubViewport::new_alloc();
        viewport.set_size(size);
        viewport.set_transparent_background(clear);
        viewport.set_disable_3d(true);
        viewport.set_disable_input(true);
        viewport.set_update_mode(UpdateMode::DISABLED);
        viewport.add_child(&inside);
        parent.add_child(&viewport);
        let mut enlarged = Sprite2D::new_alloc();
        enlarged.set_centered(false);
        enlarged.set_texture_filter(TextureFilter::NEAREST);
        enlarged.set_visible(false);
        if clear {
            // What was drawn over nothing has its colour multiplied by its opacity already.
            let mut mat = CanvasItemMaterial::new_gd();
            mat.set_blend_mode(BlendMode::PREMULT_ALPHA);
            enlarged.set_material(&mat);
        }
        if let Some(texture) = viewport.get_texture() {
            enlarged.set_texture(&texture);
        }
        parent.add_child(&enlarged);
        Self {
            direct,
            viewport,
            inside,
            enlarged,
            size,
        }
    }

    /// The part of the world it can show, in art pixels.
    pub fn cover(&mut self, rect: Rect2) {
        let mut mesh = QuadMesh::new_gd();
        mesh.set_size(rect.size);
        let c = rect.center();
        mesh.set_center_offset(Vector3::new(c.x, c.y, 0.0));
        let mesh = mesh.upcast::<Mesh>();
        self.direct.set_mesh(&mesh);
        self.inside.set_mesh(&mesh);
    }

    pub fn follow(&mut self, camera: &Camera) {
        let small = camera.scale() >= WORTH_IT;
        if self.enlarged.is_visible() != small {
            self.enlarged.set_visible(small);
            self.direct.set_visible(!small);
        }
        self.viewport.set_update_mode(if small {
            UpdateMode::ALWAYS
        } else {
            UpdateMode::DISABLED
        });
        if !small {
            return;
        }
        let view = camera.view();
        let from = view.position.floor() - Vector2::ONE;
        let need = (view.end().ceil() + Vector2::ONE - from).to_vector2i();
        let round = |v: i32| (v + GRAIN - 1) / GRAIN * GRAIN;
        let need = Vector2i::new(round(need.x), round(need.y));
        let fits = need.x <= self.size.x && need.y <= self.size.y;
        if need != self.size && (!fits || camera.settled()) {
            self.size = need;
            self.viewport.set_size(need);
        }
        self.viewport
            .set_canvas_transform(Transform2D::IDENTITY.translated(-from));
        self.enlarged.set_position(from);
    }

    /// Nobody is looking.
    pub fn rest(&mut self) {
        self.viewport.set_update_mode(UpdateMode::DISABLED);
    }
}
