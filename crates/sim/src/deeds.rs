//! The saga of each realm, and the race for the great deeds.

use crate::*;
use hm_words::{known, known_in, say};

/// How far inside the map the walk around its edge leads, and how far apart the places looked at are.
const RIM: u16 = 4;
const RIM_STEP: usize = 3;

impl Sim {
    pub(crate) fn legacy_step(&mut self, c: usize) {
        let beat = self.tick / ECON_TICKS + c as u64;
        if beat.is_multiple_of(2) {
            self.saga_step(c);
        }
        if beat.is_multiple_of(5) {
            self.deeds_step(c);
        }
    }

    pub(crate) fn saga_step(&mut self, c: usize) {
        let Some(step) = SAGA.get(usize::from(self.civs[c].life.saga)) else {
            return;
        };
        let progress = self.saga_progress(c, step.goal);
        let life = &mut self.civs[c].life;
        life.saga_progress = progress.min(step.amount);
        if progress >= step.amount {
            life.saga += 1;
            life.saga_progress = 0;
            life.prestige += step.prestige;
            let gold = step.prestige * 6;
            self.civs[c].gain(Resource::Gold, gold as f32);
            let text = say!(
                "A chapter for the book: {chapter}. +{prestige} prestige, +{gold} gold.",
                chapter = known_in(texts::CHAPTER, step.title, &[]),
                prestige = step.prestige,
                gold
            );
            self.tell(CivId(c as u16), NoticeKind::Good, text, None);
        } else if !self.saga_possible(c, step) {
            // Others got there first. The story goes on without that page.
            self.civs[c].life.saga += 1;
        }
    }

    fn saga_progress(&self, c: usize, goal: SagaGoal) -> u32 {
        let civ = &self.civs[c];
        let id = CivId(c as u16);
        let count = |f: &dyn Fn(&Building) -> bool| {
            (self.buildings.iter())
                .filter(|b| b.owner == id && b.done && f(b))
                .count() as u32
        };
        match goal {
            SagaGoal::People => civ.pop,
            SagaGoal::Culture => civ.culture as u32,
            SagaGoal::Sites => civ.explored_sites,
            SagaGoal::Reach(a) => u32::from(civ.age >= a),
            SagaGoal::Towns => count(&|b| b.is_town()),
            SagaGoal::Governors => civ.life.governors.len() as u32,
            SagaGoal::Hall(n) => count(&|b| b.is_town() && b.tier >= n),
            SagaGoal::Rank(n) => civ.life.towns.values().filter(|t| t.rank >= n).count() as u32,
            SagaGoal::Routes => self.routes.iter().filter(|r| r.civ == id).count() as u32,
            SagaGoal::Wonders => count(&|b| b.kind.is_wonder()),
            SagaGoal::Manors => count(&|b| b.kind == BuildingKind::House && b.tier >= 4),
            SagaGoal::Techs => civ.tech_count(),
            SagaGoal::Believers => (civ.life.towns.keys())
                .filter(|t| self.faiths.kept_in(BuildingId(**t)).is_some())
                .count() as u32,
            SagaGoal::Agents => civ.life.cloak.agents.len() as u32,
            SagaGoal::Weathered => self.weathered(c),
            SagaGoal::Sightings => self.sightings(c),
            SagaGoal::Heroes => self.heroes_count(c),
            SagaGoal::Expeditions => self.expeditions_done(c),
        }
    }

    fn saga_possible(&self, c: usize, step: &SagaStep) -> bool {
        match step.goal {
            SagaGoal::Sites => {
                let open = (self.pois.iter()).filter(|p| p.camp.is_none() && p.spent.is_none());
                self.civs[c].explored_sites + open.count() as u32 >= step.amount
            }
            SagaGoal::Wonders => (BuildingKind::ALL.iter().filter(|k| k.is_wonder()))
                .any(|k| !self.buildings.iter().any(|b| b.kind == *k && b.done)),
            SagaGoal::Weathered => self.wildness().is_some(),
            SagaGoal::Heroes | SagaGoal::Expeditions => self.heroes_on(),
            // Once every beast has been dealt with there is nothing left to see.
            SagaGoal::Sightings => self.sightings(c) >= step.amount || self.beasts_at_large(),
            _ => true,
        }
    }

