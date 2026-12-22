mod mirror;

use godot::prelude::*;

struct HearthmoorExtension;

#[gdextension]
unsafe impl ExtensionLibrary for HearthmoorExtension {}
