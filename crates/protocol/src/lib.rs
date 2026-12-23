//! Wire format shared by server and client: ids, commands, replicated views and the codec.
//!
//! Transport is one WebSocket per player. Every binary frame is one [`ClientMsg`] or [`ServerMsg`].

mod belief;
mod bounds;
mod codec;
mod command;
mod folk;
mod heroes;
mod life;
mod message;
mod nature;
mod packs;
mod trial;
mod view;

pub use belief::*;
pub use bounds::*;
pub use codec::*;
pub use command::*;
pub use folk::*;
pub use heroes::*;
pub use life::*;
pub use message::*;
pub use nature::*;
pub use packs::*;
pub use trial::*;
pub use view::*;

/// Bump on any change to the types in this crate or the enums in `hm-content`.
pub const PROTOCOL_VERSION: u32 = 11;
pub const DEFAULT_PORT: u16 = 7777;
/// Said to guests whom the host has removed, and to nobody else. There is no way back for them.
pub const REMOVED: &str = hm_words::mark!("The host has removed you from this world.");
/// Said to guests who only stood at the door when others needed the room. Clients know it: whoever hears this may come back at once.
pub const CROWDED: &str = hm_words::mark!(
    "This world is crowded, and others were waiting for your place. You can join again whenever you like."
);
/// Frames bigger than this from a client are a protocol violation.
pub const MAX_CLIENT_FRAME: usize = 64 * 1024;
pub const MAX_SERVER_FRAME: usize = 4 * 1024 * 1024;
pub const MAX_CHAT_LEN: usize = 240;
pub const MAX_NAME_LEN: usize = 24;
/// No world is wider or higher than this. Clients refuse a server that claims otherwise.
pub const MAX_MAP_SIDE: u16 = 512;

use serde::{Deserialize, Serialize};

macro_rules! id {
    ($($(#[$m:meta])* $n:ident($t:ty);)+) => { $(
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        pub struct $n(pub $t);
    )+ };
}
id! {
    /// A civilisation, whoever is ruling it.
    CivId(u16);
    /// A connected human. One civ can have several.
    PlayerId(u32);
    BuildingId(u32);
    UnitId(u32);
    PoiId(u32);
    RouteId(u32);
    OfferId(u32);
    /// Somebody who lives in a town. Nobody else ever gets the same number.
    PersonId(u32);
}

/// Tile coordinates. (0, 0) is the north-west corner; y grows south.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TilePos {
    pub x: u16,
    pub y: u16,
}

impl TilePos {
    pub const fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }
    pub fn center(self) -> Pos {
        Pos {
            x: self.x as f32 + 0.5,
            y: self.y as f32 + 0.5,
        }
    }
}

/// Continuous position, in tiles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Pos {
    pub x: f32,
    pub y: f32,
}

impl Pos {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn dist(self, o: Pos) -> f32 {
        ((self.x - o.x).powi(2) + (self.y - o.y).powi(2)).sqrt()
    }
    /// The containing tile. Negative or non-finite coordinates clamp to 0.
    pub fn tile(self) -> TilePos {
        TilePos {
            x: self.x as u16,
            y: self.y as u16,
        }
    }
}
