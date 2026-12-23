//! Matters of state: studies, laws, taxes, diplomacy, trade and new towns.

use super::*;
use Resource as R;

/// The order in which an average realm studies.
const STUDIES: [Tech; Tech::COUNT] = [
    Tech::Agriculture,
    Tech::Storytelling,
    Tech::Pottery,
    Tech::Carpentry,
    Tech::Mining,
    Tech::Writing,
    Tech::Wayfinding,
    Tech::Brewing,
    Tech::Trade,
    Tech::BronzeWorking,
    Tech::AnimalHusbandry,
    Tech::Masonry,
    Tech::Herbalism,
    Tech::Archery,
    Tech::CropRotation,
    Tech::Kilns,
    Tech::Weaving,
    Tech::Philosophy,
    Tech::Currency,
    Tech::Aqueducts,
    Tech::Theology,
    Tech::Milling,
    Tech::Education,
    Tech::Engineering,
    Tech::IronWorking,
    Tech::Sailing,
    Tech::Coinage,
    Tech::HorsebackRiding,
    Tech::Shipbuilding,
    Tech::Architecture,
    Tech::Guilds,
    Tech::Drama,
    Tech::Machinery,
    Tech::Navigation,
    Tech::Fortification,
    Tech::Medicine,
    Tech::Banking,
    Tech::Astronomy,
    Tech::Chivalry,
    Tech::Mechanisation,
    Tech::Enlightenment,
    Tech::Gunpowder,
];

