//! Choices put to the ruler.

use crate::mods::TempKind;
use crate::*;
use CommandError as Er;
use Resource::*;
use hm_words::say;

const DAY: u64 = TICKS_PER_DAY;
/// Time to think before the default answer is taken.
const PATIENCE: u64 = 100 * TICKS_PER_SECOND as u64;

impl Sim {
    /// Raises new dilemmas and closes ignored ones.
    pub(crate) fn dilemma_step(&mut self, c: usize) {
        let now = self.tick;
        if let Some((d, until)) = self.civs[c].dilemma {
            if now >= until {
                // Silence is an answer: whatever costs nothing.
                let last = d.def().options.len() as u8 - 1;
                self.civs[c].dilemma = None;
                match d.legend() {
                    // There is only one of it, so nobody settles that by falling asleep.
                    Some(l) => self.legend_slips(c, l),
                    None => self.resolve(c, d, last),
                }
            }
            return;
        }
        if let Some(d) = self.next_story(c) {
            self.raise(c, d);
            return;
        }
        if now < self.civs[c].next_dilemma {
            return;
        }
        self.civs[c].next_dilemma = now + (self.rng.range(3.2, 5.8) * 600.0) as u64;
        let fitting: Vec<Dilemma> = Dilemma::in_play()
            .filter(|d| !d.is_untold() && self.its_turn(c, *d) && self.fits(c, *d))
            .collect();
        if fitting.is_empty() {
            return;
        }
        let civ = &self.civs[c];
        // An unhealthy realm is asking for trouble.
        let plague = civ.health < 45.0 && civ.pop > 25 && self.rng.chance(0.5) && !Dilemma::Plague.is_untold();
        let d = if plague {
            Dilemma::Plague
        } else {
            fitting[self.rng.below(fitting.len())]
        };
        self.raise(c, d);
    }

    /// Puts a dilemma to the ruler.
    fn raise(&mut self, c: usize, d: Dilemma) {
        let now = self.tick;
        let id = CivId(c as u16);
        // Two in a row leave no time to rule.
        let next = &mut self.civs[c].next_dilemma;
        *next = (*next).max(now + 2400);
        self.cast(c, d);
        if d == Dilemma::Plague {
            self.civs[c].set_temp(TempKind::Sickness, now + 2 * DAY);
        }
        if d == Dilemma::Fire {
            let near_forge = (self.buildings.iter())
                .filter(|b| b.owner == id && b.done && b.kind == BuildingKind::House)
                .map(|b| b.id)
                .next_back();
            if let Some(b) = near_forge.and_then(|b| self.buildings.get_mut(b.0)) {
                b.burning = 60;
            }
        }
        self.civs[c].dilemma = Some((d, now + PATIENCE));
        self.tell(
            id,
            NoticeKind::Info,
            say!("{story}: your people await a decision.", story = d.word()),
            None,
        );
    }

    fn fits(&self, c: usize, d: Dilemma) -> bool {
        let civ = &self.civs[c];
        let id = CivId(c as u16);
        if let Some(t) = d.tale() {
            return self.ready_for(c, t.when);
        }
        let owns = |f: &dyn Fn(&Building) -> bool| self.buildings.iter().any(|b| b.owner == id && b.done && f(b));
        match d {
            Dilemma::Refugees => civ.has(Food) > 70.0 && civ.housing >= civ.pop + 3,
            Dilemma::HarvestFestival => self.season() == Season::Autumn && owns(&|b| b.kind == BuildingKind::Farm),
            Dilemma::Plague => civ.health < 58.0 && civ.pop > 25,
            Dilemma::WanderingScholar => true,
            Dilemma::MerchantOffer => civ.has(Gold) >= 45.0,
            Dilemma::Fire => {
                owns(&|b| b.def().category == BuildCategory::Industry)
                    && (self.buildings.iter())
                        .filter(|b| b.owner == id && b.done && b.kind == BuildingKind::House)
                        .count()
                        >= 4
            }
            Dilemma::BanditToll => {
                let fair_game = self.cfg.raiders && civ.protected_until <= self.tick;
                fair_game && !self.bandits_retired(c) && self.routes.iter().any(|r| r.civ == id)
            }
            Dilemma::OldTree => self.capital(id).is_some_and(|t| {
                let trees = [Feature::Forest, Feature::Pine, Feature::Palm];
                self.land.count(t.center(), 9.0, &trees) >= 3
            }),
            _ => self.story_fits(c, d),
        }
    }

