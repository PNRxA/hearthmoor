//! People who offer to run towns: how they arrive, grow, ask for things, and go.

use crate::folk::{Office, Volunteer};
use crate::*;
use CommandError as Er;
use hm_words::{known, say};

const SECOND: u64 = TICKS_PER_SECOND as u64;
const MINUTE: u64 = 60 * SECOND;
/// Nobody offers their service to a hamlet.
const WORTH_RULING: u32 = 18;
pub(crate) const FIRST_CANDIDATES: u64 = 7 * MINUTE;
/// How long candidates wait for an answer.
const PATIENCE: u64 = 5 * MINUTE;
const CANDIDATES: usize = 3;
/// Minutes in office for each level after the first. Those in waiting learn at half the pace.
const SERVICE: [f32; GOVERNOR_LEVELS as usize - 1] = [5.0, 14.0, 28.0, 48.0];
const PLEA_PATIENCE: u64 = 3 * MINUTE;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Governor {
    pub id: u32,
    /// Places in [`GOVERNOR_NAMES`] and [`GOVERNOR_QUIRKS`].
    pub name: u8,
    pub quirk: u8,
    pub face: u8,
    pub character: GovernorTrait,
    pub level: u8,
    /// Minutes in office.
    pub service: f32,
    pub town: Option<BuildingId>,
    /// 0..100
    pub loyalty: f32,
    pub plea: Option<(Plea, u64)>,
    pub next_plea: u64,
    pub since: u64,
    pub retires: u64,
    /// One of our own people, rather than somebody from far away.
    pub own: Option<Volunteer>,
}

impl Governor {
    pub fn name(&self) -> &str {
        match &self.own {
            Some(o) => &o.name,
            None => GOVERNOR_NAMES[usize::from(self.name) % GOVERNOR_NAMES.len()],
        }
    }
    pub fn view(&self, now: u64) -> GovernorView {
        let from = match self.level {
            0 | 1 => 0.0,
            n => SERVICE[usize::from(n) - 2],
        };
        let progress = (SERVICE.get(usize::from(self.level.max(1)) - 1))
            .map_or(1.0, |to| ((self.service - from) / (to - from)).clamp(0.0, 1.0));
        GovernorView {
            id: self.id,
            name: self.name().into(),
            face: self.own.as_ref().map_or(self.face, |o| o.face),
            character: self.character,
            quirk: known(GOVERNOR_QUIRKS[usize::from(self.quirk) % GOVERNOR_QUIRKS.len()], &[]),
            level: self.level,
            progress,
            town: self.town,
            loyalty: self.loyalty.clamp(0.0, 100.0) as u8,
            plea: self.plea.map(|(p, until)| (p, until.saturating_sub(now) as u32)),
            days_served: (now.saturating_sub(self.since) / TICKS_PER_DAY) as u32,
        }
    }
}

impl Sim {
    /// One for every town, and one in waiting.
    pub(crate) fn chairs(&self, c: usize) -> usize {
        let civ = CivId(c as u16);
        let towns = (self.buildings.iter()).filter(|b| b.owner == civ && b.is_town() && b.done);
        towns.count() + 1
    }
    pub(crate) fn governor_fee(&self, c: usize) -> f32 {
        GOVERNOR_FEE * (self.civs[c].age.index() + 1) as f32
    }
    /// Gold per minute.
    pub(crate) fn wages(&self, c: usize) -> f32 {
        let levels = self.civs[c].life.governors.iter().map(|g| f32::from(g.level));
        levels.sum::<f32>() * GOVERNOR_WAGE
    }

