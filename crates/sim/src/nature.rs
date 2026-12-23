//! The land with a will of its own. Woods thin out and grow back (`woods`), floods, fires and storms are announced, come
//! and leave something behind (`hazards`), herds and packs wander about and a few beasts have names (`beasts`), and
//! neighbours help each other out (`relief`).
//!
//! All of it lives in [`Nature`] and rolls its own dice, so a world without a [`Wildness`] is untouched by anything here.
//! What a player may see goes out through [`Sim::nature_for`].

mod beasts;
mod hazards;
mod relief;
#[cfg(test)]
mod tests;
mod woods;

use crate::mods::TempKind;
use crate::*;

const SECOND: u64 = TICKS_PER_SECOND as u64;
const MINUTE: u64 = 60 * SECOND;
/// Nothing bad happens to anyone in the first minutes of a realm.
const FIRST_DANGER: u64 = 11 * MINUTE;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Nature {
    rng: rng::Rng,
    /// Tiles of rivers and lakes, in order.
    fresh: Vec<u32>,
    wind: f32,
    woods: woods::Woods,
    hazards: Vec<hazards::Event>,
    next_id: u32,
    /// By realm.
    fates: Vec<Fate>,
    herds: Vec<beasts::Herd>,
    tales: Vec<beasts::Tale>,
}

/// What nature has in store for a realm, and what the realm has made of it so far.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Fate {
    /// When something may next go wrong.
    next: u64,
    last: Option<Hazard>,
    weathered: u32,
    helped: u32,
    sightings: u32,
}

impl Nature {
    pub fn new(seed: u64, wild: bool, fresh: &[bool]) -> Self {
        if !wild {
            return Self::default();
        }
        let mut rng = rng::Rng::new(seed ^ 0x7769_6c64);
        Self {
            wind: rng.range(0.0, std::f32::consts::TAU),
            fresh: (0..fresh.len() as u32).filter(|i| fresh[*i as usize]).collect(),
            rng,
            ..Self::default()
        }
    }
    /// Guards the indices used here. Part of `Sim::check`.
    pub fn check(&self, tiles: usize, civs: usize) -> bool {
        let on_map = |i: &u32| (*i as usize) < tiles;
        let known = |c: u16| usize::from(c) < civs;
        self.fresh.iter().all(on_map)
            && self.woods.tiles().all(|i| on_map(&i))
            && self.fates.len() <= civs
            && self.hazards.iter().all(|h| h.check(&on_map, &known))
            && self.herds.iter().all(|h| h.check(&on_map))
            && self.tales.iter().all(|t| t.check(&on_map, &known))
    }
}

impl Sim {
    pub(crate) fn wildness(&self) -> Option<Wildness> {
        self.cfg.rules.wildness
    }

    /// Lets the beasts in, once the realms of the first day have their places.
    pub(crate) fn nature_begins(&mut self, herds: &[(Beast, TilePos, u8)]) {
        if self.wildness().is_some() {
            if herds.is_empty() {
                self.release_herds();
            }
            for (kind, at, heads) in herds {
                self.release(*kind, self.land.idx(*at), f32::from(*heads));
            }
            self.write_tales();
        }
    }

    pub(crate) fn nature_step(&mut self) {
        let Some(wild) = self.wildness() else { return };
        // Each part has its own tick of the second, so that no single step does it all.
        match self.tick % SECOND {
            // Both put buildings in trouble, and the first clears away the trouble of the second before.
            1 => {
                self.hazards_step(wild);
                self.herds_step(wild);
            }
            5 => {
                self.tales_step();
                if (self.tick / SECOND).is_multiple_of(30) {
                    let n = &mut self.nature;
                    n.wind = (n.wind + n.rng.range(-0.35, 0.35)).rem_euclid(std::f32::consts::TAU);
                }
            }
            7 if (self.tick / SECOND).is_multiple_of(2) => self.woods_step(wild),
            _ => {}
        }
    }

    fn fate(&mut self, c: usize) -> &mut Fate {
        let n = &mut self.nature;
        while n.fates.len() <= c {
            // Staggered, so that a young world does not have all its troubles at once.
            let next = self.tick + FIRST_DANGER + (n.rng.range(0.0, 9.0) * MINUTE as f32) as u64;
            n.fates.push(Fate {
                next,
                ..Fate::default()
            });
        }
        &mut n.fates[c]
    }

    /// Sends the beasts away and keeps all dangers off, for tests that are about something else.
    #[cfg(test)]
    pub(crate) fn hush(&mut self) {
        self.nature.herds.clear();
        self.nature.tales.clear();
        for c in 0..self.civs.len() {
            self.fate(c).next = u64::MAX;
        }
    }