    pub(crate) fn deeds_step(&mut self, c: usize) {
        self.walk_rim(c);
        for d in Deed::ALL {
            let progress = self.deed_progress(c, *d);
            self.civs[c].life.deeds[d.index()] = progress;
            if self.annals.deeds[d.index()].is_none() && progress >= self.annals.goals[d.index()] {
                self.claim_deed(CivId(c as u16), *d);
            }
        }
    }

    pub(crate) fn claim_deed(&mut self, civ: CivId, d: Deed) {
        self.annals.deeds[d.index()] = Some((civ, self.tick));
        let me = &mut self.civs[usize::from(civ.0)];
        me.life.prestige += DEED_PRESTIGE;
        let news = known(d.def().news, &[("realm", &me.name)]);
        let text = say!("Great deed: {deed}. {news}", deed = d.word(), news);
        let entry = say!("{deed}: {news}", deed = d.word(), news);
        // Not everyone has met them, and where they live is theirs to tell.
        self.notice(Audience::All, NoticeKind::Epic, text, None);
        self.chronicle(Some(civ), ChronicleKind::Deed, entry);
        for c in 0..self.civs.len() {
            if c != usize::from(civ.0) {
                self.shift_opinion(CivId(c as u16), civ, 2.0);
            }
        }
        self.close_later_era();
    }

    /// Only the first era ends with the Hearth Tree. Each later one ends once every deed in it is done, and is named
    /// after whoever did the most of them; if that is several, after the one of most prestige.
    fn close_later_era(&mut self) {
        let race = || (Deed::ALL.iter()).filter(|d| d.def().again > 0 && self.deed_open(**d));
        let holder = |d: &Deed| self.annals.deeds[d.index()].map(|h| h.0);
        if self.annals.era < 2 || race().any(|d| holder(d).is_none()) {
            return;
        }
        let best = (self.civs.iter().filter(|c| !c.fallen))
            .max_by_key(|c| {
                let done = race().filter(|d| holder(d) == Some(c.id)).count();
                (done, c.life.prestige, std::cmp::Reverse(c.id))
            })
            .map(|c| (c.id, c.name.clone()));
        if let Some((winner, name)) = best {
            let text = say!("Every great deed is done. {name} has won the age for its people!", name);
            self.notice(Audience::All, NoticeKind::Epic, text, None);
            self.end_era(winner);
        }
    }

    fn deed_progress(&self, c: usize, d: Deed) -> u32 {
        let civ = &self.civs[c];
        let id = CivId(c as u16);
        match d {
            Deed::RoundTheWorld => self.rim_walked(c),
            Deed::FiveHundredHearths => civ.pop,
            Deed::TenAlliesTrade => (civ.life.foreign_gold as u32).saturating_sub(civ.life.trade_before),
            Deed::TheLongTable => (self.civs.iter())
                .filter(|o| o.id != id && !o.fallen && self.relation(id, o.id) == Relation::Allied)
                .count() as u32,
            Deed::QuietRoads => civ.camps_cleared.saturating_sub(civ.life.camps_before),
            Deed::ThreeWonders => self.wonders_of(id).count() as u32,
            Deed::CrownOfTowns => civ.life.towns.values().filter(|t| t.rank >= CROWN_RANK).count() as u32,
            Deed::EveryPageTurned => civ.tech_count(),
            Deed::ASongEverywhere => self.faiths.letters(c).towns,
            Deed::NobodySawAThing => civ.life.cloak.done,
            Deed::ComeHighWater => self.times_helped(c),
            Deed::FriendsWithTeeth => self.legends_settled(c),
            Deed::TheFirstHearth => u32::from(self.first_at_fire() == Some(id)),
        }
    }

