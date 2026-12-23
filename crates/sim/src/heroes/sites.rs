//! Places in the wild that are worth an expedition. A few at any time: one that has been emptied fades, and another turns
//! up elsewhere.

use super::*;
use hm_words::known;

/// Tiles of map for each place, and how many there are at least and at most.
const ROOM: usize = 5200;
const FEWEST: usize = 4;
const MOST: usize = 30;
/// Between two new places.
const AGAIN: u64 = MINUTE;
/// How long an emptied place can still be seen.
const FADES: u64 = 4 * MINUTE;
/// Nothing turns up closer to a town than this, or to another place.
const FAR_FROM_TOWNS: f32 = 15.0;
const APART: f32 = 17.0;
/// Up to these distances from the nearest town a place is of depth 1 and 2.
const NEAR: f32 = 36.0;
const MIDDLE: f32 = 62.0;
/// Between two looks for word of somewhere to go, for a realm that knows of nowhere.
const WORD: u64 = 3 * MINUTE;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Site {
    pub id: u32,
    pub quest: Quest,
    pub at: TilePos,
    /// 1..=3
    pub depth: u8,
    /// When it was emptied.
    pub spent: Option<u64>,
}

impl Sim {
    fn sites_wanted(&self) -> usize {
        (usize::from(self.land.w) * usize::from(self.land.h) / ROOM).clamp(FEWEST, MOST)
    }

    pub(super) fn scatter_sites(&mut self) {
        let towns: Vec<CivId> = self.civs.iter().map(|c| c.id).collect();
        for civ in towns {
            self.new_site_near(civ, NEAR);
        }
        for _ in 0..self.sites_wanted() {
            if self.heroes.sites.len() < self.sites_wanted() {
                self.new_site(None);
            }
        }
        self.heroes.next_site = self.tick + AGAIN;
    }

    fn new_site_near(&mut self, civ: CivId, r: f32) -> Option<u32> {
        let at = self.capital(civ)?.center();
        self.new_site(Some((at, r)))
    }

    /// Places something new, around a spot or anywhere.
    fn new_site(&mut self, around: Option<(Pos, f32)>) -> Option<u32> {
        let mut dice = self.heroes.rng.clone();
        let towns: Vec<Pos> = (self.buildings.iter().filter(|b| b.is_town()))
            .map(Building::center)
            .chain(self.starts.iter().map(|s| s.center()))
            .collect();
        let (w, h) = (self.land.w, self.land.h);
        let mut best = None;
        for _ in 0..70 {
            let p = match around {
                Some((c, r)) => {
                    let (a, d) = (dice.range(0.0, std::f32::consts::TAU), dice.range(FAR_FROM_TOWNS, r));
                    let Some(p) = self.on_map(Pos::new(c.x + a.cos() * d, c.y + a.sin() * d)) else {
                        continue;
                    };
                    p.tile()
                }
                None => TilePos::new(dice.below(usize::from(w)) as u16, dice.below(usize::from(h)) as u16),
            };
            if self.fit_for_site(p, &towns) {
                best = Some(p);
                break;
            }
        }
        let shore = best.is_some_and(|p| self.land.disc(p.center(), 2.0).any(|q| self.land.open_water(q)));
        let quest = if shore && dice.chance(0.8) {
            Quest::Wreck
        } else {
            let dry: Vec<Quest> = Quest::PLACES.iter().copied().filter(|q| *q != Quest::Wreck).collect();
            dry[dice.below(dry.len())]
        };
        self.heroes.rng = dice;
        let at = best?;
        let far = (towns.iter())
            .map(|t| t.dist(at.center()))
            .fold(f32::INFINITY, f32::min);
        let depth = match far {
            d if d < NEAR => 1,
            d if d < MIDDLE => 2,
            _ => 3,
        };
        let id = self.heroes.next_id;
        self.heroes.next_id += 1;
        self.heroes.sites.push(Site {
            id,
            quest,
            at,
            depth,
            spent: None,
        });
        Some(id)
    }

    /// Open ground that is nobody's, with nothing on it or close by.
    fn fit_for_site(&self, p: TilePos, towns: &[Pos]) -> bool {
        let c = p.center();
        let edge = p.x < 4 || p.y < 4 || p.x + 4 >= self.land.w || p.y + 4 >= self.land.h;
        !edge
            && towns.iter().all(|t| t.dist(c) >= FAR_FROM_TOWNS)
            && self.heroes.sites.iter().all(|s| s.at.center().dist(c) >= APART)
            && self.pois.iter().all(|o| o.at.center().dist(c) >= 4.0)
            && self.land.disc(c, 1.5).all(|q| {
                let t = self.tile(q);
                t.owner.is_none() && !t.road && self.land.building_at(q).is_none()
            })
            && self.step_cost(None, p).is_some()
            && self.tile(p).feature == Feature::None
    }