    pub(crate) fn governors_step(&mut self, c: usize) {
        self.offer_service(c);
        let now = self.tick;
        let civ = CivId(c as u16);
        let gloomy = self.civs[c].happiness < 30.0;
        let mut gone: Vec<(u32, bool)> = Vec::new();
        let mut news: Vec<(NoticeKind, String, Option<BuildingId>)> = Vec::new();
        let mut changed = false;
        for i in 0..self.civs[c].life.governors.len() {
            let town = self.civs[c].life.governors[i].town;
            let there = town.and_then(|t| self.buildings.get(t.0));
            let lost = town.is_some() && there.is_none_or(|b| b.owner != civ);
            let g = &mut self.civs[c].life.governors[i];
            if lost {
                g.town = None;
                changed = true;
            }
            g.service += if g.town.is_some() { 1.0 } else { 0.5 } / 60.0;
            // Good company heals small wounds; misery opens them again.
            let goal = if gloomy { 0.0 } else { 70.0 };
            g.loyalty += (goal - g.loyalty).clamp(-2.0, 1.0) / 60.0;
            let grown = SERVICE.iter().filter(|m| g.service >= **m).count() as u8 + 1;
            if grown > g.level {
                g.level = grown;
                changed = true;
                let text = say!(
                    "{name} has grown into the job, and is now of level {level}.",
                    name = g.name(),
                    level = grown
                );
                news.push((NoticeKind::Good, text, g.town));
            }
            if g.plea.is_some_and(|p| p.1 <= now) {
                g.plea = None;
                g.loyalty -= 12.0;
                let text = say!(
                    "{name} waited for an answer, and has drawn conclusions.",
                    name = g.name()
                );
                news.push((NoticeKind::Info, text, g.town));
            }
            if g.loyalty <= 0.5 {
                gone.push((g.id, true));
            } else if g.retires <= now {
                gone.push((g.id, false));
            } else if g.plea.is_none() && g.next_plea <= now && g.town.is_some() {
                g.next_plea = now + (self.rng.range(9.0, 16.0) * MINUTE as f32) as u64;
                let plea = Plea::ALL[self.rng.below(Plea::COUNT)];
                g.plea = Some((plea, now + PLEA_PATIENCE));
                let text = say!("{name} has a request: {plea}.", name = g.name(), plea = plea.word());
                news.push((NoticeKind::Info, text, g.town));
            }
        }
        self.civs[c].mods_dirty |= changed;
        for (kind, text, at) in news {
            let at = at.and_then(|t| self.buildings.get(t.0)).map(|b| b.at);
            self.tell(civ, kind, text, at);
        }
        for (id, angry) in gone {
            self.farewell(c, id, angry);
        }
        self.gossip(c);
    }

    /// Three strangers at the gate, now and then.
    fn offer_service(&mut self, c: usize) {
        let now = self.tick;
        let life = &self.civs[c].life;
        if !life.candidates.is_empty() {
            if life.candidates_until <= now {
                self.civs[c].life.candidates.clear();
                self.next_offer(c, 5.0, 8.0);
            }
            return;
        }
        if now < life.next_candidates || self.civs[c].pop < WORTH_RULING {
            return;
        }
        let mut characters: Vec<GovernorTrait> = GovernorTrait::ALL.to_vec();
        characters.retain(|t| !life.governors.iter().any(|g| g.character == *t));
        if characters.len() < CANDIDATES {
            characters = GovernorTrait::ALL.to_vec();
        }
        let mut candidates: Vec<Governor> = Vec::new();
        for _ in 0..CANDIDATES {
            let character = characters.swap_remove(self.rng.below(characters.len()));
            let g = self.stranger(c, character, &candidates);
            candidates.push(g);
        }
        // Sometimes one of the three is somebody everybody knows.
        if let Some(own) = self.folk_volunteer(c, 0.4) {
            candidates[CANDIDATES - 1].own = Some(own);
        }
        let life = &mut self.civs[c].life;
        life.candidates = candidates;
        life.candidates_until = now + PATIENCE;
        let civ = CivId(c as u16);
        let text = say!("Three people are waiting at the hall. Each would like to govern a town for you.");
        self.tell(civ, NoticeKind::Info, text, self.capital(civ));
    }

    /// Someone new, unlike any of `others` and anyone in office.
    fn stranger(&mut self, c: usize, character: GovernorTrait, others: &[Governor]) -> Governor {
        let taken = |n: u8| {
            (self.civs.iter().flat_map(|v| &v.life.governors))
                .chain(others)
                .any(|g| g.name == n)
        };
        let names = GOVERNOR_NAMES.len();
        let first = self.rng.below(names);
        let name = (0..names).map(|k| ((first + k) % names) as u8).find(|n| !taken(*n));
        // In a world full of governors two may share a name, but never at the same court.
        let ours = |n: u8| (self.civs[c].life.governors.iter().chain(others)).any(|g| g.name == n);
        let spare = (0..names)
            .map(|k| ((first + k) % names) as u8)
            .find(|n| !ours(*n))
            .unwrap_or(first as u8);
        let mut faces: Vec<u8> = (0..GOVERNOR_FACES).collect();
        faces.retain(|f| !(self.civs[c].life.governors.iter().chain(others)).any(|g| g.face == *f));
        let face = match faces.len() {
            0 => 0,
            n => faces[self.rng.below(n)],
        };
        // Word of an old realm draws people who have done this before.
        let seasoned = self.rng.chance(self.civs[c].age.index() as f32 * 0.2);
        Governor {
            id: self.new_id(),
            name: name.unwrap_or(spare),
            quirk: self.rng.below(GOVERNOR_QUIRKS.len()) as u8,
            face,
            character,
            level: if seasoned { 2 } else { 1 },
            service: if seasoned { SERVICE[0] } else { 0.0 },
            town: None,
            loyalty: 65.0,
            plea: None,
            next_plea: 0,
            since: self.tick,
            retires: 0,
            own: None,
        }
    }

