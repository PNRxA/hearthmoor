use crate::*;
use CommandError as Er;
use hm_words::{known, say};

/// How much knowledge idle scholars bank by themselves while nothing is being researched.
const SPARE_CAP: f32 = 40.0;

impl Sim {
    /// Whether this tech can be worked on right now.
    pub(crate) fn check_tech(&self, c: usize, t: Tech) -> Result<(), CommandError> {
        let civ = &self.civs[c];
        if civ.knows(t) {
            return Err(Er::Invalid);
        }
        if let Some(r) = t.def().requires.iter().find(|r| !civ.knows(**r)) {
            return Err(Er::NeedsTech(*r));
        }
        if t.def().age > civ.age { Err(Er::NotNow) } else { Ok(()) }
    }

    pub(crate) fn research(&mut self, c: usize, t: Tech) -> Result<(), CommandError> {
        self.check_tech(c, t)?;
        let civ = &mut self.civs[c];
        civ.researching = Some(t);
        civ.research_queue.retain(|q| *q != t);
        Ok(())
    }

    /// Accepts any order in which every tech follows its prerequisites; techs of later ages wait their turn.
    pub(crate) fn queue_research(&mut self, c: usize, techs: &[Tech]) -> Result<(), CommandError> {
        let civ = &mut self.civs[c];
        let mut have = civ.tech_mask | civ.researching.map_or(0, |t| 1 << t.index());
        let mut queue = Vec::new();
        for t in techs.iter().take(Tech::COUNT * 2) {
            if have >> t.index() & 1 == 1 {
                continue;
            }
            if let Some(r) = t.def().requires.iter().find(|r| have >> r.index() & 1 == 0) {
                return Err(Er::NeedsTech(*r));
            }
            have |= 1 << t.index();
            queue.push(*t);
        }
        civ.research_queue = queue;
        Ok(())
    }

    pub(crate) fn research_step(&mut self, c: usize) {
        if self.civs[c].researching.is_none() {
            let queue = self.civs[c].research_queue.clone();
            if let Some(t) = queue.into_iter().find(|t| self.check_tech(c, *t).is_ok()) {
                let _ = self.research(c, t);
            }
        }
        let gain = self.civs[c].knowledge_rate / 60.0;
        let civ = &mut self.civs[c];
        let Some(t) = civ.researching else {
            // The cap is for idle scholars; points from elsewhere are never lost.
            civ.spare_points = civ.spare_points.max((civ.spare_points + gain).min(SPARE_CAP));
            let (id, waiting) = (civ.id, civ.spare_points > 4.0 && civ.tech_count() < Tech::COUNT as u32);
            if waiting {
                let text = say!("Your scholars have nothing to study. Pick something to research.");
                self.nag(id, Nag::IdleScholars, 150, NoticeKind::Info, text, None);
            }
            return;
        };
        let points = &mut civ.tech_points[t.index()];
        *points += gain + std::mem::take(&mut civ.spare_points);
        let over = *points - t.def().cost;
        if over >= 0.0 {
            civ.spare_points = over;
            civ.researching = None;
            self.learn(c, t, false);
        }
    }

    /// Adds loose knowledge points to the current research, or the bank.
    pub(crate) fn add_knowledge(&mut self, c: usize, points: f32) {
        let civ = &mut self.civs[c];
        match civ.researching {
            Some(t) => civ.tech_points[t.index()] += points,
            None => civ.spare_points += points,
        }
    }

    pub(crate) fn learn(&mut self, c: usize, t: Tech, quiet: bool) {
        let civ = &mut self.civs[c];
        civ.tech_mask |= 1 << t.index();
        civ.mods_dirty = true;
        civ.research_queue.retain(|q| *q != t);
        let id = civ.id;
        if !quiet {
            self.tell(
                id,
                NoticeKind::Good,
                say!(
                    "Discovered: {technology}. {text}",
                    technology = t.word(),
                    text = known(t.def().desc, &[])
                ),
                None,
            );
        }
        let civ = &mut self.civs[c];
        while let Some(next) = Age::from_index(civ.age.index() + 1) {
            if civ.tech_count() < next.techs_needed() {
                break;
            }
            civ.age = next;
            civ.policies.push(None);
            if quiet {
                continue;
            }
            let name = civ.name.clone();
            let first = !self.civs.iter().any(|o| o.id != id && !o.fallen && o.age >= next);
            let text = say!("{name} has entered a new age: {age}.", name, age = next.word());
            self.chronicle(
                Some(id),
                ChronicleKind::Age,
                say!("{name} entered a new age: {age}.", name, age = next.word()),
            );
            if first {
                self.notice(Audience::All, NoticeKind::Epic, text, None);
            } else {
                self.notice(Audience::All, NoticeKind::Info, text, None);
            }
            self.tell(
                id,
                NoticeKind::Good,
                say!("A new age brings a new policy slot and new discoveries."),
                None,
            );
            break;
        }
    }

    pub(crate) fn set_policy(&mut self, c: usize, slot: u8, policy: Option<Policy>) -> Result<(), CommandError> {
        let civ = &mut self.civs[c];
        let slot = usize::from(slot);
        let old = *civ.policies.get(slot).ok_or(Er::Invalid)?;
        if old == policy {
            return Ok(());
        }
        if let Some(p) = policy {
            if p.def().age > civ.age {
                return Err(Er::NotNow);
            }
            if civ.policies.contains(&Some(p)) {
                return Err(Er::LimitReached);
            }
        }
        if old.is_some() {
            // Changing the law costs money; the first law in a slot is free.
            civ.pay(&[(Resource::Gold, 20.0 * (civ.age.index() + 1) as f32)])?;
        }
        civ.policies[slot] = policy;
        civ.mods_dirty = true;
        Ok(())
    }
}
