//! Heroes and what they do: a few of a realm's people who learn, lead squads, carry relics and go on expeditions.
//!
//! A hero is somebody from the register of people (see `folk`) with a calling. Expeditions go to places on the map, off its
//! edge, or to the first fire. Each is a handful of scenes with a decision, whose odds depend on who went and what they
//! packed; whoever does not decide in time gets the careful way, so nobody has to be there.
//!
//! | module | job |
//! |---|---|
//! | `band` | who becomes a hero, learns, leads, retires and dies |
//! | `relics` | where each relic is, and what those on display do |
//! | `sites` | the places on the map |
//! | `trips` | expeditions from setting out to coming home |
//! | `look` | what players get to see |
//!
//! Everything here rolls its own dice. In a scenario, and so in the first guided game, there are no heroes.

use crate::folk::{Ending, Person};
use crate::rng::Rng;
use crate::*;
use CommandError as Er;

mod band;
mod look;
mod relics;
mod sites;
#[cfg(test)]
mod tests;
mod trips;

pub(crate) use sites::Site;

const SECOND: u64 = TICKS_PER_SECOND as u64;
const MINUTE: u64 = 60 * SECOND;

/// Where a relic is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Lies {
    /// Somewhere out there.
    Hidden,
    Stored(CivId),
    Carried(CivId, u32),
    Shown(CivId, BuildingId),
    /// In the bags of an expedition, for this realm.
    Bagged(CivId, u32),
}

