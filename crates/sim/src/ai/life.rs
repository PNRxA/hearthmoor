//! Governors, town works and the newer dilemmas.

use super::*;
use Dilemma as D;
use Resource as R;

impl Mind<'_> {
    pub(super) fn life(&mut self) {
        self.pleas();
        self.posts();
        if self.steward || !self.mem.take(Chore::Life, self.now, 8 * SECOND) {
            return;
        }
        self.hire();
        self.town_works();
    }

    /// Gives governors what they ask for if it is not missed.
    fn pleas(&mut self) {
        let asks: Vec<(u32, Plea)> = (self.own.life.governors.iter())
            .filter_map(|g| g.plea.map(|p| (g.id, p.0)))
            .collect();
        for (governor, plea) in asks {
            let cost = plea.def().cost;
            if self.plenty(cost, 1.6) {
                self.set_aside(cost);
                self.out.push(Command::AnswerPlea { governor, grant: true });
            }
        }
    }

    /// Nobody waits at court while a town has no governor.
    fn posts(&mut self) {
        let life = &self.own.life;
        let idle = life.governors.iter().find(|g| g.town.is_none()).map(|g| g.id);
        let free = (life.towns.iter())
            .filter(|t| !life.governors.iter().any(|g| g.town == Some(t.town)))
            .max_by(|a, b| a.share.total_cmp(&b.share))
            .map(|t| t.town);
        if let (Some(governor), Some(town)) = (idle, free) {
            let town = Some(town);
            self.out.push(Command::AssignGovernor { governor, town });
        }
    }

    fn hire(&mut self) {
        let life = &self.own.life;
        // The one in waiting is a luxury.
        let vacant = life.governors.len() + 1 < usize::from(life.seats);
        if !vacant || life.candidates.is_empty() || self.stock(R::Gold) < life.fee as f32 * 1.7 {
            return;
        }
        let p = self.persona;
        let mood = self.own.happiness;
        let worth = |t: GovernorTrait| match t {
            GovernorTrait::GreenFingered => 1.3,
            GovernorTrait::PennyWise => 1.3 * p.trade,
            GovernorTrait::Bookish => 1.4 * p.science,
            GovernorTrait::Reveller => 1.0 + if mood < 48.0 { 1.0 } else { 0.0 },
            GovernorTrait::Drillmaster => p.war,
            GovernorTrait::Scaffolder => 1.1 * p.build,
            GovernorTrait::Haggler => p.trade,
            GovernorTrait::Stargazer => 1.1 * p.spread,
            GovernorTrait::SootStained => 1.1 * p.build,
            GovernorTrait::Woodwise => 1.2,
            GovernorTrait::Bonesetter => 0.9 + if self.own.health < 45.0 { 0.8 } else { 0.0 },
            GovernorTrait::Matchmaker => 1.2 * p.spread,
            GovernorTrait::NightOwl => 0.8 * p.war,
            GovernorTrait::Squirrel => 0.8,
            GovernorTrait::Dandy => 1.0,
            GovernorTrait::Mender => 1.0,
        };
        let best = (life.candidates.iter())
            .max_by(|a, b| {
                let of = |g: &GovernorView| worth(g.character) + 0.2 * f32::from(g.level);
                of(a).total_cmp(&of(b))
            })
            .map(|g| g.id as u8);
        if let Some(choice) = best {
            self.set_aside(&[(R::Gold, life.fee as f32)]);
            self.out.push(Command::HireGovernor { choice });
        }
    }

    /// Picks what towns are known for, and keeps their halls busy with what is lying around.
    fn town_works(&mut self) {
        let towns = self.own.life.towns.clone();
        for (i, t) in towns.iter().enumerate() {
            if t.focus.is_none() {
                let focus = self.calling(t.town, i);
                if let Some(focus) = focus {
                    self.out.push(Command::SetFocus { town: t.town, focus });
                }
            }
            if t.work.is_some() || self.alarmed() {
                continue;
            }
            if let Some(next) = HALLS.get(usize::from(t.hall))
                && next.age <= self.age
                && t.done.len() >= 2 * usize::from(t.hall)
                && self.plenty(next.cost, 1.5)
            {
                self.set_aside(next.cost);
                self.out.push(Command::UpgradeHall { town: t.town });
                continue;
            }
            let open = (Project::ALL.iter().copied())
                .filter(|p| p.def().hall <= t.hall && !t.done.contains(p))
                // What can be done again waits for what lasts.
                .filter(|p| self.plenty(p.def().cost, if p.def().again.is_some() { 3.5 } else { 1.9 }))
                .min_by_key(|p| p.def().again.is_some());
            if let Some(project) = open {
                self.set_aside(project.def().cost);
                self.out.push(Command::StartProject { town: t.town, project });
            }
        }
    }

    /// Whether this much could be spent and hardly missed.
    fn plenty(&self, cost: &[Amount], times: f32) -> bool {
        let waits = |r: R| self.mem.waiting.is_some_and(|w| w.0 == r);
        (cost.iter()).all(|(r, a)| {
            let left = self.purse[r.index()] - self.reserve[r.index()];
            left >= a * if waits(*r) { times + 1.0 } else { times }
        })
    }

    /// What a town should be known for: what it already does, tempered by taste. Young towns wait until there is
    /// something to go by.
    fn calling(&self, town: BuildingId, place: usize) -> Option<Focus> {
        let hall = self.towns.iter().find(|t| t.id == town)?.center;
        let p = self.persona;
        let near: Vec<BuildingKind> = (self.mine.iter())
            .filter(|b| done(b) && center(b.kind, b.at).dist(hall) < 16.0)
            .map(|b| b.kind)
            .collect();
        if near.len() < 9 {
            return None;
        }
        let taste = |f: Focus| match f {
            Focus::Farming => 0.6,
            Focus::Crafts => p.build,
            Focus::Trade => p.trade,
            Focus::Learning => 1.2 * p.science,
            Focus::Fortress => 0.7 * p.war,
            Focus::Arts => 0.9 * p.spread,
        };
        let score = |f: Focus| {
            let fits: u32 = near.iter().map(|k| f.weight(*k)).sum();
            (fits as f32 + 1.0) * taste(f) + chance(self.me, 300 + (place * 7 + f.index()) as u64)
        };
        (Focus::ALL.iter().copied()).max_by(|a, b| score(*a).total_cmp(&score(*b)))
    }

    /// An answer to one of the newer dilemmas. Stewards take the quiet way.
    pub(super) fn story_choice(&self, d: D) -> u8 {
        let options = d.def().options.len() as u8;
        let bold: &[u8] = match d {
            D::Foundling | D::FoundlingGrown | D::BearInMarket | D::LongTailedStar | D::PaintersBill => &[0],
            D::TwinInventors if self.persona.build > 1.1 => &[0, 1],
            D::TwinInventors => &[1],
            D::DebtRepaid if self.stock(R::Food) < 150.0 => &[0],
            D::DebtRepaid if self.persona.build > 1.0 => &[1],
            D::SameRope if self.persona.war > 1.0 => &[1, 2],
            D::SameRope | D::MillersThumb if self.own.happiness < 50.0 => &[1, 0],
            D::MillersThumb | D::Prisoner | D::SingingWell => &[0],
            D::FrostFair if self.own.happiness > 60.0 => &[1],
            D::GoatBorder | D::GiftThatEats if self.persona.war > 1.2 => &[1, 2],
            D::Wolves if self.army_power() > 4.0 => &[1],
            D::Pamphlets if self.persona.science > 1.1 => &[0],
            D::Pamphlets => &[1, 0],
            D::TwoChairs => &[2],
            _ => &[0, 1],
        };
        let quiet: &[u8] = match d {
            D::RightfulOwner => &[0, 1],
            D::BearInMarket | D::SitDown | D::LongList | D::MillersThumb => &[1, 0],
            D::LowWells | D::Wolves | D::GoatBorder | D::WeddingOak | D::Foundling | D::Pamphlets => &[0, 1],
            D::Prisoner | D::TwoChairs => &[2],
            _ if d.feast().is_some() => &[1],
            _ => &[],
        };
        let likes = if self.steward { quiet } else { bold };
        let ok = |o: &u8| self.plenty(crate::stories::price(d, *o), if self.steward { 1.0 } else { 1.5 });
        likes.iter().copied().find(ok).unwrap_or(options - 1)
    }
}