    fn next_offer(&mut self, c: usize, from: f32, to: f32) {
        // While every chair is taken, people ask less often.
        let full = self.civs[c].life.governors.len() + 1 >= self.chairs(c);
        let wait = self.rng.range(from, to) * if full { 2.0 } else { 1.0 };
        self.civs[c].life.next_candidates = self.tick + (wait * MINUTE as f32) as u64;
    }

    pub(crate) fn hire_governor(&mut self, c: usize, choice: u8) -> Result<(), CommandError> {
        let choice = usize::from(choice);
        if self.civs[c].life.candidates.is_empty() {
            return Err(Er::Gone);
        }
        if choice >= self.civs[c].life.candidates.len() {
            return Err(Er::Invalid);
        }
        if self.civs[c].life.governors.len() >= self.chairs(c) {
            return Err(Er::NoChair);
        }
        let wanted = self.civs[c].life.candidates[choice].name().to_string();
        self.vacate(c);
        if self.civs[c].life.candidates[choice].name() != wanted {
            // They have died in the meantime, or taken to the road. Somebody else is sitting there.
            return Err(Er::Gone);
        }
        let fee = self.governor_fee(c);
        self.civs[c].pay(&[(Resource::Gold, fee)])?;
        let now = self.tick;
        let mut g = self.civs[c].life.candidates.swap_remove(choice);
        self.civs[c].life.candidates.clear();
        self.next_offer(c, 7.0, 11.0);
        g.since = now;
        g.next_plea = now + (self.rng.range(6.0, 11.0) * MINUTE as f32) as u64;
        g.retires = now + (self.rng.range(75.0, 140.0) * MINUTE as f32) as u64;
        let civ = CivId(c as u16);
        // A town without a governor takes the new one at once, the oldest town first.
        g.town = (self.buildings.iter())
            .filter(|b| b.owner == civ && b.is_town() && b.done)
            .map(|b| b.id)
            .find(|id| !(self.civs[c].life.governors.iter()).any(|o| o.town == Some(*id)));
        let text = match g.town {
            Some(t) => say!(
                "{name} takes office in {town}.",
                name = g.name(),
                town = self.hall_name(t)
            ),
            None => say!("{name} joins your court, and waits for a town.", name = g.name()),
        };
        let at = g.town.and_then(|t| self.buildings.get(t.0)).map(|b| b.at);
        let entry = say!(
            "{name} entered the service of {realm}.",
            name = g.name(),
            realm = self.civs[c].name
        );
        if let Some(own) = &g.own {
            self.folk_office(c, own.id, Office::Governor);
        }
        self.civs[c].life.governors.push(g);
        self.civs[c].mods_dirty = true;
        self.tell(civ, NoticeKind::Good, text, at);
        self.chronicle(Some(civ), ChronicleKind::Governor, entry);
        Ok(())
    }

    pub(crate) fn assign_governor(&mut self, c: usize, id: u32, town: Option<BuildingId>) -> Result<(), CommandError> {
        if let Some(t) = town {
            let b = self.own_building(CivId(c as u16), t)?;
            if !b.is_town() || !b.done {
                return Err(Er::Invalid);
            }
        }
        let all = &mut self.civs[c].life.governors;
        let i = all.iter().position(|g| g.id == id).ok_or(Er::Gone)?;
        let from = all[i].town;
        // Two governors who want the same chair swap.
        for g in all.iter_mut().filter(|g| town.is_some() && g.town == town) {
            g.town = from;
        }
        all[i].town = town;
        self.civs[c].mods_dirty = true;
        Ok(())
    }

    pub(crate) fn dismiss_governor(&mut self, c: usize, id: u32) -> Result<(), CommandError> {
        let all = &mut self.civs[c].life.governors;
        let i = all.iter().position(|g| g.id == id).ok_or(Er::Gone)?;
        let g = all.remove(i);
        let now = self.tick;
        self.civs[c].mods_dirty = true;
        if let Some(own) = &g.own {
            self.folk_office(c, own.id, Office::None);
        }
        let next = &mut self.civs[c].life.next_candidates;
        *next = (*next).min(now + 2 * MINUTE);
        let text = say!("{name} packs a small bag and a large silence.", name = g.name());
        self.tell(CivId(c as u16), NoticeKind::Info, text, None);
        Ok(())
    }