impl Lies {
    pub fn owner(self) -> Option<CivId> {
        match self {
            Lies::Hidden => None,
            Lies::Stored(c) | Lies::Carried(c, _) | Lies::Shown(c, _) | Lies::Bagged(c, _) => Some(c),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Post {
    Home,
    Leading(u32),
    /// With the expedition of this number.
    Away(u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Hero {
    /// In the register of people.
    pub id: u32,
    pub calling: Calling,
    pub xp: u32,
    pub knacks: Vec<Knack>,
    pub post: Post,
    /// Hurt until then.
    pub hurt: u64,
    /// Which of the lines about how they came, and whether they came from elsewhere.
    pub line: u8,
    pub stranger: bool,
    pub since: u64,
    pub trips: u16,
    /// Experience of the squad they lead, as last seen.
    pub seen_xp: f32,
}

/// Somebody at the door who would like to be a hero.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Asking {
    pub id: u32,
    /// Those from elsewhere are not in the register yet.
    pub stranger: Option<Person>,
    pub calling: Calling,
    pub line: u8,
    pub until: u64,
}

/// The heroes of one realm.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Band {
    pub heroes: Vec<Hero>,
    pub asking: Option<Asking>,
    pub next_asking: u64,
    /// Places as this realm last knew them.
    pub known: Vec<Site>,
    pub pieces: u8,
    /// When the ways off the map may be taken again.
    pub rested: u64,
    /// Has been to the first fire.
    pub lit: bool,
    pub done: u32,
    pub past: Vec<PastTrip>,
}

/// What a hero does for the squad they lead: attack, health and speed, as shares.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Lead {
    pub unit: u32,
    pub attack: f32,
    pub hp: f32,
    pub speed: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Heroes {
    on: bool,
    rng: Rng,
    next_id: u32,
    sites: Vec<Site>,
    next_site: u64,
    /// By relic.
    relics: Vec<Lies>,
    /// By realm.
    bands: Vec<Band>,
    trips: Vec<trips::Trip>,
    leads: Vec<Lead>,
    /// Who was first at the first fire: the realm and the hero.
    fire: Option<(CivId, String)>,
}

impl Heroes {
    pub fn new(seed: u64, on: bool) -> Self {
        Self {
            on,
            rng: Rng::new(seed ^ 0x0068_6572_6f73),
            next_id: 1,
            relics: vec![Lies::Hidden; Relic::COUNT],
            ..Self::default()
        }
    }
    /// Guards the indices used here. Part of `Sim::check`.
    pub fn check(&self, map: (u16, u16), civs: usize) -> bool {
        let known = |c: CivId| usize::from(c.0) < civs;
        let on_map = |p: TilePos| p.x < map.0 && p.y < map.1;
        self.relics.len() == Relic::COUNT
            && self.relics.iter().all(|r| r.owner().is_none_or(known))
            && self.bands.len() <= civs
            && self
                .sites
                .iter()
                .chain(self.bands.iter().flat_map(|b| &b.known))
                .all(|s| on_map(s.at))
            && self
                .bands
                .iter()
                .flat_map(|b| &b.heroes)
                .all(|h| h.knacks.len() < HERO_LEVELS)
            && self.trips.iter().all(|t| t.check(&known, &on_map))
            && self.fire.as_ref().is_none_or(|f| known(f.0))
    }
    pub fn band(&self, c: usize) -> Option<&Band> {
        self.bands.get(c)
    }
    /// Who would like to be a hero of a realm just now.
    pub fn asking(&self, c: usize) -> Option<u32> {
        self.band(c)?.asking.as_ref().map(|a| a.id)
    }
    fn lead(&self, unit: UnitId) -> Option<&Lead> {
        self.leads.iter().find(|l| l.unit == unit.0)
    }
    pub fn attack(&self, unit: UnitId) -> f32 {
        self.lead(unit).map_or(0.0, |l| l.attack)
    }
    pub fn hp(&self, unit: UnitId) -> f32 {
        self.lead(unit).map_or(0.0, |l| l.hp)
    }
    pub fn speed(&self, unit: UnitId) -> f32 {
        self.lead(unit).map_or(0.0, |l| l.speed)
    }
    fn hero(&self, c: usize, id: u32) -> Option<&Hero> {
        self.bands.get(c)?.heroes.iter().find(|h| h.id == id)
    }
    fn hero_mut(&mut self, c: usize, id: u32) -> Option<&mut Hero> {
        self.bands.get_mut(c)?.heroes.iter_mut().find(|h| h.id == id)
    }
    /// What a hero carries, by [`Slot`].
    fn gear(&self, id: u32) -> [Option<Relic>; Slot::COUNT] {
        let mut out = [None; Slot::COUNT];
        for (r, l) in Relic::ALL.iter().zip(&self.relics) {
            if matches!(l, Lies::Carried(_, h) if *h == id) {
                out[r.def().slot.index()] = Some(*r);
            }
        }
        out
    }
    /// Everything a hero knows and carries.
    fn gifts(&self, h: &Hero) -> Vec<Gift> {
        let mut out: Vec<Gift> = h.knacks.iter().map(|k| k.def().gift).collect();
        for r in self.gear(h.id).into_iter().flatten() {
            out.extend(r.def().gifts);
        }
        out
    }
    fn crafts(&self, h: &Hero) -> [u8; Craft::COUNT] {
        let def = h.calling.def();
        let mut out = def.crafts;
        let up = h.level() - 1;
        for c in Craft::ALL {
            out[c.index()] += if *c == def.main { up } else { up / 2 };
        }
        for g in self.gifts(h) {
            match g {
                Gift::Craft(c, n) => out[c.index()] += n,
                Gift::Crafts(n) => out.iter_mut().for_each(|c| *c += n),
                _ => {}
            }
        }
        out
    }
}

impl Hero {
    pub fn level(&self) -> u8 {
        1 + HERO_LESSONS.iter().filter(|n| self.xp >= **n).count() as u8
    }
    /// What there is to choose from, if a level has been reached and nothing chosen for it yet.
    pub fn offer(&self) -> Option<[Knack; 2]> {
        let n = self.knacks.len();
        (n + 1 < usize::from(self.level())).then(|| self.calling.def().knacks[n])
    }
    pub fn hurt(&self, now: u64) -> bool {
        self.hurt > now
    }
}

impl Sim {
    pub(crate) fn heroes_on(&self) -> bool {
        self.heroes.on
    }

    /// Puts places into the wild, once the realms of the first day have theirs.
    pub(crate) fn heroes_begin(&mut self) {
        if self.heroes.on {
            self.bands_for_all();
            self.scatter_sites();
        }
    }

    fn bands_for_all(&mut self) {
        while self.heroes.bands.len() < self.civs.len() {
            // Staggered, so that a young world does not have all its heroes at once.
            let next_asking = self.tick + (self.heroes.rng.range(5.0, 8.0) * MINUTE as f32) as u64;
            self.heroes.bands.push(Band {
                next_asking,
                ..Band::default()
            });
        }
    }

    pub(crate) fn heroes_step(&mut self) {
        if !self.heroes.on {
            return;
        }
        self.walkers_step();
        // Each of the others has its own tick of the second.
        match self.tick % SECOND {
            2 => self.trips_step(),
            4 => {
                self.bands_for_all();
                self.bands_step();
            }
            6 => self.relics_step(),
            8 => self.sites_step(),
            _ => {}
        }
    }

    /// What heroes at home and relics on display do for the realm.
    pub(crate) fn hero_mods(&self, c: usize) -> Vec<Effect> {
        let mut out = Vec::new();
        let Some(band) = self.heroes.band(c) else { return out };
        for h in (band.heroes.iter()).filter(|h| h.post == Post::Home && !h.hurt(self.tick)) {
            for g in self.heroes.gifts(h) {
                if let Gift::Home(e) = g {
                    out.push(e);
                }
            }
        }
        for r in self.relics_at_work(c) {
            out.extend(r.def().shown);
        }
        out
    }

    /// The realm is no more. Its heroes scatter, and so do its treasures.
    pub(crate) fn heroes_fall(&mut self, civ: CivId) {
        let c = usize::from(civ.0);
        // What hangs in a hall that somebody has just taken goes to them, not back into the hills.
        self.relics_step();
        for l in &mut self.heroes.relics {
            if l.owner() == Some(civ) {
                *l = Lies::Hidden;
            }
        }
        if let Some(b) = self.heroes.bands.get_mut(c) {
            *b = Band {
                next_asking: u64::MAX,
                ..Band::default()
            };
        }
        self.trips_without(civ);
        self.refresh_leads();
    }

    /// Records something about heroes in the chronicle, if somebody is there to read it.
    fn hero_entry(&mut self, c: usize, text: String) {
        if self.civs[c].controller != Controller::Ai {
            self.chronicle(Some(CivId(c as u16)), ChronicleKind::Heroes, text);
        }
    }

    pub(crate) fn expeditions_done(&self, c: usize) -> u32 {
        self.heroes.band(c).map_or(0, |b| b.done)
    }
    pub(crate) fn heroes_count(&self, c: usize) -> u32 {
        self.heroes.band(c).map_or(0, |b| b.heroes.len() as u32)
    }
    pub(crate) fn relics_owned(&self, c: usize) -> u32 {
        let me = Some(CivId(c as u16));
        self.heroes.relics.iter().filter(|l| l.owner() == me).count() as u32
    }
    pub(crate) fn first_at_fire(&self) -> Option<CivId> {
        self.heroes.fire.as_ref().map(|f| f.0)
    }
    pub(crate) fn fire_seen(&self, c: usize) -> bool {
        self.heroes.band(c).is_some_and(|b| b.lit)
    }
}
