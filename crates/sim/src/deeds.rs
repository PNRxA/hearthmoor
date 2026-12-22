//! The saga of each realm, and the race for the great deeds.

use crate::*;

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
            let text = format!(
                "A chapter for the book: {}. +{} prestige, +{gold} gold.",
                step.title, step.prestige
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
            _ => true,
        }
    }

    pub(crate) fn deeds_step(&mut self, c: usize) {
        for d in Deed::ALL {
            let progress = self.deed_progress(c, *d);
            self.civs[c].life.deeds[d.index()] = progress;
            if self.annals.deeds[d.index()].is_none() && progress >= d.goal(self.annals.era) {
                self.claim_deed(CivId(c as u16), *d);
            }
        }
    }

    pub(crate) fn claim_deed(&mut self, civ: CivId, d: Deed) {
        self.annals.deeds[d.index()] = Some((civ, self.tick));
        let me = &mut self.civs[usize::from(civ.0)];
        me.life.prestige += DEED_PRESTIGE;
        let text = format!("Great deed: {}. {} {}", d.name(), me.name, d.def().news);
        let entry = format!("{}: {} {}", d.name(), me.name, d.def().news);
        let at = self.capital(civ);
        self.notice(Audience::All, NoticeKind::Epic, text, at);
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
        let race = || Deed::ALL.iter().filter(|d| d.def().again > 0);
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
            let text = format!("Every great deed is done. {name} has won the age for its people!");
            self.notice(Audience::All, NoticeKind::Epic, text, self.capital(winner));
            self.end_era(winner);
        }
    }

    fn deed_progress(&self, c: usize, d: Deed) -> u32 {
        let civ = &self.civs[c];
        let id = CivId(c as u16);
        match d {
            Deed::RoundTheWorld => self.rim_walked(c),
            Deed::FiveHundredHearths => civ.pop,
            Deed::TenAlliesTrade => civ.life.foreign_gold as u32,
            Deed::TheLongTable => (self.civs.iter())
                .filter(|o| o.id != id && !o.fallen && self.relation(id, o.id) == Relation::Allied)
                .count() as u32,
            Deed::QuietRoads => civ.camps_cleared,
            Deed::ThreeWonders => self.wonders_of(id).count() as u32,
            Deed::CrownOfTowns => civ.life.towns.values().filter(|t| t.rank >= CROWN_RANK).count() as u32,
            Deed::EveryPageTurned => civ.tech_count(),
        }
    }

    /// How much of the edge of the map a realm has seen, in percent. Looking through the great observatory is
    /// cheating, and leaves the count as it was.
    fn rim_walked(&self, c: usize) -> u32 {
        let civ = &self.civs[c];
        if civ.all_seeing {
            return civ.life.deeds[Deed::RoundTheWorld.index()];
        }
        let (w, h) = (self.land.w, self.land.h);
        let (far_x, far_y) = (w.saturating_sub(1 + RIM), h.saturating_sub(1 + RIM));
        let across = (0..w).step_by(RIM_STEP).flat_map(|x| [(x, RIM), (x, far_y)]);
        let down = (0..h).step_by(RIM_STEP).flat_map(|y| [(RIM, y), (far_x, y)]);
        let (mut seen, mut all) = (0, 0);
        for (x, y) in across.chain(down) {
            all += 1;
            seen += u32::from(self.explored(c, TilePos::new(x, y)));
        }
        // Nobody has to look into the very last corner.
        (seen * 100 / (all * 95 / 100).max(1)).min(100)
    }

    pub(crate) fn deed_views(&self, c: usize) -> Vec<DeedView> {
        (Deed::ALL.iter())
            .map(|d| {
                let goal = d.goal(self.annals.era);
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
