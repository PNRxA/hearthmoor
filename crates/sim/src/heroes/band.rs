//! Who becomes a hero, and what becomes of them.

use super::*;

/// Nobody asks before there are this many people.
const VILLAGE: u32 = 10;
/// How long somebody waits for an answer.
const PATIENCE: u64 = 5 * MINUTE;
/// How long the hurt rest.
pub(super) const REST: u64 = 4 * MINUTE;
/// Chance that whoever led a lost squad is lost with it.
const LOST_WITH_SQUAD: f32 = 0.35;
/// Bonus of any hero at the head of a squad, before what they have learnt.
const PRESENCE: f32 = 0.05;

impl Sim {
    pub(super) fn bands_step(&mut self) {
        for c in 0..self.civs.len() {
            if self.civs[c].fallen {
                continue;
            }
            self.asks(c);
            self.look_after(c);
        }
        self.refresh_leads();
    }

    pub(crate) fn hero_fee(&self, c: usize) -> f32 {
        HERO_FEE[0] + HERO_FEE[1] * self.civs[c].age.index() as f32
    }

    /// Somebody turns up at the door, now and then, as long as there is room for them.
    fn asks(&mut self, c: usize) {
        let now = self.tick;
        let civ = CivId(c as u16);
        let band = &self.heroes.bands[c];
        if let Some(a) = &band.asking {
            let gone = a.stranger.is_none() && self.folk.realm(c).is_none_or(|r| r.get(a.id).is_none());
            if gone || a.until <= now {
                self.heroes.bands[c].asking = None;
                self.next_asking(c);
            }
            return;
        }
        let full = band.heroes.len() >= heroes_most(self.civs[c].age);
        if full || now < band.next_asking || self.civs[c].pop < VILLAGE {
            return;
        }
        let have: Vec<Calling> = band.heroes.iter().map(|h| h.calling).collect();
        let mut dice = self.heroes.rng.clone();
        let own = if dice.chance(0.7) {
            self.folk_wanderer(c, &have, &mut dice)
        } else {
            None
        };
        let line = dice.below(12) as u8;
        let asking = match own {
            Some((id, calling)) => Some(Asking {
                id,
                stranger: None,
                calling,
                line,
                until: now + PATIENCE,
            }),
            None => {
                let new: Vec<Calling> = (Calling::ALL.iter().copied()).filter(|k| !have.contains(k)).collect();
                let calling = new[dice.below(new.len())];
                self.folk_stranger(c).map(|p| Asking {
                    id: p.id,
                    stranger: Some(p),
                    calling,
                    line,
                    until: now + PATIENCE,
                })
            }
        };
        self.heroes.rng = dice;
        let Some(a) = asking else { return };
        let name = self.asking_face(c, &a).map_or_else(String::new, |f| f.0);
        let text = fill(WANTS_IN, &[("name", &name), ("calling", &a.calling.word())]);
        self.heroes.bands[c].asking = Some(a);
        self.tell(civ, NoticeKind::Info, text, self.capital(civ));
    }

    pub(super) fn asking_face(&self, c: usize, a: &Asking) -> Option<(String, u8, u8)> {
        let p = match &a.stranger {
            Some(p) => p,
            None => self.folk.realm(c)?.get(a.id)?,
        };
        Some(self.folk_face(p))
    }

    fn next_asking(&mut self, c: usize) {
        let wait = self.heroes.rng.range(4.0, 7.0);
        self.heroes.bands[c].next_asking = self.tick + (wait * MINUTE as f32) as u64;
    }

    pub(super) fn hero_name(&self, c: usize, id: u32) -> String {
        self.person_name(c, id).unwrap_or_default()
    }

