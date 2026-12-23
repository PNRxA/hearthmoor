use crate::*;
use hm_words::say;

const MAGIC: &[u8; 4] = b"HMSV";
/// The save format is the exact shape of [`Sim`] and everything in it, including the enums in `hm-content` and
/// `hm-protocol`. **Every change to that shape must bump this**: a field added, removed, reordered or retyped, or an
/// enum variant inserted. Otherwise older saves are reported as damaged instead of as belonging to another version.
const VERSION: u32 = 10;

/// Shown as a message, see `hm-words`.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("{}", say!("this is not a Hearthmoor save"))]
    NotASave,
    #[error("{}", say!("this save was made by a different version of Hearthmoor (save format {found}, this game reads {expected})", found, expected))]
    Version { found: u32, expected: u32 },
    #[error("{}", say!("this world was made with other mods than the ones that are loaded"))]
    OtherMods,
    #[error("{}", say!("the save is damaged: {why}", why = .0.as_str()))]
    Damaged(String),
}

impl Sim {
    pub fn save(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend(VERSION.to_le_bytes());
        out.extend(postcard::to_stdvec(self).expect("a world always serialises"));
        out
    }

    /// Whether these bytes are a save that this version reads, by its first few bytes. What follows them.
    pub fn readable(bytes: &[u8]) -> Result<&[u8], LoadError> {
        let rest = bytes.strip_prefix(MAGIC).ok_or(LoadError::NotASave)?;
        let (version, body) = rest.split_first_chunk::<4>().ok_or(LoadError::NotASave)?;
        let found = u32::from_le_bytes(*version);
        if found != VERSION {
            return Err(LoadError::Version {
                found,
                expected: VERSION,
            });
        }
        Ok(body)
    }

    pub fn load(bytes: &[u8]) -> Result<Self, LoadError> {
        let body = Self::readable(bytes)?;
        let mut sim: Sim = postcard::from_bytes(body).map_err(|e| LoadError::Damaged(e.to_string()))?;
        if sim.book != book::fingerprint() {
            return Err(LoadError::OtherMods);
        }
        sim.check().map_err(|e| LoadError::Damaged(e.into()))?;
        sim.land.rebuild_occupancy(&sim.buildings);
        sim.land.refresh_regions();
        Ok(sim)
    }

    /// Guards every index the simulation relies on.
    fn check(&self) -> Result<(), &'static str> {
        let (w, h) = (self.land.w, self.land.h);
        let n = usize::from(w) * usize::from(h);
        if n == 0 || self.land.tiles.len() != n {
            return Err("the map has the wrong size");
        }
        let civs = self.civs.len();
        let known = |c: CivId| usize::from(c.0) < civs;
        if (self.civs.iter().enumerate()).any(|(i, c)| {
            usize::from(c.id.0) != i
                || c.sight.len() != n
                || c.tech_points.len() != Tech::COUNT
                || c.opinions.keys().chain(&c.met).any(|o| usize::from(*o) >= civs)
        }) {
            return Err("a realm is incomplete");
        }
        if self.land.tiles.iter().any(|t| t.owner.is_some_and(|o| !known(o)))
            || self.pacts.keys().any(|(a, b)| !known(CivId(*a)) || !known(CivId(*b)))
            || (self.offers.iter()).any(|o| !known(o.from) || !known(o.to))
            || self.routes.iter().any(|r| !known(r.civ))
            || self.faiths.creeds.iter().any(|k| !known(k.founder))
            || (self.civs.iter()).any(|c| !c.life.cloak.owners().all(known))
        {
            return Err("something belongs to an unknown realm");
        }
        let sorted = self.buildings.is_sorted() && self.units.is_sorted() && self.pois.is_sorted();
        if !sorted || !self.routes.is_sorted() || !self.offers.is_sorted() {
            return Err("entities are out of order");
        }
        // A place kept for mods that no mod has filled.
        if (self.buildings.iter()).any(|b| !b.kind.exists() || b.queue.iter().any(|q| !q.exists()))
            || self.units.iter().any(|u| !u.kind.exists())
            || (self.civs.iter()).any(|c| {
                let told = c.life.sequels.iter().map(|s| s.0);
                !told.chain(c.dilemma.map(|d| d.0)).all(Dilemma::exists)
            })
        {
            return Err("something in it does not exist");
        }
        let on_map = |p: TilePos| p.x < w && p.y < h;
        if (self.buildings.iter()).any(|b| !known(b.owner) || !on_map(b.at) || !(1..=4).contains(&b.tier))
            || (self.units.iter()).any(|u| u.owner.is_some_and(|o| !known(o)) || !on_map(u.pos.tile()))
            || (self.units.iter()).any(|u| u.cargo.iter().any(|c| c.owner != u.owner || !c.cargo.is_empty()))
            || self.pois.iter().any(|p| !on_map(p.at))
        {
            return Err("something stands outside the world");
        }
        if self.trial.as_ref().is_some_and(|t| !t.known(civs)) {
            return Err("the scenario counts an unknown realm");
        }
        if !self.nature.check(n, civs) {
            return Err("the wild is out of bounds");
        }
        if !self.heroes.check((w, h), civs) {
            return Err("the heroes have lost their way");
        }
        if !self.folk.check(civs) {
            return Err("the register of people is out of order");
        }
        if self.market.history.len() != Resource::COUNT {
            return Err("the market is missing");
        }
        Ok(())
    }
}

/// Stores visibility run-length encoded.
pub(crate) mod packed_sight {
    use super::*;
    use serde::{Deserializer, Serializer, de::Error};

    /// The largest map there can be.
    const MAX_TILES: u32 = MAX_SIDE as u32 * MAX_SIDE as u32;

    pub fn serialize<S: Serializer>(v: &[Sight], s: S) -> Result<S::Ok, S::Error> {
        (v.len() as u32, pack_sight(v)).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Sight>, D::Error> {
        let (len, packed) = <(u32, Vec<u8>)>::deserialize(d)?;
        // `Sim::check` compares it with the map; this only stops a damaged length from claiming gigabytes.
        if len > MAX_TILES {
            return Err(D::Error::custom("the visibility grid is too large"));
        }
        Ok(unpack_sight(&packed, len as usize))
    }
}