impl Mind<'_> {
    pub(super) fn research(&mut self) {
        if self.own.researching.is_some() || self.steward && !self.own.research_queue.is_empty() {
            return;
        }
        let p = self.persona;
        let coastal = self.coastal();
        let wish = |t: Tech, place: usize| {
            let lean = match t.def().branch {
                TechBranch::Growth => 0.0,
                TechBranch::Industry => (p.build - 1.0) * 3.0,
                TechBranch::Society => (p.science + p.trade - 2.0) * 3.0,
                TechBranch::Warfare => (p.war - 1.0) * 9.0 + if self.at_war() || self.alarmed() { 4.0 } else { 0.0 },
            };
            // The opening is the same for everyone: food, then letters.
            let lean = if place < 6 {
                0.0
            } else {
                lean + chance(self.me, 100 + t.index() as u64) * 3.0
            };
            // Whoever lives by the sea wants to know what is on the other side.
            let salt = match t {
                Tech::Sailing if coastal => 9.0,
                Tech::Shipbuilding if self.mem.pirates_seen > 0 => 5.0,
                _ => 0.0,
            };
            // The last wonder is in sight, and everyone knows what it takes.
            let last = match t {
                Tech::Astronomy | Tech::Medicine | Tech::Banking | Tech::Enlightenment if self.age == Age::Reason => {
                    14.0
                }
                _ => 0.0,
            };
            lean + salt + last - place as f32
        };
        let open = |t: &Tech| t.def().age <= self.age && !self.knows(*t);
        let best = (STUDIES.iter().copied().enumerate())
            .filter(|(_, t)| open(t))
            .max_by(|a, b| wish(a.1, a.0).total_cmp(&wish(b.1, b.0)));
        let Some((_, mut tech)) = best else { return };
        // Study whatever it builds on first.
        while let Some(r) = tech.def().requires.iter().find(|r| !self.knows(**r)) {
            tech = *r;
        }
        self.out.push(Command::Research { tech });
    }

    pub(super) fn taxes(&mut self) {
        if !self.mem.due(Chore::Taxes, self.now) {
            return;
        }
        let now = self.own.taxes.unwrap_or(TaxRate::Normal);
        let mood = self.own.happiness;
        let (gold, income) = (self.stock(R::Gold), self.rate(R::Gold));
        let pop = self.own.population as f32;
        let up = TaxRate::from_index(now.index() + 1);
        let down = now.index().checked_sub(1).and_then(TaxRate::from_index);
        // Happiness once people get used to the new rate.
        let then = |t: TaxRate| mood + t.happiness() - now.happiness();
        let broke = gold < 30.0 && income < 0.0;
        let wants = 80.0 + pop * 4.0;
        let next = if mood < 34.0 && !broke || mood < 22.0 {
            down
        } else if broke && mood > 30.0 {
            up
        } else if self.steward {
            // With money in the bank there is no reason to squeeze anyone.
            down.filter(|_| gold > wants && income > 0.0 && now > TaxRate::Normal)
        } else if gold < wants && income < 4.0 + pop * 0.15 && up.is_some_and(|t| then(t) > 47.0) {
            up
        } else if gold > wants * 2.5 && income > 10.0 && (mood < 66.0 || gold > wants * 6.0)
            || mood < 42.0 && income > 2.0
        {
            down
        } else {
            None
        };
        if let Some(rate) = next {
            self.mem.pause(Chore::Taxes, self.now + 50 * SECOND);
            self.out.push(Command::SetTaxes { rate });
        }
    }

    pub(super) fn policies(&mut self) {
        let Some(slot) = self.own.policies.iter().position(Option::is_none) else {
            return;
        };
        if !self.mem.take(Chore::Policy, self.now, 10 * SECOND) {
            return;
        }
        let p = self.persona;
        let mood = self.own.happiness;
        let worth = |law: Policy| match law {
            Policy::Homesteading => 3.0,
            Policy::OpenGranaries => 1.4 + if mood < 46.0 { 2.5 } else { 0.0 },
            Policy::Corvee => p.build + if mood > 62.0 { 0.8 } else { -0.8 },
            Policy::FreeMarkets => 2.2 * p.trade,
            Policy::Conscription => 0.9 * p.war + if self.at_war() { 1.5 } else { 0.0 },
            Policy::Patronage => 1.8 * p.build,
            Policy::Meritocracy => 2.7 * p.science,
            Policy::Pilgrimage => 2.0,
            Policy::Frugality => 1.2 + if self.rate(R::Gold) < 5.0 { 1.4 } else { 0.0 },
            Policy::GuildCharters => 2.6,
            Policy::StandingArmy => 1.7 * p.war,
            Policy::PublicHealth => 2.8,
            Policy::WildWardens if self.sim.wildness().is_none() => 0.0,
            Policy::WildWardens => 1.9 * p.spread,
        };
        let best = (Policy::ALL.iter().copied())
            .filter(|l| l.def().age <= self.age && !self.own.policies.contains(&Some(*l)))
            .max_by(|a, b| worth(*a).total_cmp(&worth(*b)));
        if best.is_some() {
            self.out.push(Command::SetPolicy {
                slot: slot as u8,
                policy: best,
            });
        }
    }

    pub(super) fn festival(&mut self) {
        let pop = self.own.population as f32;
        let flush = self.stock(R::Gold) > 140.0 + pop && self.stock(R::Food) > pop * 4.0;
        let ready = self.own.festival_cooldown == 0 && self.own.festival_ticks == 0;
        if ready && flush && self.own.happiness < 66.0 && self.mem.take(Chore::Festival, self.now, MINUTE) {
            self.out.push(Command::HoldFestival);
        }
    }

    pub(super) fn dilemma(&mut self) {
        let Some(d) = self.own.dilemma.map(|d| d.dilemma) else {
            return;
        };
        // What becomes of a beast with a name is not for a steward to say. Unanswered, it goes its way.
        if self.steward && d.legend().is_some() {
            return;
        }
        let pop = self.own.population as f32;
        let (gold, food) = (self.stock(R::Gold), self.stock(R::Food));
        let mood = self.own.happiness;
        let room = self.own.housing >= self.own.population + 4;
        let rich = |g: f32| gold > g && !self.steward;
        let option = match d {
            Dilemma::Refugees if room && food > 60.0 + pop * 3.0 => 0,
            Dilemma::Refugees if food > 30.0 + pop * 2.0 => 1,
            Dilemma::Refugees => 2,
            Dilemma::HarvestFestival if rich(120.0) && food > 80.0 + pop * 4.0 => 0,
            Dilemma::HarvestFestival if food > 30.0 + pop * 1.5 => 1,
            Dilemma::HarvestFestival => 2,
            Dilemma::Plague if gold > 130.0 => 1,
            Dilemma::Plague => 0,
            Dilemma::WanderingScholar if rich(90.0) => 0,
            Dilemma::WanderingScholar => 1,
            Dilemma::MerchantOffer if rich(120.0) && self.stock(R::Tools) < 40.0 => 0,
            Dilemma::MerchantOffer if rich(60.0) => 1,
            Dilemma::MerchantOffer => 2,
            Dilemma::Fire => 0,
            Dilemma::BanditToll if self.army_power() > 4.0 => 1,
            Dilemma::BanditToll if gold > 80.0 => 0,
            Dilemma::BanditToll => 2,
            Dilemma::OldTree if mood < 45.0 || self.persona.build >= 1.0 || self.steward => 0,
            Dilemma::OldTree => 1,
            _ => self.story_choice(d),
        };
        self.out.push(Command::AnswerDilemma { dilemma: d, option });
    }

    // -- diplomacy --

    /// How we feel about another realm.
    pub(super) fn feeling(&self, about: CivId) -> f32 {
        let ours = self.sim.civs_for(about).into_iter().find(|c| c.id == self.me);
        ours.map_or(0.0, |c| f32::from(c.opinion))
    }

    /// What a pile of goods is worth to us: more of what we lack, less of what we drown in.
    pub(super) fn worth(&self, goods: &[(R, u32)]) -> f32 {
        goods
            .iter()
            .map(|(r, n)| {
                let level = if *r == R::Gold {
                    0.4
                } else {
                    self.stock(*r) / self.own.storage.max(1.0)
                };
                let need = match level {
                    _ if self.mem.waiting.is_some_and(|w| w.0 == *r) => 1.35,
                    l if l < 0.12 => 1.2,
                    l if l > 0.8 => 0.7,
                    _ => 1.0,
                };
                self.prices[r.index()] * *n as f32 * need
            })
            .sum()
    }

    /// Whether giving these goods away leaves enough to live on.
    pub(super) fn can_spare(&self, goods: &[(R, u32)]) -> bool {
        goods.iter().all(|(r, n)| {
            let keep = if *r == R::Food {
                self.own.population as f32 * 3.0
            } else {
                15.0
            };
            self.stock(*r) - *n as f32 >= keep
        })
    }

    fn losing(&self) -> bool {
        let Some((on, since, start)) = self.mem.war else {
            return false;
        };
        let foes: f32 = (self.foes.iter()).filter(|u| u.owner == Some(on)).count() as f32;
        self.army_power() < start * 0.5
            || foes > 4.0 && self.army_power() < foes * 0.8
            || self.now > since + 14 * MINUTE
    }

    /// Answers proposals.
    pub(super) fn offers(&mut self) {
        let mine: Vec<OfferView> = self.own.offers.iter().filter(|o| o.to == self.me).cloned().collect();
        let mut bought = false;
        for o in mine {
            let Some(them) = self.civ(o.from) else { continue };
            let (score, relation) = (them.score as f32, them.relation);
            let my_score = self.own.score.total() as f32;
            let feeling = self.feeling(o.from);
            let accept = match &o.deal {
                Deal::Peace => {
                    let long = self.mem.war.is_some_and(|w| self.now > w.1 + 4 * MINUTE);
                    self.steward || self.losing() || long || self.persona.war < 1.0
                }
                // Pacts bind the realm; a steward leaves them for the ruler to answer.
                _ if self.steward => continue,
                Deal::TradePact => feeling > -18.0 * self.persona.trade,
                // Those who like a fight keep their options open.
                Deal::NonAggression => feeling > 14.0 * (self.persona.war - 0.9) || score > my_score * 1.4,
                Deal::Alliance => {
                    let allies = self.civs.iter().filter(|c| c.relation == Relation::Allied).count();
                    feeling > 28.0 && allies < 2 && score > my_score * 0.45 && relation != Relation::War
                }
                Deal::Exchange { give, take } => {
                    let margin = 1.08 - feeling.clamp(-40.0, 60.0) / 400.0;
                    self.can_spare(take) && self.worth(give) >= self.worth(take) * margin
                }
                // One at a time, and only what will be used. Otherwise it would end as a present for the best friend,
                // who may well be the one who sold it.
                Deal::Relic { relic, gold } => {
                    let fair = RELIC_WORTH * (0.8 + feeling.clamp(-40.0, 60.0) / 200.0);
                    let wanted = *gold as f32 <= fair && self.can_spare(&[(Resource::Gold, *gold)]);
                    let accept = wanted && !bought && self.has_use_for(*relic);
                    bought |= accept;
                    accept
                }
            };
            self.out.push(Command::Respond { offer: o.id, accept });
        }
    }

    /// Keeps track of the war we are in, and ends it when it no longer pays.
    pub(super) fn sue_for_peace(&mut self) {
        let foes: Vec<CivId> = self
            .civs
            .iter()
            .filter(|c| c.relation == Relation::War)
            .map(|c| c.id)
            .collect();
        match self.mem.war {
            Some((on, ..)) if foes.contains(&on) => {}
            _ => {
                if self.mem.war.is_some() {
                    // Time to lick our wounds.
                    self.mem.pause(Chore::War, self.now + 25 * MINUTE);
                }
                self.mem.war = foes.first().map(|on| (*on, self.now, self.army_power()));
            }
        }
        if foes.is_empty() || !self.steward && !self.losing() || !self.mem.take(Chore::Peace, self.now, 50 * SECOND) {
            return;
        }
        for to in foes {
            if !self.asked(to, &Deal::Peace) {
                self.out.push(Command::Propose { to, deal: Deal::Peace });
            }
        }
    }

    fn asked(&self, to: CivId, deal: &Deal) -> bool {
        let same = |d: &Deal| std::mem::discriminant(d) == std::mem::discriminant(deal);
        self.own
            .offers
            .iter()
            .any(|o| o.from == self.me && o.to == to && same(&o.deal))
    }

    /// Courts one neighbour at a time: pacts, swaps, gifts, and now and then a war.
    pub(super) fn diplomacy(&mut self) {
        let next = (self.civs.iter())
            .filter(|c| c.id != self.me && c.met && c.ruler != Ruler::Fallen && c.relation != Relation::War)
            .find(|c| self.mem.due(Chore::Court(c.id), self.now))
            .cloned();
        let Some(them) = next else { return };
        let patience = (3.0 + 3.0 * self.roll(1)) * MINUTE as f32;
        // People have better things to do than answer the same envoy every few minutes.
        let patience = patience * if them.ruler == Ruler::Human { 3.0 } else { 1.0 };
        self.mem.pause(Chore::Court(them.id), self.now + patience as u64);

        let feeling = self.feeling(them.id);
        let theirs = f32::from(them.opinion);
        let human = them.ruler == Ruler::Human;
        let my_score = self.own.score.total() as f32;
        let score = them.score as f32;
        let allies = self.civs.iter().filter(|c| c.relation == Relation::Allied).count();
        let to = them.id;

        if self.wants_war(&them, feeling) {
            self.out.push(match them.relation {
                Relation::NonAggression => Command::BreakPact { with: to },
                _ => Command::DeclareWar { on: to },
            });
            return;
        }
        // Warlike rulers do not tie their hands towards weaker neighbours.
        let prey = self.persona.war > 1.2 && score < my_score * 0.95 && !human;
        let deal = if prey {
            None
        } else if !them.trade_pact
            && self.knows(Tech::Trade)
            && them.age >= Age::Bronze
            && feeling > -8.0 * self.persona.trade
        {
            Some(Deal::TradePact)
        } else if them.relation == Relation::Neutral
            && (feeling > 6.0 && self.persona.war < 1.15 || score > my_score * 1.5)
        {
            Some(Deal::NonAggression)
        } else if them.relation == Relation::NonAggression && feeling > 26.0 && (theirs > 22.0 || human) && allies < 2 {
            Some(Deal::Alliance)
        } else {
            self.swap()
        };
        if let Some(deal) = deal.filter(|d| !self.asked(to, d)) {
            self.out.push(Command::Propose { to, deal });
            return;
        }
        // Soothe a strong neighbour who dislikes us, or thank a friend.
        let wary = theirs < -14.0 && score > my_score * 0.9 && !human;
        if (wary || feeling > 30.0 && self.roll(2) < 0.25) && self.stock(R::Gold) > 220.0 {
            self.out.push(Command::SendGift {
                to,
                resource: R::Gold,
                amount: 40,
            });
        }
    }

    /// Something we have plenty of for something we are waiting for.
    fn swap(&self) -> Option<Deal> {
        let (need, since) = self.mem.waiting?;
        if need == R::Gold || self.now < since + 20 * SECOND {
            return None;
        }
        let plenty = (R::ALL.iter().copied())
            .filter(|r| !matches!(r, R::Gold | R::Tools) && *r != need)
            .map(|r| (r, self.stock(r) / self.own.storage.max(1.0)))
            .filter(|(_, l)| *l > 0.5)
            .max_by(|a, b| a.1.total_cmp(&b.1))?
            .0;
        let n = 40.0f32;
        let price = |r: R| self.prices[r.index()];
        let give = (n * price(need) / price(plenty) * 1.2)
            .round()
            .min(self.stock(plenty) * 0.5) as u32;
        (give > 0).then(|| Deal::Exchange {
            give: vec![(plenty, give)],
            take: vec![(need, n as u32)],
        })
    }

    /// Wars are rare and have a reason: a bad neighbour, or an easy prize for a warlike ruler.
    fn wants_war(&self, them: &CivPublic, feeling: f32) -> bool {
        let p = self.persona.war;
        let mood = self.sim.cfg.rules.temperament;
        let patience = if mood == Temperament::Fierce { 18 } else { 28 };
        let eligible = !self.at_war()
            && mood != Temperament::Gentle
            && self.now > patience * MINUTE
            && self.age >= Age::Bronze
            && self.mem.due(Chore::War, self.now)
            // Nobody is home to answer.
            && them.ruler != Ruler::Steward
            && them.relation != Relation::Allied
            && !self.alarmed()
            && self.own.happiness > 42.0;
        let near = (self.mem.places.values())
            .any(|q| q.owner == them.id && q.kind == BuildingKind::TownCenter && self.home_dist(q.at.center()) < 65.0);
        let squads = self.soldiers().filter(|u| u.kind != UnitKind::Scout).count() as f32;
        let force = self.army_power();
        let seen = self.theirs_in_sight(them.id);
        if !eligible || !near || squads < 6.0 || force < 8.0 || force < seen * 1.4 {
            return false;
        }
        let ratio = self.own.score.total() as f32 / (them.score as f32).max(1.0);
        // Old grievances, an easy prize, and the restlessness of an idle army.
        let grudge = -feeling / 40.0;
        let greed = (ratio - 1.0).clamp(0.0, 1.0) * 1.2;
        let ambition = (p - 1.0).max(0.0) + (force / 40.0).min(0.3);
        let bound = if them.relation == Relation::NonAggression {
            0.4
        } else {
            0.0
        };
        let will = (grudge + greed + ambition) * p - bound;
        will > 0.5 && ratio > 1.1 && self.roll(3) < will * 0.4
    }

    fn theirs_in_sight(&self, them: CivId) -> f32 {
        let units = self.sim.units_for(self.me);
        units
            .iter()
            .filter(|u| u.owner == Some(them) && u.kind.is_military())
            .count() as f32
    }

    // -- trade --

    pub(super) fn trade(&mut self) {
        let open = self.count_done(BuildingKind::Market) + self.count_done(BuildingKind::Dock) > 0;
        if !open || !self.mem.take(Chore::Market, self.now, 8 * SECOND) {
            return;
        }
        let pop = self.own.population as f32;
        let gold = self.stock(R::Gold);
        let price = |r: R| self.prices[r.index()].max(0.05);
        let mut buy = |r: R, n: f32, share: f32| {
            let n = n
                .min(gold * share / (price(r) * 1.3))
                .min(self.own.storage - self.own.stock[r.index()])
                .floor();
            if n >= 4.0 {
                self.out.push(Command::MarketTrade {
                    resource: r,
                    amount: n as i32,
                });
            }
            n >= 4.0
        };
        // Bread before anything else.
        if self.own.stock[R::Food.index()] < pop * 1.2
            && self.own.rates[R::Food.index()] < 0.0
            && buy(R::Food, pop * 2.5, 0.7)
        {
            return;
        }
        if self.steward {
            return;
        }
        let settles =
            self.own.stock[R::Tools.index()] < 6.0 && self.own.known.contains(&Tech::Wayfinding) && pop > 30.0;
        if settles && gold > 90.0 && buy(R::Tools, 7.0, 0.6) {
            return;
        }
        if let Some((r, since)) = self.mem.waiting
            && r != R::Gold
            && self.now > since + 30 * SECOND
            && gold > 100.0
            && buy(r, 45.0, 0.4)
        {
            return;
        }
        // Sell what we cannot use, unless the price is miserable. In need, sell more.
        let need = gold < 60.0 && self.rate(R::Gold) < 4.0;
        let limit = if need { 0.4 } else { 0.86 };
        let floor = if need { 0.4 } else { 0.55 };
        let glut = (R::ALL.iter().copied())
            .filter(|r| !matches!(r, R::Gold | R::Tools))
            .filter(|r| *r != R::Food || self.season != Season::Autumn)
            .map(|r| (r, self.stock(r) / self.own.storage.max(1.0)))
            .filter(|(r, l)| *l > limit && price(*r) > r.base_price() * floor)
            .max_by(|a, b| (a.1 * a.0.base_price()).total_cmp(&(b.1 * b.0.base_price())));
        if let Some((r, _)) = glut {
            self.out.push(Command::MarketTrade {
                resource: r,
                amount: -((self.own.storage * 0.12) as i32).max(10),
            });
        }
    }

    /// Keeps caravans rolling between our towns and to friendly markets.
    pub(super) fn caravans(&mut self) {
        if !self.knows(Tech::Trade) || !self.mem.take(Chore::Caravan, self.now, 12 * SECOND) {
            return;
        }
        let stops: Vec<(BuildingId, Pos)> = (self.mine.iter())
            .filter(|b| {
                use BuildingKind::*;
                done(b) && matches!(b.kind, TownCenter | Market | Dock | TradingPost)
            })
            .map(|b| (b.id, center(b.kind, b.at)))
            .collect();
        let mut best: Option<(f32, BuildingId, BuildingId)> = None;
        let mut consider = |a: (BuildingId, Pos), b: (BuildingId, Pos), favour: f32| {
            let d = a.1.dist(b.1);
            if !(crate::trade::MIN_ROUTE..=95.0).contains(&d)
                || !self.mem.due(Chore::Route(a.0, b.0), self.now)
                || !self.walkable(a.1, b.1)
            {
                return;
            }
            // Gold per second, with some respect for the dangers of long roads.
            let used = self.own.routes.iter().filter(|r| r.to == b.0 || r.from == b.0).count() as f32;
            let v = crate::trade::leg_worth(d) * favour / (d / 2.4 + 3.0) / (1.0 + used * 0.25)
                * if d > 60.0 { 0.7 } else { 1.0 };
            if best.is_none_or(|x| v > x.0) {
                best = Some((v, a.0, b.0));
            }
        };
        for (i, a) in stops.iter().enumerate() {
            for b in &stops[i + 1..] {
                consider(*a, *b, 1.0);
            }
            for (id, p) in &self.mem.places {
                if let Some(c) = self.civ(p.owner)
                    && c.relation != Relation::War
                    && c.met
                {
                    consider(*a, (*id, center(p.kind, p.at)), if c.trade_pact { 2.0 } else { 1.35 });
                }
            }
        }
        let Some((_, from, to)) = best else { return };
        let idle = self
            .units
            .iter()
            .find(|u| u.kind == UnitKind::Caravan && u.activity == UnitActivity::Idle);
        if let Some(caravan) = idle.map(|u| u.id) {
            // Whether or not this works out, the next one tries another road.
            self.mem.pause(Chore::Route(from, to), self.now + 8 * MINUTE);
            self.out.push(Command::CreateRoute { caravan, from, to });
            return;
        }
        let have = self.units.iter().filter(|u| u.kind == UnitKind::Caravan).count();
        let queued = (self.mine.iter())
            .filter_map(|b| b.detail.as_ref())
            .any(|d| d.queue.contains(&UnitKind::Caravan));
        let want = (self.own.population as f32 / 32.0 * self.persona.trade).min(8.0);
        let school = self.mine.iter().find(|b| {
            done(b)
                && b.kind.def().trains.contains(&UnitKind::Caravan)
                && b.detail.as_ref().is_some_and(|d| d.queue.len() < 2)
        });
        if (have as f32) < want
            && !queued
            && !self.alarmed()
            && self.stock(R::Wood) > 110.0
            && self.stock(R::Gold) > 70.0
            && let Some(b) = school
        {
            self.out.push(Command::Train {
                building: b.id,
                unit: UnitKind::Caravan,
            });
            self.set_aside(UnitKind::Caravan.def().cost);
        }
    }

    // -- new towns --

    /// Trains settlers, leads them to a good place and founds towns.
    pub(super) fn settle(&mut self) {
        let settler = self
            .units
            .iter()
            .find(|u| u.kind == UnitKind::Settler)
            .map(|u| (u.id, u.pos, u.activity));
        if (self.mem.voyage.as_ref()).is_some_and(|v| v.purpose == sea::Purpose::Settle) {
            return;
        }
        let Some((id, pos, activity)) = settler else {
            self.mem.settling = None;
            self.call_settlers();
            return;
        };
        let cost = BuildingKind::TownCenter.def().cost;
        match self.mem.settling.filter(|s| s.0 == id) {
            Some((_, at, since)) if self.now < since + 4 * MINUTE => {
                if pos.tile() == at {
                    if cost.iter().all(|(r, n)| self.own.stock[r.index()] >= *n) {
                        self.out.push(Command::FoundTown { unit: id });
                        // If that is refused, look elsewhere soon.
                        if let Some(s) = &mut self.mem.settling {
                            s.2 = s.2.min(self.now.saturating_sub(4 * MINUTE - 5 * SECOND));
                        }
                        self.mem
                            .bad_sites
                            .push((BuildingKind::TownCenter, at, self.now + 10 * MINUTE));
                    }
                } else if activity == UnitActivity::Idle {
                    self.out.push(Command::Move {
                        units: vec![id],
                        to: at.center(),
                        attack: false,
                    });
                }
            }
            other => {
                if let Some((_, at, _)) = other {
                    self.mem
                        .bad_sites
                        .push((BuildingKind::TownCenter, at, self.now + 10 * MINUTE));
                }
                if !self.mem.take(Chore::Settle, self.now, 10 * SECOND) {
                    return;
                }
                // An island is worth the trouble if it beats what is left on the mainland.
                let full = self.towns.len() as f32 >= self.mainland_towns();
                let near = self.town_site(pos, false).filter(|_| !full);
                let isle = self.town_site(pos, true).filter(|_| self.has_transport());
                if isle.is_some() && near.is_none() && !self.waters_safe() {
                    return;
                }
                let isle = isle.filter(|_| self.waters_safe());
                if let Some((s, at)) = isle
                    && near.is_none_or(|n| s + 4.0 > n.0)
                    && self.set_sail(sea::Purpose::Settle, at, vec![id])
                {
                    return;
                }
                if let Some((_, at)) = near {
                    self.mem.settling = Some((id, at, self.now));
                    self.out.push(Command::Move {
                        units: vec![id],
                        to: at.center(),
                        attack: false,
                    });
                } else if self.home_dist(pos) < 9.0 {
                    // Nowhere to go after all.
                    self.out.push(Command::Disband { units: vec![id] });
                }
            }
        }
    }

    /// Goods to keep for a town that is about to be founded.
    pub(super) fn save_for_town(&mut self) {
        let coming = self.units.iter().any(|u| u.kind == UnitKind::Settler)
            || (self.mine.iter())
                .filter_map(|b| b.detail.as_ref())
                .any(|d| d.queue.contains(&UnitKind::Settler));
        if coming && !self.steward {
            self.set_aside(BuildingKind::TownCenter.def().cost);
        }
    }

    /// Towns this ruler is content with, islands aside.
    fn mainland_towns(&self) -> f32 {
        (3.4 * self.persona.spread).clamp(3.0, 5.0).round()
    }

    fn call_settlers(&mut self) {
        let pop = self.own.population as f32;
        let towns = self.towns.len() as f32;
        let hall = self
            .mine
            .iter()
            .find(|b| b.kind == BuildingKind::TownCenter && done(b))
            .map(|b| b.id);
        // Leave room in the world for those who come later. Islands are for whoever has the ships.
        let ready = self.mem.due(Chore::Settle, self.now) && self.has_transport() && self.waters_safe();
        let isle = ready.then(|| self.town_site(self.capital(), true)).flatten();
        let most = self.mainland_towns() + if isle.is_some() { 1.0 } else { 0.0 };
        let wanted = self.knows(Tech::Wayfinding)
            && towns < most
            && self.towns.iter().all(|t| t.done)
            && pop * self.persona.spread > 34.0 * towns
            && !self.alarmed()
            && !self.at_war()
            && self.own.happiness > 36.0
            && self.stock(R::Wood) > 260.0
            && self.stock(R::Stone) > 70.0
            && self.stock(R::Food) > 130.0 + pop
            && self.affords(UnitKind::Settler.def().cost);
        let training = (self.mine.iter())
            .filter_map(|b| b.detail.as_ref())
            .any(|d| d.queue.contains(&UnitKind::Settler));
        if !wanted || training || !self.mem.take(Chore::Settle, self.now, 45 * SECOND) {
            return;
        }
        if let Some(hall) = hall
            && (isle.is_some() || self.town_site(self.capital(), false).is_some())
        {
            self.set_aside(UnitKind::Settler.def().cost);
            self.out.push(Command::Train {
                building: hall,
                unit: UnitKind::Settler,
            });
        }
    }

    /// The most promising unclaimed place for a town hall that settlers at `from` could reach, on foot or `overseas`,
    /// with its score.
    fn town_site(&self, from: Pos, overseas: bool) -> Option<(f32, TilePos)> {
        let wanted = [Feature::StoneDeposit, Feature::OreDeposit, Feature::ClayDeposit];
        // What the realm still lacks is worth moving for.
        let missing: Vec<Feature> = wanted
            .into_iter()
            .filter(|f| !self.towns.iter().any(|t| self.features(t.center, 11.0, &[*f]) >= 3))
            .collect();
        let foreign: Vec<Pos> = (self.mem.places.values())
            .filter(|p| p.kind == BuildingKind::TownCenter)
            .map(|p| center(p.kind, p.at))
            .collect();
        let camps: Vec<Pos> = (self.sim.pois_for(self.me).iter())
            .filter(|p| p.kind == PoiKind::RaiderCamp && !p.spent)
            .map(|p| p.at.center())
            .collect();
        let mut best: Option<(f32, TilePos)> = None;
        for y in (4..self.h - 4).step_by(2) {
            for x in (4..self.w - 4).step_by(2) {
                let c = Pos::new(x as f32 + 0.5, y as f32 + 0.5);
                let home = self.home_dist(c);
                let reach = if overseas { 28.0..=120.0 } else { 28.0..=54.0 };
                if !reach.contains(&home) {
                    continue;
                }
                let there = TilePos::new(x as u16, y as u16);
                if self.sim.land.joined(from.tile(), there) == overseas {
                    continue;
                }
                let closest = |list: &[Pos]| list.iter().map(|p| p.dist(c)).fold(f32::MAX, f32::min);
                let rival = closest(&foreign);
                if rival < 30.0 || closest(&camps) < 13.0 {
                    continue;
                }
                let at = TilePos::new(x as u16, y as u16);
                if self
                    .mem
                    .bad_sites
                    .iter()
                    .any(|b| b.0 == BuildingKind::TownCenter && b.1.center().dist(c) < 5.0)
                {
                    continue;
                }
                let free = |x: i32, y: i32| {
                    self.tile(x, y).is_some_and(|t| {
                        t.owner.is_none_or(|o| o == self.me)
                            && t.terrain.buildable()
                            && t.feature.clearable()
                            && !t.road
                    })
                };
                if !(-2..=2).all(|dy| (-2..=2).all(|dx| free(x + dx, y + dy))) {
                    continue;
                }
                let (mut land, mut trees) = (0.0, 0.0f32);
                let mut found = [0.0f32; 3];
                for dy in -9..=9i32 {
                    for dx in -9..=9i32 {
                        if dx * dx + dy * dy > 81 {
                            continue;
                        }
                        let Some(t) = self.tile(x + dx, y + dy) else { continue };
                        if t.owner.is_none_or(|o| o == self.me) && t.terrain.buildable() {
                            land += 0.35 + t.terrain.fertility().min(1.2);
                        }
                        trees += f32::from(u8::from(t.feature.is_tree()));
                        for (n, f) in found.iter_mut().zip(wanted) {
                            *n += f32::from(u8::from(t.feature == f));
                        }
                    }
                }
                let far = if overseas {
                    home * 0.05
                } else {
                    (home - 32.0).abs() * 0.35 + from.dist(c) * 0.08
                };
                let mut s = land / 12.0 + trees.min(40.0) / 8.0 - far;
                for (n, f) in found.iter().zip(wanted) {
                    let need = if missing.contains(&f) { 5.0 } else { 1.0 };
                    s += (n.min(4.0) / 4.0) * need;
                }
                s -= (38.0 - rival).max(0.0) * 0.4;
                if land > if overseas { 80.0 } else { 110.0 } && best.is_none_or(|b| s > b.0) {
                    best = Some((s, at));
                }
            }
        }
        best
    }
}