    pub(crate) fn answer_plea(&mut self, c: usize, id: u32, grant: bool) -> Result<(), CommandError> {
        let civ = &mut self.civs[c];
        let i = (civ.life.governors.iter()).position(|g| g.id == id).ok_or(Er::Gone)?;
        let (plea, _) = civ.life.governors[i].plea.ok_or(Er::Gone)?;
        if grant {
            civ.pay(plea.def().cost)?;
        }
        let g = &mut civ.life.governors[i];
        g.plea = None;
        let text = if grant {
            g.loyalty = (g.loyalty + 18.0).min(100.0);
            // Whoever feels heard works a little harder.
            g.service += 1.5;
            say!("{name} is touched, and says so at length.", name = g.name())
        } else {
            g.loyalty -= 22.0;
            say!(
                "{name} understands completely, and repeats it several times.",
                name = g.name()
            )
        };
        self.tell(CivId(c as u16), NoticeKind::Info, text, None);
        Ok(())
    }

    /// Someone leaves for good: in anger, into retirement, or for the last time.
    pub(crate) fn farewell(&mut self, c: usize, id: u32, angry: bool) {
        let all = &mut self.civs[c].life.governors;
        let Some(i) = all.iter().position(|g| g.id == id) else {
            return;
        };
        let g = all.remove(i);
        self.civs[c].mods_dirty = true;
        let civ = CivId(c as u16);
        let place = g.town.map(|t| self.hall_name(t));
        let at = g.town.and_then(|t| self.buildings.get(t.0)).map(|b| b.at);
        let next = self.tick + MINUTE;
        let wait = &mut self.civs[c].life.next_candidates;
        *wait = (*wait).min(next);
        // Drawn here for everyone, so that it does not matter who it is.
        let dies = !angry && self.rng.chance(0.3);
        if let Some(own) = &g.own {
            self.folk_office(c, own.id, if dies { Office::Dead } else { Office::None });
        }
        if angry {
            let text = match &place {
                Some(town) => say!(
                    "{name} has resigned from {town}, loudly, from the balcony.",
                    name = g.name(),
                    town
                ),
                None => say!(
                    "{name} has resigned from your court, loudly, from the balcony.",
                    name = g.name()
                ),
            };
            self.tell(civ, NoticeKind::Warning, text, at);
            return;
        }
        self.civs[c].life.prestige += u32::from(g.level) * 2;
        self.add_culture(c, 15.0 * f32::from(g.level));
        let (text, entry) = if dies {
            (
                match &place {
                    Some(town) => say!(
                        "{name} has died in office, in a favourite chair. All of {town} walked behind the cart.",
                        name = g.name(),
                        town
                    ),
                    None => say!(
                        "{name} has died in office, in a favourite chair. All of your court walked behind the cart.",
                        name = g.name()
                    ),
                },
                say!("{name} died in office, much missed.", name = g.name()),
            )
        } else {
            (
                match &place {
                    Some(town) => say!(
                        "{name} retires from {town} with a clock, a pension and the good spoons.",
                        name = g.name(),
                        town
                    ),
                    None => say!(
                        "{name} retires from your court with a clock, a pension and the good spoons.",
                        name = g.name()
                    ),
                },
                say!("{name} retired with honours.", name = g.name()),
            )
        };
        self.tell(civ, NoticeKind::Info, text, at);
        self.chronicle(Some(civ), ChronicleKind::Governor, entry);
    }

    /// A line of small news from one of the towns.
    fn gossip(&mut self, c: usize) {
        let now = self.tick;
        if now < self.civs[c].life.next_gossip {
            return;
        }
        let first = self.civs[c].life.next_gossip == 0;
        self.civs[c].life.next_gossip = now + (self.rng.range(8.0, 14.0) * MINUTE as f32) as u64;
        let posted: Vec<(String, BuildingId)> = (self.civs[c].life.governors.iter())
            .filter_map(|g| Some((g.name().to_string(), g.town?)))
            .collect();
        if first || posted.is_empty() {
            return;
        }
        let (name, town) = &posted[self.rng.below(posted.len())];
        let line = GOSSIP[self.rng.below(GOSSIP.len())];
        let text = known(line, &[("g", name), ("t", &self.hall_name(*town))]);
        let at = self.buildings.get(town.0).map(|b| b.at);
        self.tell(CivId(c as u16), NoticeKind::Info, text, at);
    }
}
