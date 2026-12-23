//! Static game data for Hearthmoor: every building, unit, technology, policy and
//! resource in the game, as plain Rust tables.
//!
//! This crate has no behaviour. The simulation reads it for rules, the client reads
//! it for names, costs and tooltips, and art files are named after each `id()`.

#[macro_use]
mod macros;

mod agent;
pub mod book;
mod building;
mod civ;
mod faith;
mod focus;
mod folk;
mod governor;
mod heroes;
mod legacy;
mod nature;
mod options;
mod resource;
mod scenario;
mod tale;
mod tech;
mod terrain;
pub mod texts;
mod unit;

pub use agent::*;
pub use book::{Book, Mood};
pub use building::*;
pub use civ::*;
pub use faith::*;
pub use focus::*;
pub use folk::*;
pub use governor::*;
pub use heroes::*;
pub use legacy::*;
pub use nature::*;
pub use options::*;
pub use resource::*;
pub use scenario::*;
pub use tale::*;
pub use tech::*;
pub use terrain::*;
pub use unit::*;

/// Simulation steps per real second at normal speed.
pub const TICKS_PER_SECOND: u32 = 10;
/// One in-game day (a full light/dark cycle).
pub const TICKS_PER_DAY: u64 = 90 * TICKS_PER_SECOND as u64;
pub const DAYS_PER_SEASON: u64 = 3;
pub const TICKS_PER_SEASON: u64 = TICKS_PER_DAY * DAYS_PER_SEASON;
pub const TICKS_PER_YEAR: u64 = TICKS_PER_SEASON * 4;
/// Side of a square map chunk, in tiles.
pub const CHUNK: u32 = 32;
/// Side of a tile, in art pixels.
pub const TILE_PX: u32 = 16;

#[cfg(test)]
mod tests;
