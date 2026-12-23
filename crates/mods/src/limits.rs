//! How much of anything there may be. Generous for people, tight for machines.

use hm_content::{BuildingKind, Dilemma, UnitKind};

/// One text file.
pub const FILE: usize = 1024 * 1024;
/// One picture, packed.
pub const PICTURE: usize = 256 * 1024;
/// Side of a picture in pixels.
pub const PICTURE_SIDE: u32 = 128;
pub const PICTURES: usize = 32;
/// Everything in one pack, and in all packs of one world.
pub const PACK: usize = 2 * 1024 * 1024;
pub const PACKS: usize = 8 * 1024 * 1024;
/// Files in a pack, and mods in a world.
pub const FILES: usize = 96;
pub const MODS: usize = 16;
/// Levels of tables within tables. Nothing here needs more than seven.
pub const DEPTH: usize = 12;
/// Dots in one line, outside of texts.
pub const DOTS: usize = 200;
/// Complaints about one thing. After that nobody reads on.
pub const PROBLEMS: usize = 40;

pub const NAME: usize = 40;
pub const LINE: usize = 160;
pub const TEXT: usize = 700;
/// Letters in an id.
pub const ID: usize = 32;

pub const MAP_LEAST: u16 = 64;
pub const MAP_MOST: u16 = 512;
pub const STARTS: usize = 32;
pub const SITES: usize = 200;
pub const HERDS: usize = 120;

pub const BUILDINGS: usize = BuildingKind::SPARE.len();
pub const UNITS: usize = UnitKind::SPARE.len();
pub const STORIES: usize = Dilemma::SPARE.len();
pub const ANSWERS: usize = 4;
pub const MOODS: usize = 200;
pub const HAPPENINGS: usize = 64;
pub const OUTCOMES: usize = 24;
/// Entries of a list of names, which are counted in a byte.
pub const NAMES: usize = 256;
pub const REALMS: usize = 15;