    /// Sets the great deeds of a new era beyond what anyone has reached. What adds up over time starts from nothing for
    /// everyone; how large a realm is counts as it stands.
    pub(crate) fn raise_goals(&mut self) {
        for civ in &mut self.civs {
            civ.life.trade_before = civ.life.foreign_gold as u32;
            civ.life.camps_before = civ.camps_cleared;
        }
        for d in Deed::ALL.iter().filter(|d| d.def().again > 0) {
            let best = (0..self.civs.len())
                .filter(|c| !self.civs[*c].fallen)
                .map(|c| self.deed_progress(c, *d))
                .max();
            let least = match d {
                Deed::FiveHundredHearths | Deed::CrownOfTowns => d.def().goal,
                _ => 0,
            };
            self.annals.goals[d.index()] = best.unwrap_or(0).max(least) + d.def().again;
        }
        for c in 0..self.civs.len() {
            for d in Deed::ALL {
                self.civs[c].life.deeds[d.index()] = self.deed_progress(c, *d);
            }
        }
    }

    /// Whether anyone can do this in this world. There are no camps to destroy where no raiders roam.
    fn deed_open(&self, d: Deed) -> bool {
        match d {
            Deed::QuietRoads => self.cfg.raiders,
            Deed::ComeHighWater | Deed::FriendsWithTeeth => self.wildness().is_some(),
            Deed::TheFirstHearth => self.heroes_on(),
            _ => true,
        }
    }

    /// Notes which places along the edge of the map a realm has been to. Looking through the great observatory is
    /// cheating, so whoever has ever owned it has to go there in person.
    fn walk_rim(&mut self, c: usize) {
        let (w, h) = (self.land.w, self.land.h);
        let (far_x, far_y) = (w.saturating_sub(1 + RIM), h.saturating_sub(1 + RIM));
        let across = (0..w).step_by(RIM_STEP).flat_map(|x| [(x, RIM), (x, far_y)]);
        let down = (0..h).step_by(RIM_STEP).flat_map(|y| [(RIM, y), (far_x, y)]);
        let civ = &self.civs[c];
        let looked = civ.life.saw_all;
        let me = Some(CivId(c as u16));
        let eyes: Vec<(Pos, f32)> = (self.units.iter())
            .filter(|u| looked && u.owner == me)
            .map(|u| (u.pos, u.def().vision + civ.mods.vision))
            .collect();
        let mut rim = std::mem::take(&mut self.civs[c].life.rim);
        for (i, (x, y)) in across.chain(down).enumerate() {
            let p = TilePos::new(x, y);
            if rim.len() <= i {
                rim.push(false);
            }
            rim[i] |= if looked {
                eyes.iter().any(|(at, r)| at.dist(p.center()) <= *r)
            } else {
                self.explored(c, p)
            };
        }
        self.civs[c].life.rim = rim;
    }

    /// In percent. Nobody has to look into the very last corner.
    fn rim_walked(&self, c: usize) -> u32 {
        let rim = &self.civs[c].life.rim;
        let seen = rim.iter().filter(|s| **s).count();
        (seen * 100 / (rim.len() * 95 / 100).max(1)).min(100) as u32
    }

    pub(crate) fn deed_views(&self, c: usize) -> Vec<DeedView> {
        (Deed::ALL.iter())
            .filter(|d| self.deed_open(**d) || self.annals.deeds[d.index()].is_some())
            .map(|d| {
                let goal = self.annals.goals[d.index()];
                DeedView {
                    deed: *d,
                    holder: self.annals.deeds[d.index()].map(|h| h.0),
                    progress: self.civs[c].life.deeds[d.index()].min(goal),
                    goal,
                }
            })
            .collect()
    }
}
