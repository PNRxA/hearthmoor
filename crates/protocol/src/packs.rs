//! Mods and scenarios on their way from the server to whoever joins. See `hm-mods` for what is in them.

use serde::{Deserialize, Serialize};

/// Size of one part. The client asks for them one after another, so a slow line is never flooded.
pub const PACK_PART: usize = 48 * 1024;
/// One pack, and all packs of one world. A client asks for nothing larger, and forgets a server that sends more than it said.
pub const MAX_PACK: usize = 2 * 1024 * 1024 + 64 * 1024;
pub const MAX_PACKS: usize = 9 * 1024 * 1024;
pub const MAX_PACK_COUNT: usize = 17;

/// A pack that everybody in this world needs. Its place in the lobby's list is its number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackInfo {
    pub name: String,
    pub version: String,
    /// The scenario of this world rather than a mod.
    pub scenario: bool,
    /// In bytes.
    pub size: u32,
    /// SHA-256 of all of it.
    pub hash: [u8; 32],
}

impl PackInfo {
    pub fn parts(&self) -> u16 {
        (self.size as usize).div_ceil(PACK_PART) as u16
    }
}

/// Whether these are packs that a client may ask for.
pub fn acceptable(packs: &[PackInfo]) -> bool {
    packs.len() <= MAX_PACK_COUNT
        && packs.iter().all(|p| p.size > 0 && p.size as usize <= MAX_PACK)
        && packs.iter().map(|p| p.size as usize).sum::<usize>() <= MAX_PACKS
}
