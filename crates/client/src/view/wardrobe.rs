//! Gets the renderer ready behind the title screen: loads the art and has the graphics driver build the shaders, which
//! can take it a good part of a second the first time. Otherwise the curtain would rise on a frozen picture.

use super::{
    art::{Art, Loader},
    batch::{Batch, Quad},
    ground::Ground,
    perf,
};
use godot::{
    classes::{SubViewport, sub_viewport::UpdateMode},
    prelude::*,
};
use std::rc::Rc;

/// Frames to leave the title screen alone at first, and between two pieces of work.
const PATIENCE: u32 = 6;
const EVERY: u32 = 2;

#[derive(Default)]
pub struct Wardrobe {
    loader: Loader,
    frame: u32,
    /// Draws each shader once, out of sight.
    rehearsal: Option<Gd<SubViewport>>,
    ready: bool,
}

impl Wardrobe {
    /// Call it every frame. `parent` is any node in the tree.
    pub fn work(&mut self, parent: &mut Gd<Node>) {
        if self.ready {
            return;
        }
        self.frame += 1;
        if self.frame < PATIENCE || !self.frame.is_multiple_of(EVERY) {
            return;
        }
        if let Some(mut stage) = self.rehearsal.take() {
            stage.queue_free();
            self.ready = true;
        } else if self.loader.step() {
            let art = self.loader.finish();
            let stage = rehearse(&art);
            parent.add_child(&stage);
            self.rehearsal = Some(stage);
        }
    }

    /// The art, loading whatever is still missing.
    pub fn finish(&mut self) -> Rc<Art> {
        let _span = perf::span("start.art");
        self.loader.finish()
    }
}

fn rehearse(art: &Art) -> Gd<SubViewport> {
    let mut root = Node2D::new_alloc();
    let mut ground = Ground::new(&mut root, art);
    let mut sprites = Batch::new(&mut root, &ground.sprites, false);
    sprites.clear(Rect2::new(Vector2::ZERO, Vector2::ONE * 16.0));
    sprites.push(Quad::new(art.shapes.px, 8.0, 8.0));
    sprites.upload();
    ground.add_fog(&mut root);
    ground.rehearse();
    let mut stage = SubViewport::new_alloc();
    stage.set_size(Vector2i::new(16, 16));
    stage.set_disable_3d(true);
    stage.set_update_mode(UpdateMode::ONCE);
    stage.add_child(&root);
    stage
}
