//! What towns make of themselves: a focus with growing renown, better halls, and projects.

use crate::mods::mult;
use crate::*;
use CommandError as Er;
use hm_words::{known, say};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct TownLife {
    pub focus: Option<Focus>,
    pub rank: u8,
    pub renown: f32,
    /// Of finished buildings that fit the focus.
    pub weight: u32,
    pub done: Vec<Project>,
    pub work: Option<(TownWork, f32)>,
    /// Of the realm's people, as of the last look.
    pub share: f32,
}

/// Cost and seconds of the next thing a hall may be busy with.
fn bill(work: TownWork, hall: u8) -> (Cost, f32) {
    match work {
        TownWork::Hall => HALLS.get(usize::from(hall)).map_or((&[], 1.0), |h| (h.cost, h.secs)),
        TownWork::Project(p) => (p.def().cost, p.def().secs),
    }
}

fn rank_of(renown: f32, weight: u32) -> u8 {
    (0..FOCUS_RANKS)
        .take_while(|r| renown >= FOCUS_RENOWN[*r] && weight >= FOCUS_WEIGHT[*r])
        .count() as u8
}

impl Sim {
    pub(crate) fn towns_step(&mut self, c: usize) {
        let civ = CivId(c as u16);
        let halls: Vec<BuildingId> = (self.buildings.iter())
            .filter(|b| b.owner == civ && b.is_town() && b.done)
            .map(|b| b.id)
            .collect();
        let mut towns = std::mem::take(&mut self.civs[c].life.towns);
        towns.retain(|id, _| halls.iter().any(|h| h.0 == *id));
        let speed = mult(self.civs[c].mods.build);
        for id in halls {
            let t = towns.entry(id.0).or_default();
            if let Some(focus) = t.focus {
                t.weight = self.fitting(civ, id, focus);
                t.renown = (t.renown + t.weight.min(FOCUS_PACE) as f32 / 60.0).min(FOCUS_RENOWN[FOCUS_RANKS - 1] * 1.2);
                let rank = rank_of(t.renown, t.weight);
                if rank != t.rank {
                    self.civs[c].mods_dirty = true;
                    let (place, name) = (self.hall_name(id), focus.word());
                    let at = self.buildings.get(id.0).map(|b| b.at);
                    let (kind, text) = if rank > t.rank {
                        let text = say!(
                            "Word spreads: {place} is known for something. {focus}, rank {rank}.",
                            place,
                            focus = name,
                            rank
                        );
                        (NoticeKind::Good, text)
                    } else {
                        let text = say!(
                            "{place} is losing its good name: {focus}. It has too few buildings for it.",
                            place,
                            focus = name
                        );
                        (NoticeKind::Warning, text)
                    };
                    t.rank = rank;
                    self.tell(civ, kind, text, at);
                }
            }
            let Some(b) = self.buildings.get(id.0) else { continue };
            let (hall, quiet) = (b.tier, b.burning == 0);
            let Some((work, done)) = &mut t.work else { continue };
            // Nobody saws planks while the roof burns.
            if quiet {
                *done += speed / bill(*work, hall).1.max(1.0);
            }
            if *done < 1.0 {
                continue;
            }
            let work = *work;
            t.work = None;
            if let TownWork::Project(p) = work
                && p.def().again.is_none()
            {
                t.done.push(p);
            }
            self.town_work_done(c, id, work);
        }
        self.civs[c].life.towns = towns;
    }

    /// Weight of everything in a town that adds to its name for something.
    fn fitting(&self, civ: CivId, town: BuildingId, focus: Focus) -> u32 {
        let buildings = (self.buildings.iter())
            .filter(|b| b.owner == civ && b.town == town && b.done && !b.paused)
            .map(|b| focus.weight(b.kind))
            .sum::<u32>();
        let calls = |id: BuildingId| {
            self.buildings
                .get(id.0)
                .is_some_and(|b| b.town == town && b.owner == civ)
        };
        let routes = match focus {
            Focus::Trade => (self.routes.iter())
                .filter(|r| r.civ == civ && (calls(r.from) || calls(r.to)))
                .count(),
            _ => 0,
        };
        buildings + routes as u32
    }