    /// Those who are gone, too old, or have led a squad through a fight.
    fn look_after(&mut self, c: usize) {
        let civ = CivId(c as u16);
        let now = self.tick;
        let mut healed = false;
        for k in 0..self.heroes.bands[c].heroes.len() {
            let h = &self.heroes.bands[c].heroes[k];
            let Post::Leading(u) = h.post else {
                healed |= h.hurt > 0 && h.hurt <= now;
                if h.hurt <= now {
                    self.heroes.bands[c].heroes[k].hurt = 0;
                }
                continue;
            };
            let xp = self.squad(u).filter(|u| u.owner == Some(civ)).map(|u| u.xp);
            let h = &mut self.heroes.bands[c].heroes[k];
            match xp {
                Some(xp) => {
                    let learnt = ((xp - h.seen_xp) / 12.0).floor().clamp(0.0, 20.0);
                    if learnt >= 1.0 {
                        h.seen_xp += learnt * 12.0;
                        let id = h.id;
                        self.teach(c, id, learnt as u32);
                    }
                }
                // Dismissed, settled or gone home.
                None => h.post = Post::Home,
            }
        }
        self.civs[c].mods_dirty |= healed;

        let folk = self.folk.realm(c);
        let missing: Vec<u32> = (self.heroes.bands[c].heroes.iter())
            .filter(|h| folk.is_none_or(|r| r.get(h.id).is_none()))
            .map(|h| h.id)
            .collect();
        for id in missing {
            self.strike_out(c, id, false);
        }
        let old: Vec<u32> = (self.heroes.bands[c].heroes.iter())
            .filter(|h| !matches!(h.post, Post::Away(_)))
            .filter(|h| self.hero_age(c, h.id) >= HERO_RETIRES)
            .map(|h| h.id)
            .collect();
        for id in old {
            self.hang_up_boots(c, id);
        }
    }

    pub(super) fn hero_age(&self, c: usize, id: u32) -> u32 {
        let p = self.folk.realm(c).and_then(|r| r.get(id));
        p.map_or(0, |p| u32::from(self.folk_face(p).2))
    }

    fn squad(&self, id: u32) -> Option<&Unit> {
        (self.units.get(id)).or_else(|| self.units.iter().flat_map(|u| &u.cargo).find(|u| u.id.0 == id))
    }

    /// Adds experience, and says so if there is something to choose.
    pub(super) fn teach(&mut self, c: usize, id: u32, xp: u32) {
        let name = self.hero_name(c, id);
        let Some(h) = self.heroes.hero(c, id) else { return };
        let keen: f32 = (self.heroes.gifts(h).iter())
            .map(|g| if let Gift::Keen(v) = g { *v } else { 0.0 })
            .sum();
        let Some(h) = self.heroes.hero_mut(c, id) else { return };
        let before = h.level();
        h.xp += (xp as f32 * (1.0 + keen)).round() as u32;
        // Nothing is learnt beyond the last lesson.
        h.xp = h.xp.min(HERO_LESSONS[HERO_LEVELS - 2]);
        if h.level() > before {
            let civ = CivId(c as u16);
            self.tell(
                civ,
                NoticeKind::Good,
                fill(NEW_LEVEL, &[("name", &name)]),
                self.capital(civ),
            );
        }
    }

    /// Takes a hero off the list. What they carried is put away, or lost with them.
    fn strike_out(&mut self, c: usize, id: u32, lost: bool) {
        let civ = CivId(c as u16);
        for k in 0..self.heroes.relics.len() {
            if self.heroes.relics[k] != Lies::Carried(civ, id) {
                continue;
            }
            self.heroes.relics[k] = if lost { Lies::Hidden } else { Lies::Stored(civ) };
            if lost {
                let text = fill(RELIC_LOST, &[("thing", &Relic::ALL[k].word())]);
                self.tell(civ, NoticeKind::Warning, text, None);
            }
        }
        for t in &mut self.heroes.trips {
            t.party.retain(|p| *p != (civ, id));
        }
        self.heroes.bands[c].heroes.retain(|h| h.id != id);
        self.next_asking(c);
        self.civs[c].mods_dirty = true;
    }

