//! Hearthmoor's Godot extension. GDScript talks to [`game_client::GameClient`]; see `docs/ARCHITECTURE.md`.

mod address;
mod belief;
mod catalog;
mod dict;
mod files;
mod folk;
mod game_client;
mod lan;
mod life;
mod mirror;
mod nature;
mod net;
mod order;
mod trial;
mod view;

use godot::prelude::*;

struct HearthmoorExtension;

#[gdextension]
unsafe impl ExtensionLibrary for HearthmoorExtension {}
