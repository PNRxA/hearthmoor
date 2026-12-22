//! What rulers believe, and what they would rather not discuss.

use super::*;
use Resource as R;
use hm_content::Mission;

impl Mind<'_> {
    /// Founds a faith when that is possible, settles how to treat the others, and sends pilgrims out.
    pub(super) fn beliefs(&mut self) {
        if self.steward || !self.mem.take(Chore::Faith, self.now, 10 * SECOND) {
            return;
        }
        let gold = self.stock(R::Gold);
        let mood = self.own.happiness;
        let view = &self.own.faith;
        // Not everybody has to have their own; a few are left for those who come later.
        let room = view.creeds.len() + 2 < Faith::COUNT;
        if room && view.refusal.is_none() && gold > view.fee as f32 * 1.8 {
            let taken = |f: &Faith| view.creeds.iter().any(|c| c.faith == *f);
            let taste = |f: &Faith| chance(self.me, 500 + f.index() as u64);
            let faith = (Faith::ALL.iter().copied())
                .filter(|f| !taken(f))
                .max_by(|a, b| taste(a).total_cmp(&taste(b)));
            if let Some(faith) = faith {
                let tenets = self.tenets();
                self.out.push(Command::FoundFaith { faith, tenets });
                self.set_aside(&[(R::Gold, FAITH_FEE)]);
                return;
            }
        }
        if view.stance_wait == 0 && view.ours.is_some() {
            let stance = match view.stance {
                Some(FaithStance::Fervour) if mood < 42.0 => Some(FaithStance::Tolerance),
                Some(FaithStance::Tolerance) if self.persona.war > 1.3 && view.founded == view.ours && mood > 58.0 => {
                    Some(FaithStance::Fervour)
                }
                _ => None,
            };
            if let Some(stance) = stance {
                self.out.push(Command::SetFaithStance { stance });
            }
        }
        self.pilgrims();
    }

    fn tenets(&self) -> [Tenet; TENETS] {
        let p = self.persona;
        let (sad, sick) = (self.own.happiness < 50.0, self.own.health < 48.0);
        let worth = |t: Tenet| {
            chance(self.me, 520 + t.index() as u64) * 0.5
                + match t {
                    Tenet::OpenTable => 1.1 * p.spread,
                    Tenet::HonestMeasure => p.trade,
                    Tenet::MorningBells => p.build - if sad { 0.5 } else { 0.0 },
                    Tenet::LateMornings => 0.9 + if sad { 0.6 } else { 0.0 },
                    Tenet::LongMemory => 0.9 * p.build,
                    Tenet::AskedQuestions => p.science,
                    Tenet::CleanHands => 0.8 + if sick { 0.6 } else { 0.0 },
                    Tenet::SwordsAtTheDoor => 1.6 - 0.8 * p.war,
                    Tenet::WanderingFeet => 0.8 * p.trade,
                    Tenet::DeepRoots => 0.6 * p.war,
                }
        };
        let mut all = Tenet::ALL.to_vec();
        all.sort_by(|a, b| worth(*b).total_cmp(&worth(*a)));
        [all[0], all[1]]
    }

    fn pilgrims(&mut self) {
        let abroad = (self.mem.places.values()).any(|p| {
            p.kind == BuildingKind::TownCenter
                && self.home_dist(p.at.center()) < 90.0
                && self.civ(p.owner).is_some_and(|c| c.relation != Relation::War)
        });
        if !abroad || self.alarmed() || !self.plenty(UnitKind::Pilgrim.def().cost, 3.0) {
            return;
        }
        let going = self.units.iter().filter(|u| u.kind == UnitKind::Pilgrim).count()
            + self.queued().filter(|k| *k == UnitKind::Pilgrim).count();
        let temple = (self.mine.iter())
            .find(|b| {
                b.kind == BuildingKind::Temple && done(b) && b.detail.as_ref().is_some_and(|d| d.queue.is_empty())
            })
            .map(|b| b.id);
        if let Some(building) = temple.filter(|_| going == 0)
            && self.knows(Tech::Theology)
            && self.own.population > 40
            && self.mem.take(Chore::Pilgrims, self.now, 5 * MINUTE)
        {
            let unit = UnitKind::Pilgrim;
            self.set_aside(unit.def().cost);
            self.out.push(Command::Train { building, unit });
        }
    }

    /// Looks after our agents, finds them something to do, and settles what becomes of those in our cells.
    pub(super) fn shadows(&mut self) {
        if self.steward || !self.mem.take(Chore::Agents, self.now, 8 * SECOND) {
            return;
        }
        let gold = self.stock(R::Gold);
        let view = self.own.agents.clone();
        for c in &view.captives {
            // Friends get their people back for nothing.
            if self.feeling(c.from) > 18.0 {
                self.out.push(Command::FreeCaptive { agent: c.agent });
            }
        }
        for a in &view.agents {
            if let AgentState::Captive { ransom, .. } = a.state
                && gold > ransom as f32 * 3.0
            {
                self.set_aside(&[(R::Gold, ransom as f32)]);
                self.out.push(Command::RansomAgent { agent: a.id });
                return;
            }
        }
        let p = self.persona;
        let keen = (p.war + p.science + p.trade) / 3.0;
        let want = 1 + usize::from(self.age >= Age::Iron && keen > 1.0) + usize::from(self.age >= Age::Reason);
        if view.refusal.is_none()
            && view.agents.len() < want.min(usize::from(view.most))
            && gold > view.fee as f32 * 2.2
            && !self.alarmed()
        {
            self.set_aside(&[(R::Gold, view.fee as f32)]);
            self.out.push(Command::HireAgent);
            return;
        }
        let guarding = |a: &AgentView| a.mission == Some(Mission::Guard);
        let Some(idle) = view.agents.iter().find(|a| a.state == AgentState::Home) else {
            // Nobody stands at the gate for ever.
            if let Some(a) = view.agents.iter().find(|a| guarding(a) && view.peace == 0)
                && self.mem.due(Chore::Errand, self.now)
            {
                self.out.push(Command::RecallAgent { agent: a.id });
            }
            return;
        };
        if view.peace > 0 && !view.agents.iter().any(guarding) {
            // Somebody has been here. It will not happen twice.
            let hall = (self.own.life.towns.iter()).max_by(|a, b| a.share.total_cmp(&b.share));
            if let Some(town) = hall.map(|t| t.town) {
                self.mem.pause(Chore::Errand, self.now + 10 * MINUTE);
                self.out.push(Command::SendAgent {
                    agent: idle.id,
                    town,
                    mission: Mission::Guard,
                });
            }
            return;
        }
        if gold < 160.0 || self.alarmed() || !self.mem.due(Chore::Errand, self.now) {
            return;
        }
        let level = usize::from(idle.level).clamp(1, AGENT_LEVELS) - 1;
        let choice = self.errand(&view.targets, level);
        let Some((town, owner, mission)) = choice else {
            self.mem.pause(Chore::Errand, self.now + MINUTE);
            return;
        };
        let pause = (5.0 + 5.0 * self.roll(9)) * MINUTE as f32;
        self.mem.pause(Chore::Errand, self.now + pause as u64);
        // People remember. Each realm is bothered now and then, and human rulers hardly ever.
        let human = self.civ(owner).is_some_and(|c| c.ruler == Ruler::Human);
        let rest = if human { 25 } else { 12 };
        self.mem.pause(Chore::Bother(owner), self.now + rest * MINUTE);
        self.set_aside(&[(R::Gold, mission.def().cost)]);
        self.out.push(Command::SendAgent {
            agent: idle.id,
            town,
            mission,
        });
    }

    /// The most tempting errand, if any is worth the risk.
    fn errand(&self, targets: &[TargetView], level: usize) -> Option<(BuildingId, CivId, Mission)> {
        let p = self.persona;
        let mut best: Option<(f32, BuildingId, CivId, Mission)> = None;
        let mut feelings: BTreeMap<CivId, f32> = BTreeMap::new();
        for t in targets.iter().filter(|t| t.refusal.is_none()) {
            let Some(them) = self.civ(t.owner) else { continue };
            if !self.mem.due(Chore::Bother(t.owner), self.now) {
                continue;
            }
            let feeling = *feelings.entry(t.owner).or_insert_with(|| self.feeling(t.owner));
            // Friends are not robbed, and people who never did anything to us are left alone.
            if feeling > 24.0 {
                continue;
            }
            let foe = them.relation == Relation::War;
            let sour = foe || feeling < -14.0;
            let human = them.ruler == Ruler::Human;
            for (m, odds) in Mission::ALL.iter().zip(&t.odds) {
                let worth = match m {
                    Mission::Borrow if them.age >= self.age => 1.1 * p.science,
                    Mission::Purse if sour || !human && feeling < 6.0 && p.trade > 1.1 => p.trade,
                    Mission::Unrest if sour => 0.9 * p.war,
                    Mission::Sabotage if sour => 1.05 * p.war,
                    Mission::Watch if foe => 0.6,
                    _ => continue,
                };
                // Only a real quarrel is worth queueing for.
                if m.def().harmful && (t.harm_refusal.is_some() || t.wait > 0 && !sour) {
                    continue;
                }
                let luck = 0.85 + 0.3 * self.roll(u64::from(t.town.0) * 8 + m.index() as u64);
                let v = worth * f32::from(odds[level]) / 100.0 * luck;
                if v > 0.48 && best.is_none_or(|b| v > b.0) {
                    best = Some((v, t.town, t.owner, *m));
                }
            }
        }
        best.map(|b| (b.1, b.2, b.3))
    }
}