    fn hang_up_boots(&mut self, c: usize, id: u32) {
        let text = fill(HERO_RETIRED, &[("name", &self.hero_name(c, id))]);
        self.strike_out(c, id, false);
        self.folk_leaves_road(c, id, Ending::Retired);
        self.tell(CivId(c as u16), NoticeKind::Info, text.clone(), None);
        self.hero_entry(c, text);
        self.refresh_leads();
    }

    /// A hero is dead. `fell` is with a squad.
    pub(super) fn lose_hero(&mut self, c: usize, id: u32, fell: bool) {
        let line = if fell { HERO_FELL } else { HERO_DIED };
        let text = fill(line, &[("name", &self.hero_name(c, id))]);
        self.strike_out(c, id, true);
        self.folk_leaves_road(c, id, Ending::Lost);
        self.tell(CivId(c as u16), NoticeKind::Danger, text.clone(), None);
        self.hero_entry(c, text);
        self.refresh_leads();
    }

    /// Hurts a hero, or keeps them in bed for longer.
    pub(super) fn hurt_hero(&mut self, c: usize, id: u32) {
        let now = self.tick;
        let Some(h) = self.heroes.hero(c, id) else { return };
        let tough = self.heroes.gifts(h).contains(&Gift::Tough);
        if let Some(h) = self.heroes.hero_mut(c, id) {
            h.hurt = now + if tough { REST / 2 } else { REST };
        }
        self.civs[c].mods_dirty = true;
        self.folk_road_page(c, id, Chapter::HurtOnRoad, 0);
    }

    /// A squad has been beaten, with anybody aboard. Called as it happens.
    pub(crate) fn squad_fell(&mut self, u: &Unit) {
        let Some(owner) = u.owner else { return };
        let c = usize::from(owner.0);
        for s in std::iter::once(u).chain(&u.cargo) {
            let led = |b: &Band| b.heroes.iter().find(|h| h.post == Post::Leading(s.id.0)).map(|h| h.id);
            let Some(id) = self.heroes.band(c).and_then(led) else {
                continue;
            };
            if self.heroes.rng.chance(LOST_WITH_SQUAD) {
                self.lose_hero(c, id, true);
            } else {
                if let Some(h) = self.heroes.hero_mut(c, id) {
                    h.post = Post::Home;
                }
                self.hurt_hero(c, id);
                let text = fill(HERO_SURVIVED, &[("name", &self.hero_name(c, id))]);
                self.tell(owner, NoticeKind::Warning, text, Some(u.pos.tile()));
            }
        }
    }

    /// Works out what each leader does for their squad. A new leader does not make a wounded squad any less wounded.
    pub(super) fn refresh_leads(&mut self) {
        let mut all = Vec::new();
        for h in self.heroes.bands.iter().flat_map(|b| &b.heroes) {
            let Post::Leading(unit) = h.post else { continue };
            let mut lead = Lead {
                unit,
                attack: PRESENCE,
                hp: PRESENCE,
                speed: 0.0,
            };
            for g in self.heroes.gifts(h) {
                if let Gift::Squad { attack, hp, speed } = g {
                    lead.attack += attack;
                    lead.hp += hp;
                    lead.speed += speed;
                }
            }
            all.push(lead);
        }
        self.heroes.leads = all;
    }

    // --- orders -----------------------------------------------------------------------------------------------------

    fn band_of(&self, civ: CivId) -> Result<usize, Er> {
        let c = usize::from(civ.0);
        self.heroes.band(c).map(|_| c).ok_or(Er::NotNow)
    }
    /// One of our heroes who is at home.
    pub(super) fn at_home(&self, c: usize, id: PersonId) -> Result<&Hero, Er> {
        let h = self.heroes.hero(c, id.0).ok_or(Er::Gone)?;
        match h.post {
            Post::Home => Ok(h),
            _ => Err(Er::HeroBusy),
        }
    }