    /// Lasting gifts of the beasts a realm has settled with.
    pub(crate) fn nature_mods(&self, c: usize) -> impl Iterator<Item = Effect> + '_ {
        let me = Some(CivId(c as u16));
        (self.nature.tales.iter())
            .filter(move |t| t.by == me)
            .flat_map(|t| t.legend.effects(t.fate).iter().copied())
    }

    pub(crate) fn weathered(&self, c: usize) -> u32 {
        self.nature.fates.get(c).map_or(0, |f| f.weathered)
    }
    pub(crate) fn sightings(&self, c: usize) -> u32 {
        self.nature.fates.get(c).map_or(0, |f| f.sightings)
    }
    pub(crate) fn times_helped(&self, c: usize) -> u32 {
        self.nature.fates.get(c).map_or(0, |f| f.helped)
    }
    pub(crate) fn legends_settled(&self, c: usize) -> u32 {
        let me = Some(CivId(c as u16));
        self.nature.tales.iter().filter(|t| t.by == me).count() as u32
    }

    /// Everything `civ` knows about the wild.
    pub fn nature_for(&self, civ: CivId) -> NatureView {
        let (Some(wildness), Some(c)) = (self.wildness(), self.living(civ)) else {
            return NatureView::default();
        };
        NatureView {
            wildness: Some(wildness),
            wind: (self.nature.wind * 8.0).round() / 8.0,
            hazards: self.hazard_views(c),
            herds: self.herd_views(civ),
            legends: self.legend_views(c),
            weathered: self.weathered(c),
            helped: self.times_helped(c),
        }
    }

    // -- for tools --

    /// Calls a danger down on a realm, whatever the season, for examples and pictures. False if there is no place for it.
    pub fn provoke(&mut self, civ: CivId, kind: Hazard, bite: f32) -> bool {
        let (Some(c), Some(town)) = (self.living(civ), self.capital(civ)) else {
            return false;
        };
        // Some of these look around at random.
        for _ in 0..40 {
            if let Some((_, at)) = self.chance_of(c, kind, town.center()) {
                self.foretell(kind, at, bite);
                return true;
            }
        }
        false
    }

    /// Brings a legendary beast close to a realm's capital, for pictures.
    pub fn summon(&mut self, civ: CivId, legend: Legend) -> Option<TilePos> {
        let town = self.capital(civ)?.center();
        let i = self.haunt(legend, Some(town))?;
        let at = self.land.pos_of(i);
        let t = self.nature.tales.iter_mut().find(|t| t.legend == legend)?;
        (t.stirs, t.moves, t.home, t.leg) = (0, u64::MAX, i as u32, Walk::resting(at));
        Some(at)
    }

    // -- small helpers --

    /// Finished buildings of a kind that are not at a standstill, of anyone.
    fn standing(&self, kind: BuildingKind) -> impl Iterator<Item = &Building> {
        self.buildings.iter().filter(move |b| b.kind == kind && b.active())
    }

    /// Works out anew how well farms and pastures around a place do.
    fn refresh_fields(&mut self, around: Pos, r: f32) {
        for b in self.buildings.iter_mut() {
            if matches!(b.def().site, Site::Fertile) && b.center().dist(around) <= r + 3.0 {
                b.site = self.land.site_quality(b.kind, b.at).unwrap_or(0.1);
            }
        }
    }

    fn feel(&mut self, c: usize, kind: TempKind, ticks: u64) {
        let until = self.tick + ticks;
        // Only a mood that is new has to be reckoned with again.
        match self.civs[c].temps.iter_mut().find(|t| t.kind == kind) {
            Some(t) => t.until = t.until.max(until),
            None => self.civs[c].set_temp(kind, until),
        }
    }

    /// Raises a dilemma as soon as the realm has time for it.
    fn ask(&mut self, c: usize, d: Dilemma) {
        if d.is_untold() {
            return;
        }
        let now = self.tick;
        let civ = &mut self.civs[c];
        let pending = civ.life.sequels.iter().any(|s| s.0 == d) || civ.dilemma.is_some_and(|o| o.0 == d);
        if !pending {
            civ.life.sequels.push((d, now));
        }
    }

    /// The same number for the same tile and salt, 0..1.
    fn grain(i: usize, salt: u32) -> f32 {
        let x = (i as u32 ^ salt.wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b);
        let x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
        ((x ^ (x >> 16)) >> 8) as f32 / (1u32 << 24) as f32
    }
}
