//! Maps, scenarios and mods made by players: reading, checking, packing. See "Made by players" in docs/ARCHITECTURE.md, and
//! docs/MODDING.md for whoever makes them.
//!
//! All of it may come from strangers. Nothing in it is ever run, and only [`library`] touches files.

pub mod art;
pub mod check;
pub mod edit;
pub mod library;
pub mod limits;
pub mod loadout;
pub mod map;
pub mod pack;
pub mod package;
pub mod read;
mod rules;
pub mod samples;
pub mod scenario;
mod speech;

pub use library::Library;
pub use loadout::{Loadout, Ref};
pub use map::MapFile;
pub use pack::{Hash, Kind, Pack};
pub use package::{Contents, Look, Looks, Mod};
pub use read::{Problem, Problems};
pub use rules::effect_ids;