    pub(crate) fn hire_hero(&mut self, civ: CivId) -> Result<(), Er> {
        let c = self.band_of(civ)?;
        let a = self.heroes.bands[c].asking.clone().ok_or(Er::Gone)?;
        if self.heroes.bands[c].heroes.len() >= heroes_most(self.civs[c].age) {
            return Err(Er::HeroesFull);
        }
        let fee = self.hero_fee(c);
        self.civs[c]
            .lacks(&[(Resource::Gold, fee)])
            .map_or(Ok(()), |r| Err(Er::NotEnough(r)))?;
        let stranger = a.stranger.is_some();
        self.heroes.bands[c].asking = None;
        self.next_asking(c);
        if !self.folk_take_to_road(c, a.id, a.stranger, a.calling) {
            // They have found something else to do in the meantime.
            return Err(Er::Gone);
        }
        self.civs[c].pay(&[(Resource::Gold, fee)])?;
        let now = self.tick;
        self.heroes.bands[c].heroes.push(Hero {
            id: a.id,
            calling: a.calling,
            xp: 0,
            knacks: Vec::new(),
            post: Post::Home,
            hurt: 0,
            line: a.line,
            stranger,
            since: now,
            trips: 0,
            seen_xp: 0.0,
        });
        let name = self.hero_name(c, a.id);
        let text = fill(NEW_HERO, &[("name", &name), ("calling", &a.calling.word())]);
        self.tell(civ, NoticeKind::Good, text.clone(), self.capital(civ));
        self.hero_entry(c, text);
        Ok(())
    }

    pub(crate) fn turn_away_hero(&mut self, civ: CivId) -> Result<(), Er> {
        let c = self.band_of(civ)?;
        self.heroes.bands[c].asking.take().ok_or(Er::Gone)?;
        self.next_asking(c);
        Ok(())
    }

    pub(crate) fn retire_hero(&mut self, civ: CivId, id: PersonId) -> Result<(), Er> {
        let c = self.band_of(civ)?;
        self.at_home(c, id)?;
        self.hang_up_boots(c, id.0);
        Ok(())
    }

    pub(crate) fn learn_knack(&mut self, civ: CivId, id: PersonId, second: bool) -> Result<(), Er> {
        let c = self.band_of(civ)?;
        let h = self.heroes.hero_mut(c, id.0).ok_or(Er::Gone)?;
        let offer = h.offer().ok_or(Er::NotNow)?;
        h.knacks.push(offer[usize::from(second)]);
        self.civs[c].mods_dirty = true;
        self.refresh_leads();
        Ok(())
    }

    pub(crate) fn lead_squad(&mut self, civ: CivId, id: PersonId, unit: Option<UnitId>) -> Result<(), Er> {
        let c = self.band_of(civ)?;
        let h = self.heroes.hero(c, id.0).ok_or(Er::Gone)?;
        if matches!(h.post, Post::Away(_)) {
            return Err(Er::HeroBusy);
        }
        let hurt = h.hurt(self.tick);
        let (post, xp) = match unit {
            None => (Post::Home, 0.0),
            Some(u) => {
                if hurt {
                    return Err(Er::HeroHurt);
                }
                let s = self.units.get(u.0).ok_or(Er::Gone)?;
                if s.owner != Some(civ) || !s.kind.is_military() || s.kind.is_ship() {
                    return Err(Er::NotYours);
                }
                if self.tile(s.pos.tile()).owner != Some(civ) {
                    return Err(Er::LeadAtHome);
                }
                (Post::Leading(u.0), s.xp)
            }
        };
        for h in &mut self.heroes.bands[c].heroes {
            if h.id == id.0 {
                (h.post, h.seen_xp) = (post, xp);
            } else if h.post == post && post != Post::Home {
                // One squad, one voice.
                h.post = Post::Home;
            }
        }
        self.civs[c].mods_dirty = true;
        self.refresh_leads();
        Ok(())
    }
}
