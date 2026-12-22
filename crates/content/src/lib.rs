//! Static game data for Hearthmoor: every building, unit, technology, policy and
//! resource in the game, as plain Rust tables.
//!
//! This crate has no behaviour. The simulation reads it for rules, the client reads
//! it for names, costs and tooltips, and art files are named after each `id()`.

#[macro_use]
mod macros;

mod building;
mod civ;
mod focus;
mod governor;
mod legacy;
mod resource;
mod tech;
mod terrain;
mod unit;

pub use building::*;
pub use civ::*;
pub use focus::*;
pub use governor::*;
pub use legacy::*;
pub use resource::*;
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