    pub(crate) fn answer_dilemma(&mut self, c: usize, d: Dilemma, option: u8) -> Result<(), CommandError> {
        let Some((open, _)) = self.civs[c].dilemma else {
            return Err(Er::Gone);
        };
        if open != d {
            return Err(Er::Gone);
        }
        if usize::from(option) >= d.def().options.len() {
            return Err(Er::Invalid);
        }
        self.civs[c].pay(price(d, option))?;
        self.civs[c].dilemma = None;
        self.resolve(c, d, option);
        Ok(())
    }

    /// Applies an outcome. Any price has been paid by now.
    fn resolve(&mut self, c: usize, d: Dilemma, option: u8) {
        let now = self.tick;
        let id = CivId(c as u16);
        let home = self.capital(id);
        self.remember(c, d, option);
        self.folk_hears(c, d, option);
        let civ = &mut self.civs[c];
        let text: String = match (d, option) {
            (Dilemma::Refugees, 0) => {
                civ.pop += 6;
                say!("Six new citizens find work and shelter. They will not forget it.")
            }
            (Dilemma::Refugees, 1) => {
                civ.set_temp(TempKind::Generosity, now + 2 * DAY);
                say!("Carts of bread roll out of the gate. Your people are proud.")
            }
            (Dilemma::Refugees, _) => {
                civ.set_temp(TempKind::ColdHearted, now + 2 * DAY);
                say!("The families walk on into the dusk. Nobody talks at supper.")
            }
            (Dilemma::HarvestFestival, 0) => {
                civ.set_temp(TempKind::HarvestFeast, now + 2 * DAY);
                say!("The tables groan and the fiddles do not stop until dawn.")
            }
            (Dilemma::HarvestFestival, 1) => {
                civ.set_temp(TempKind::HarvestSupper, now + 2 * DAY);
                say!("A quiet supper, a full belly, an early night.")
            }
            (Dilemma::HarvestFestival, _) => {
                civ.set_temp(TempKind::LongHours, now + 2 * DAY);
                say!("Work goes on. So does the muttering.")
            }
            (Dilemma::Plague, 0) => {
                civ.clear_temp(TempKind::Sickness);
                civ.set_temp(TempKind::Quarantine, now + DAY);
                say!("The quarter is sealed. Within days the coughing stops.")
            }
            (Dilemma::Plague, 1) => {
                civ.clear_temp(TempKind::Sickness);
                say!("The medicine is bitter, expensive and effective.")
            }
            (Dilemma::Plague, _) => {
                if self.rng.chance(0.4) {
                    civ.clear_temp(TempKind::Sickness);
                    say!("Fortune smiles. The sickness fades by itself.")
                } else {
                    civ.set_temp(TempKind::Sickness, now + 2 * DAY);
                    say!("The sickness spreads from street to street.")
                }
            }
            (Dilemma::WanderingScholar, 0) => {
                self.add_knowledge(c, 60.0);
                say!("The new school fills up in a morning: +60 knowledge.")
            }
            (Dilemma::WanderingScholar, _) => {
                if let Some(t) = home {
                    self.reveal(c, t.center(), 48.0);
                }
                say!("The scholar unrolls a map drawn on many journeys.")
            }
            (Dilemma::MerchantOffer, 0) => {
                civ.gain(Tools, 20.0);
                say!("Good steel, whoever it belonged to: +20 tools.")
            }
            (Dilemma::MerchantOffer, 1) => {
                if civ.has(Gold) >= 35.0 && self.rng.chance(0.5) {
                    civ.take(Gold, 35.0);
                    civ.gain(Tools, 20.0);
                    say!("A spit, a handshake, half the price: -35 gold, +20 tools.")
                } else {
                    say!("The merchant snaps the crate shut and leaves in a jingle of rings.")
                }
            }
            (Dilemma::MerchantOffer, _) => say!("The merchant shrugs and moves on."),
            (Dilemma::Fire, 0) => {
                civ.set_temp(TempKind::BucketChain, now + 250);
                for b in self.buildings.iter_mut().filter(|b| b.owner == id) {
                    b.burning = 0;
                }
                say!("Hand to hand, bucket to bucket. The fire is out.")
            }
            (Dilemma::Fire, _) => {
                let row = (self.buildings.iter())
                    .filter(|b| b.owner == id && b.done && b.kind == BuildingKind::House && b.burning > 0)
                    .min_by_key(|b| (b.tier, b.id))
                    .map(|b| b.id);
                if let Some(b) = row {
                    for b in self.buildings.iter_mut().filter(|b| b.owner == id) {
                        b.burning = 0;
                    }
                    self.destroy(b, None);
                    say!("One house pulled down, the rest of the row saved.")
                } else {
                    // The fire does not wait for an answer.
                    say!("Before anyone fetched a rope, the fire had burned itself out.")
                }
            }
            (Dilemma::BanditToll, 0) => say!("The rope comes down. The bandits even wave."),
            (Dilemma::BanditToll, 1) => {
                self.bandits(c);
                say!("The bandits did not take it well. A band is gathering near your border.")
            }
            (Dilemma::BanditToll, _) => {
                civ.set_temp(TempKind::RoadClosed, now + 2 * DAY);
                say!("The road stays closed. Caravans take the long way round.")
            }
            (Dilemma::OldTree, 0) => {
                self.add_culture(c, 40.0);
                say!("The street bends, the oak stays, and couples meet under it: +40 culture.")
            }
            (Dilemma::OldTree, _) => {
                civ.gain(Wood, 120.0);
                civ.set_temp(TempKind::MissedTree, now + 2 * DAY);
                say!("It takes six people two days. The valley looks bare: +120 wood.")
            }
            _ if d.is_spare() => self.tell_tale(c, d, option),
            _ => self.story(c, d, option),
        };
        self.tell(id, NoticeKind::Info, text, home);
    }