    fn town_work_done(&mut self, c: usize, id: BuildingId, work: TownWork) {
        let civ = CivId(c as u16);
        self.civs[c].mods_dirty = true;
        let place = self.hall_name(id);
        let mut again = None;
        if let TownWork::Project(p) = work
            && let Some((culture, prestige)) = p.def().again
        {
            self.civs[c].culture += culture;
            self.civs[c].life.prestige += prestige;
            again = Some((culture, prestige));
        }
        let Some(b) = self.buildings.get_mut(id.0) else { return };
        if let TownWork::Project(p) = work {
            b.culture += p.def().again.map_or(0.0, |a| a.0);
        }
        let (at, center) = (b.at, b.center());
        let text = match work {
            TownWork::Hall => {
                b.tier = (b.tier + 1).min(HALLS.len() as u8);
                let hall = &HALLS[usize::from(b.tier) - 1];
                if b.tier > 2 {
                    let entry = say!("{place} raised a new hall: {hall}.", place, hall = hall.word());
                    self.chronicle(Some(civ), ChronicleKind::Town, entry);
                }
                say!(
                    "{place} has a new hall: {hall}. {text}",
                    place,
                    hall = hall.word(),
                    text = known(hall.desc, &[])
                )
            }
            TownWork::Project(p) => {
                let (project, text) = (p.word(), known(p.def().desc, &[]));
                match again {
                    Some((culture, prestige)) => {
                        say!(
                            "{place}: {project} finished. {text} +{culture} culture, +{prestige} prestige.",
                            place,
                            project,
                            text,
                            culture,
                            prestige
                        )
                    }
                    None => say!("{place}: {project} finished. {text}", place, project, text),
                }
            }
        };
        let kind = BuildingKind::TownCenter;
        self.fx(center, Fx::Built { at, kind });
        self.tell(civ, NoticeKind::Good, text, Some(at));
    }

    /// The hall level of a finished town of ours, and its page in the book.
    fn own_town(&mut self, c: usize, id: BuildingId) -> Result<(u8, &mut TownLife), CommandError> {
        let b = self.own_building(CivId(c as u16), id)?;
        if !b.is_town() || !b.done {
            return Err(Er::Invalid);
        }
        let hall = b.tier;
        Ok((hall, self.civs[c].life.towns.entry(id.0).or_default()))
    }

    pub(crate) fn set_focus(&mut self, c: usize, id: BuildingId, focus: Focus) -> Result<(), CommandError> {
        let (_, t) = self.own_town(c, id)?;
        if t.focus == Some(focus) {
            return Ok(());
        }
        let fee = match t.focus {
            Some(_) => FOCUS_CHANGE * f32::from(t.rank + 1),
            None => 0.0,
        };
        self.civs[c].pay(&[(Resource::Gold, fee)])?;
        let weight = self.fitting(CivId(c as u16), id, focus);
        let (_, t) = self.own_town(c, id)?;
        (t.focus, t.rank, t.renown, t.weight) = (Some(focus), 0, 0.0, weight);
        self.civs[c].mods_dirty = true;
        Ok(())
    }

    pub(crate) fn start_work(&mut self, c: usize, id: BuildingId, work: TownWork) -> Result<(), CommandError> {
        let age = self.civs[c].age;
        let (hall, t) = self.own_town(c, id)?;
        match work {
            TownWork::Hall => {
                let next = HALLS.get(usize::from(hall)).ok_or(Er::LimitReached)?;
                if next.age > age {
                    return Err(Er::NeedsAge(next.age));
                }
            }
            TownWork::Project(p) => {
                if t.done.contains(&p) {
                    return Err(Er::LimitReached);
                }
                if p.def().hall > hall {
                    return Err(Er::NeedsHall(p.def().hall));
                }
            }
        }
        if t.work.is_some() {
            return Err(Er::HallBusy);
        }
        self.civs[c].pay(bill(work, hall).0)?;
        self.own_town(c, id)?.1.work = Some((work, 0.0));
        Ok(())
    }

    pub(crate) fn cancel_work(&mut self, c: usize, id: BuildingId) -> Result<(), CommandError> {
        let (hall, t) = self.own_town(c, id)?;
        let (work, _) = t.work.take().ok_or(Er::Gone)?;
        self.civs[c].refund(bill(work, hall).0, 1.0);
        Ok(())
    }

    pub(crate) fn town_views(&self, c: usize) -> Vec<TownView> {
        (self.civs[c].life.towns.iter())
            .map(|(id, t)| TownView {
                town: BuildingId(*id),
                focus: t.focus,
                rank: t.rank,
                renown: t.renown,
                weight: t.weight,
                hall: self.buildings.get(*id).map_or(1, |b| b.tier),
                done: t.done.clone(),
                work: t.work,
                share: t.share,
            })
            .collect()
    }

    /// What can be read on a town hall's sign.
    pub(crate) fn sign_of(&self, b: &Building) -> Option<(Focus, u8)> {
        let t = self.civs[usize::from(b.owner.0)].life.towns.get(&b.id.0)?;
        t.focus.map(|f| (f, t.rank))
    }
}

impl Building {
    /// How the people in it live. A finer hall is no finer home.
    pub fn home_tier(&self) -> &'static HouseTier {
        let tier = if self.is_town() { 1 } else { self.tier.clamp(1, 4) };
        &HOUSE_TIERS[usize::from(tier) - 1]
    }
    /// How many levels its hall is above the plain one. 0 for everything else.
    pub fn grandeur(&self) -> f32 {
        if self.is_town() {
            f32::from(self.tier.clamp(1, HALLS.len() as u8) - 1)
        } else {
            0.0
        }
    }
}
