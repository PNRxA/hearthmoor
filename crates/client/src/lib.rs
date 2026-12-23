//! Hearthmoor's Godot extension. GDScript talks to [`game_client::GameClient`]; see `docs/ARCHITECTURE.md`.

mod address;
mod belief;
mod catalog;
mod dict;
mod files;
mod folk;
mod game_client;
mod heroes;
mod lan;
mod life;
mod mirror;
mod nature;
mod net;
mod online;
mod order;
mod packs;
mod say;
mod trial;
mod view;
mod workshop;

use godot::prelude::*;

struct HearthmoorExtension;

#[gdextension]
unsafe impl ExtensionLibrary for HearthmoorExtension {}