    /// A small band appears just outside the realm and comes looking for trouble.
    pub(crate) fn bandits(&mut self, c: usize) {
        let id = CivId(c as u16);
        let Some(home) = self.capital(id).map(TilePos::center) else {
            return;
        };
        let reach = 20.0;
        for _ in 0..40 {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let p = Pos::new(home.x + reach * a.cos(), home.y + reach * a.sin());
            let open = p.x > 1.0
                && p.y > 1.0
                && self.step_cost(None, p.tile()).is_some()
                && self.tile(p.tile()).owner.is_none();
            if !open {
                continue;
            }
            for _ in 0..2 + self.civs[c].age.index() {
                let spot = self.open_spot(None, p).unwrap_or(p);
                let unit = self.add_unit(UnitKind::Raider, None, spot);
                if let Some(u) = self.units.get_mut(unit.0) {
                    u.stance = Stance::Aggressive;
                    u.raider = Some(Raider {
                        camp: PoiId(u32::MAX),
                        phase: RaidPhase::Raid {
                            on: id,
                            until: self.tick + 1800,
                        },
                    });
                }
            }
            return;
        }
    }

    pub(crate) fn hold_festival(&mut self, c: usize) -> Result<(), CommandError> {
        let now = self.tick;
        let civ = &mut self.civs[c];
        if now < civ.festival_ready {
            return Err(Er::NotNow);
        }
        let pop = civ.pop as f32;
        let gold = (25.0 + pop * 0.5).round();
        let (ale, food) = ((pop * 0.2).ceil(), (pop * 1.0).ceil());
        let feast = if civ.has(Ale) >= ale { (Ale, ale) } else { (Food, food) };
        civ.pay(&[(Gold, gold), feast])?;
        civ.set_temp(TempKind::Festival, now + DAY);
        civ.festival_ready = now + 3 * DAY;
        let (id, home) = (civ.id, self.capital(CivId(c as u16)));
        self.tell(
            id,
            NoticeKind::Good,
            say!("Lanterns in every window: the festival has begun!"),
            home,
        );
        Ok(())
    }
}

/// What an option costs up front. Matches the hints in the content tables.
pub(crate) fn price(d: Dilemma, option: u8) -> &'static [Amount] {
    if let Some(t) = d.tale() {
        return t.answers.get(usize::from(option)).map_or(&[], |a| a.price);
    }
    match (d, option) {
        (Dilemma::Refugees, 0) => &[(Food, 60.0)],
        (Dilemma::Refugees, 1) => &[(Food, 30.0)],
        (Dilemma::HarvestFestival, 0) => &[(Food, 80.0), (Gold, 40.0)],
        (Dilemma::HarvestFestival, 1) => &[(Food, 30.0)],
        (Dilemma::Plague, 1) => &[(Gold, 100.0)],
        (Dilemma::WanderingScholar, 0) => &[(Gold, 60.0)],
        (Dilemma::MerchantOffer, 0) => &[(Gold, 70.0)],
        (Dilemma::BanditToll, 0) => &[(Gold, 50.0)],
        _ => crate::stories::price(d, option),
    }
}