    pub(super) fn sites_step(&mut self) {
        let now = self.tick;
        // Emptied, or built over.
        let going = |s: &Site| (self.heroes.trips.iter()).any(|t| t.site == Some(s.id) && t.outbound());
        let keep: Vec<bool> = (self.heroes.sites.iter())
            .map(|s| match s.spent {
                Some(t) => t + FADES > now,
                None => self.land.building_at(s.at).is_none() || going(s),
            })
            .collect();
        let mut keep = keep.iter();
        self.heroes.sites.retain(|_| *keep.next().unwrap_or(&true));

        if now >= self.heroes.next_site {
            self.heroes.next_site = now + AGAIN;
            let open = self.heroes.sites.iter().filter(|s| s.spent.is_none()).count();
            if open < self.sites_wanted() {
                self.new_site_for_somebody();
            }
        }
        let beat = now / SECOND;
        for c in 0..self.heroes.bands.len() {
            if self.civs[c].fallen {
                continue;
            }
            // Not everybody looks around at once.
            if (beat + c as u64).is_multiple_of(2) {
                self.spot_sites(c);
            }
            if (beat + c as u64 * 7).is_multiple_of(WORD / SECOND) {
                let nowhere = !self.heroes.bands[c].known.iter().any(|s| s.spent.is_none());
                if nowhere && self.heroes_count(c) > 0 {
                    self.word_of_a_site(c);
                }
            }
        }
    }

    /// Where the wild has least to offer.
    fn new_site_for_somebody(&mut self) {
        let around = |c: &Civ| {
            let at = self.capital(c.id)?.center();
            let near = (self.heroes.sites.iter()).filter(|s| s.spent.is_none() && s.at.center().dist(at) < MIDDLE);
            Some((near.count(), c.id))
        };
        let poorest = self.civs.iter().filter(|c| !c.fallen).filter_map(around).min();
        let placed = poorest.and_then(|(_, civ)| self.new_site_near(civ, MIDDLE));
        if placed.is_none() {
            self.new_site(None);
        }
    }

    /// Brings what a realm knows in line with what it sees.
    fn spot_sites(&mut self, c: usize) {
        let civ = CivId(c as u16);
        let mut new: Vec<Site> = Vec::new();
        for s in &self.heroes.sites {
            if !self.can_see(civ, s.at) {
                continue;
            }
            match self.heroes.bands[c].known.iter().position(|k| k.id == s.id) {
                Some(k) if self.heroes.bands[c].known[k] == *s => {}
                _ => new.push(s.clone()),
            }
        }
        for s in new {
            self.learn_of(c, s, true);
        }
        let gone: Vec<Site> = (self.heroes.bands[c].known.iter())
            .filter(|k| self.can_see(civ, k.at) && !self.heroes.sites.iter().any(|s| s.id == k.id))
            .cloned()
            .collect();
        for g in gone {
            self.heroes.bands[c].known.retain(|k| k.id != g.id);
            self.tell(civ, NoticeKind::Info, known(g.quest.def().fades, &[]), Some(g.at));
        }
    }

    /// Enters a place on a realm's map as it is now.
    pub(super) fn learn_of(&mut self, c: usize, s: Site, tell: bool) {
        let known = &mut self.heroes.bands[c].known;
        match known.iter_mut().find(|k| k.id == s.id) {
            Some(k) => *k = s,
            None => {
                let (quest, at) = (s.quest, s.at);
                known.push(s);
                // Old rumours make room.
                if known.len() > MOST + 6 {
                    let i = known.iter().position(|k| k.spent.is_some()).unwrap_or(0);
                    known.remove(i);
                }
                if tell {
                    self.tell(
                        CivId(c as u16),
                        NoticeKind::Good,
                        hm_words::known(quest.def().rumour, &[]),
                        Some(at),
                    );
                }
            }
        }
    }

    /// Somebody has heard of a place: the nearest that this realm does not know of, or one that nobody knows of yet.
    pub(super) fn word_of_a_site(&mut self, c: usize) -> bool {
        let civ = CivId(c as u16);
        let Some(home) = self.capital(civ).map(TilePos::center) else {
            return false;
        };
        let known = &self.heroes.bands[c].known;
        let nearest = (self.heroes.sites.iter())
            .filter(|s| s.spent.is_none() && !known.iter().any(|k| k.id == s.id))
            .min_by(|a, b| a.at.center().dist(home).total_cmp(&b.at.center().dist(home)))
            .cloned();
        let nearest = nearest.or_else(|| {
            // The world only holds so many.
            if self.heroes.sites.len() >= self.sites_wanted() + 6 {
                return None;
            }
            let id = self.new_site_near(civ, MIDDLE)?;
            self.heroes.sites.iter().find(|s| s.id == id).cloned()
        });
        let Some(s) = nearest else { return false };
        self.reveal(c, s.at.center(), 4.0);
        self.learn_of(c, s, true);
        true
    }

    pub(super) fn site(&self, id: u32) -> Option<&Site> {
        self.heroes.sites.iter().find(|s| s.id == id)
    }

    pub(super) fn empty_site(&mut self, id: u32) {
        let now = self.tick;
        if let Some(s) = self.heroes.sites.iter_mut().find(|s| s.id == id) {
            s.spent.get_or_insert(now);
        }
    }
}
