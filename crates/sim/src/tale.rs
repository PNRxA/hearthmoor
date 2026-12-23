//! What mods and players' scenarios bring to a realm: added stories, happenings, and the outcomes both are made of. The words for all
//! of it are in `hm_content::tale`; here it is carried out.

use crate::mods::TempKind;
use crate::*;
use hm_words::{known, say};

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
/// Citizens who stay whatever a story says.
const STAYERS: u32 = 4;
/// No story brings more people into a realm that has so many already.
const CROWD: u32 = 5000;
/// Warbands that stories may have on their way to one realm at the same time.
const HORDE: usize = 40;
/// Happenings that come to one realm in the same second. The others have to wait for the next.
const AT_ONCE: usize = 8;

fn ticks(minutes: f32) -> u64 {
    (minutes * MINUTE as f32) as u64
}

impl Sim {
    /// Whether everything a story waits for is so.
    pub(crate) fn ready_for(&self, c: usize, when: &[Trigger]) -> bool {
        when.iter().all(|t| self.is_so(c, *t))
    }

    fn is_so(&self, c: usize, t: Trigger) -> bool {
        let civ = &self.civs[c];
        let me = civ.id;
        match t {
            Trigger::After(m) => self.tick.saturating_sub(self.day_one(c)) >= ticks(m),
            Trigger::PeopleAtLeast(n) => civ.pop >= n,
            Trigger::PeopleAtMost(n) => civ.pop <= n,
            Trigger::Has(r, n) => civ.has(r) >= n,
            Trigger::Lacks(r, n) => civ.has(r) < n,
            Trigger::Owns(k, n) => self.owned(me, k) >= n,
            Trigger::Troops(n) => {
                let mine = |u: &&Unit| u.owner == Some(me) && u.kind.is_military();
                self.units.iter().filter(mine).count() >= n as usize
            }
            Trigger::Age(a) => civ.age >= a,
            Trigger::Knows(t) => civ.knows(t),
            Trigger::Season(s) => self.season() == s,
            Trigger::HappinessAtLeast(n) => civ.happiness >= n,
            Trigger::HappinessAtMost(n) => civ.happiness <= n,
            Trigger::AtWar(yes) => {
                let foe = |o: CivId| o != me && self.living(o).is_some() && self.relation(me, o) == Relation::War;
                (0..self.civs.len() as u16).map(CivId).any(foe) == yes
            }
            Trigger::HasMet(yes) => civ.met.iter().any(|o| *o != me.0) == yes,
            Trigger::CampsCleared(n) => civ.camps_cleared >= n,
            Trigger::SitesExplored(n) => civ.explored_sites >= n,
            Trigger::TallyAtLeast(n) => self.tally_reached(c, n),
        }
    }

    /// Finished buildings of one kind.
    pub(crate) fn owned(&self, civ: CivId, kind: BuildingKind) -> u32 {
        (self.buildings.iter())
            .filter(|b| b.owner == civ && b.done && b.kind == kind)
            .count() as u32
    }

    /// The outcome of an added story. Any price has been paid by now.
    pub(crate) fn tell_tale(&mut self, c: usize, d: Dilemma, option: u8) -> String {
        let answer = d.tale().and_then(|t| t.answers.get(usize::from(option)));
        let Some(a) = answer else {
            return say!("Nothing comes of it.");
        };
        self.outcomes(c, a.outcomes);
        known(a.result, &[])
    }

    /// Carries out what a story leads to.
    pub(crate) fn outcomes(&mut self, c: usize, all: &'static [Outcome]) {
        let now = self.tick;
        let id = CivId(c as u16);
        let home = self.capital(id);
        for o in all {
            let civ = &mut self.civs[c];
            match *o {
                Outcome::Goods(r, n) if n >= 0.0 => civ.gain(r, n),
                Outcome::Goods(r, n) => {
                    civ.take(r, -n);
                }
                Outcome::People(n) if n >= 0 => civ.pop = civ.pop.max(CROWD.min(civ.pop.saturating_add(n as u32))),
                Outcome::People(n) => civ.pop = civ.pop.min(STAYERS).max(civ.pop.saturating_sub(n.unsigned_abs())),
                Outcome::Mood(m, t) => {
                    civ.set_temp(TempKind::Told(m), now + ticks(t));
                    civ.mods_dirty = true;
                }
                Outcome::Knowledge(n) => self.add_knowledge(c, n),
                Outcome::Culture(n) => self.add_culture(c, n),
                Outcome::Learn(t) => {
                    if !civ.knows(t) {
                        self.learn(c, t, false);
                    }
                }
                Outcome::Reveal(r) => {
                    if let Some(at) = home {
                        self.reveal(c, at.center(), r);
                    }
                }
                Outcome::Raid(n) => {
                    let n = (n as usize).min(HORDE.saturating_sub(self.raiding(id)));
                    if n == 0 {
                        continue;
                    }
                    if let Some(side) = self.send_warbands(id, n, false, now + 5 * MINUTE) {
                        // They were sent for, truce or no truce.
                        self.civs[c].protected_until = self.civs[c].protected_until.min(now);
                        let text = say!(
                            "Raiders have been sighted, heading for your lands. {side}",
                            side = known(side, &[])
                        );
                        self.tell(id, NoticeKind::Danger, text, home);
                    }
                }
                Outcome::Danger(h) => self.danger(c, h),
                Outcome::Troops(k, n) => {
                    let Some(at) = home.map(TilePos::center) else { continue };
                    let room = self.room_for_squads(id);
                    for _ in 0..(n as usize).min(room) {
                        let door = Pos::new(at.x, at.y + 2.5);
                        let spot = self.open_spot(Some(id), door).unwrap_or(door);
                        self.add_unit(k, Some(id), spot);
                    }
                }
                Outcome::Opinion(by) => {
                    let met: Vec<CivId> = civ.met.iter().filter(|o| **o != id.0).map(|o| CivId(*o)).collect();
                    for o in met {
                        self.shift_opinion(o, id, by);
                    }
                }
                Outcome::Later(d, t) => {
                    let all = &mut civ.life.sequels;
                    all.retain(|s| s.0 != d);
                    all.push((d, now + ticks(t)));
                }
                Outcome::Chance(p, yes, no) => {
                    let lucky = self.rng.chance(f32::from(p) / 100.0);
                    self.outcomes(c, if lucky { yes } else { no });
                }
                Outcome::End(medal) => self.trial_ends(id, medal),
            }
        }
    }

    /// Whatever the scenario has in store for this realm now. Once a second.
    pub(crate) fn happenings_step(&mut self, c: usize, all: &'static [Happening]) {
        let mut left = AT_ONCE;
        for (i, h) in all.iter().enumerate() {
            if left == 0 {
                return;
            }
            if !self.is_due(c, i) || !self.ready_for(c, h.when) {
                continue;
            }
            left -= 1;
            self.has_happened(c, i, h.again_minutes);
            let kind = if h.bad { NoticeKind::Warning } else { NoticeKind::Good };
            let id = CivId(c as u16);
            if !h.text.is_empty() {
                self.tell(id, kind, known(h.text, &[]), self.capital(id));
                self.chronicle(Some(id), ChronicleKind::Deed, known(h.text, &[]));
            }
            self.outcomes(c, h.outcomes);
        }
    }

    /// The minute after `minutes`, for a happening that comes back.
    pub(crate) fn later(&self, minutes: f32) -> u64 {
        self.tick + ticks(minutes)
    }
}
