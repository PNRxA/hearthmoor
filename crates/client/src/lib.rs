//! Hearthmoor's Godot extension. GDScript talks to [`game_client::GameClient`]; see `docs/ARCHITECTURE.md`.

mod address;
mod catalog;
mod dict;
mod files;
mod game_client;
mod lan;
mod life;
mod mirror;
mod net;
mod order;
mod view;

use godot::prelude::*;

struct HearthmoorExtension;

#[gdextension]
unsafe impl ExtensionLibrary for HearthmoorExtension {}
