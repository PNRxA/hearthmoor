//! The economy: what to build next, and what it takes to afford it.

use super::*;
use BuildingKind as B;
use Resource as R;

/// Food eaten per citizen per minute, and scraped together by an idle one.
const APPETITE: f32 = crate::economy::FOOD_PER_CITIZEN;
const FORAGED: f32 = crate::economy::IDLE_FOOD;
/// A farm's yearly average compared with spring.
const FARM_YEAR: f32 = 0.98;

/// Something worth building, and how much it matters. Above 90 is an emergency.
pub(super) type Wish = (f32, BuildingKind);

/// Units of `r` made per minute by a fully staffed workplace of average quality.
fn output(kind: BuildingKind, r: Resource) -> f32 {
    kind.def().recipe.map_or(0.0, |rec| {
        let made: f32 = rec.outputs.iter().filter(|o| o.0 == r).map(|o| o.1).sum();
        made * 60.0 / rec.secs
    })
}

fn intake(kind: BuildingKind, r: Resource) -> f32 {
    kind.def().recipe.map_or(0.0, |rec| {
        let used: f32 = rec.inputs.iter().filter(|o| o.0 == r).map(|o| o.1).sum();
        used * 60.0 / rec.secs
    })
}

impl Mind<'_> {
    /// What our workplaces would make per minute if fully staffed, over the whole year, unfinished ones included.
    fn capacity(&self, r: Resource) -> f32 {
        self.mine
            .iter()
            .map(|b| {
                let made = output(b.kind, r);
                if made == 0.0 {
                    return 0.0;
                }
                let year = if matches!(b.kind.def().site, Site::Fertile) {
                    FARM_YEAR
                } else {
                    1.0
                };
                made * self.quality(b.kind, b.at) * year * 1.05
            })
            .sum()
    }

    /// What our workshops want per minute.
    fn appetite(&self, r: Resource) -> f32 {
        self.mine.iter().map(|b| intake(b.kind, r)).sum()
    }

    pub(super) fn build(&mut self) {
        let pop = self.own.population as f32;
        let sites = self
            .mine
            .iter()
            .filter(|b| !done(b) && !matches!(b.kind, B::Wall | B::Gate) && !b.kind.is_wonder())
            .count();
        let crowded = sites >= (2.0 + pop / 14.0).min(if self.steward { 2.0 } else { 7.0 }) as usize;
        let mut wishes = if self.steward { self.duties() } else { self.wishes() };
        wishes.retain(|(_, k)| {
            let def = k.def();
            def.tech.is_none_or(|t| self.knows(t))
                && !self.sim.sworn_off(self.me, *k)
                && (def.limit == 0 || self.count(*k) < def.limit as usize)
                && self.mem.due(Chore::Site(*k), self.now)
        });
        wishes.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut waiting = None;
        let mut saving = 0;
        let mut orders = 0;
        for (weight, kind) in wishes {
            if orders >= 2 || saving >= 3 || crowded && weight < 90.0 {
                break;
            }
            let cost = kind.def().cost;
            if let Some(r) = self.lacks(cost) {
                // Save up: whatever is less urgent may only use what this leaves over.
                self.set_aside(cost);
                saving += 1;
                waiting = waiting.or(Some(r));
                continue;
            }
            match self.find_site(kind) {
                Some((at, _)) => {
                    self.order(kind, at);
                    orders += 1;
                }
                None => self.mem.pause(Chore::Site(kind), self.now + MINUTE),
            }
        }
        self.mem.waiting = match (self.mem.waiting, waiting) {
            (Some((old, since)), Some(r)) if old == r => Some((old, since)),
            (_, r) => r.map(|r| (r, self.now)),
        };
    }

    pub(super) fn order(&mut self, kind: BuildingKind, at: TilePos) {
        self.set_aside(kind.def().cost);
        for (x, y) in square(kind, at) {
            if x < self.w && y < self.h {
                self.taken[(y * self.w + x) as usize] = true;
            }
        }
        self.mem.ordered.push((kind, at));
        self.out.push(Command::Build { kind, at });
    }

    /// The bare minimum a steward sees to.
    fn duties(&self) -> Vec<Wish> {
        let mut out = Vec::new();
        self.food_wish(&mut out);
        let pop = self.own.population;
        // No beds for people there would be no work for.
        let posts: u32 = self.mine.iter().map(|b| b.kind.def().workers).sum();
        let work = posts as f32 * 1.2 + 14.0;
        if pop >= self.beds() && (pop as f32) < work && self.stock(R::Food) > pop as f32 * APPETITE {
            out.push((80.0, B::House));
        }
        if self.unserved(Service::Water) >= 4 {
            out.push((60.0, B::Well));
        }
        if self.unserved(Service::Faith) >= 4 {
            out.push((58.0, B::Shrine));
        }
        // Replace what raids may have cost us.
        for (weight, kind) in [(70.0, B::LumberCamp), (56.0, B::Quarry)] {
            if self.count(kind) == 0 {
                out.push((weight, kind));
            }
        }
        if self.mem.menace > 1.5 && self.count(B::Watchtower) < 2 + self.towns.len() * 2 && self.all_done(B::Watchtower)
        {
            out.push((62.0, B::Watchtower));
        }
        if self.mem.menace > 1.5 && self.count(B::Barracks) == 0 {
            out.push((54.0, B::Barracks));
        }
        if self.stores_full() && self.count(B::Storehouse) < 3 {
            out.push((50.0, B::Storehouse));
        }
        out
    }

    /// Room for citizens, homes under construction included.
    fn beds(&self) -> u32 {
        let coming = self.mine.iter().filter(|b| b.kind == B::House && !done(b)).count() as u32;
        self.own.housing + coming * HOUSE_TIERS[0].capacity
    }

    fn stores_full(&self) -> bool {
        [R::Food, R::Wood, R::Stone, R::Planks, R::Bricks]
            .iter()
            .filter(|r| self.stock(**r) >= self.own.storage * 0.9)
            .count()
            >= 2
    }

    fn food_wish(&self, out: &mut Vec<Wish>) {
        let pop = self.own.population as f32;
        // Plan for the people who will soon be here, not only for those who are.
        let mouths = pop.max((self.beds() as f32).min(pop + 12.0));
        let need = mouths * APPETITE * 1.15 + self.appetite(R::Food);
        // Idle hands forage a little.
        let idle = self
            .own
            .population
            .saturating_sub(self.own.employed + self.own.builders)
            .min(10) as f32;
        let have = self.capacity(R::Food) + self.netted() + idle * FORAGED * 0.6;
        let short = self.stock(R::Food) < pop * 3.0 && self.rate(R::Food) < 0.0;
        if have >= need && !(short && have < need * 1.35) {
            return;
        }
        let kinds = [B::Farm, B::Fishery, B::Forager, B::HuntingLodge];
        let best = kinds
            .into_iter()
            .filter(|k| k.def().tech.is_none_or(|t| self.knows(t)) && !self.sim.sworn_off(self.me, *k))
            .filter(|k| !k.is_wild() || self.sim.wildness().is_some())
            .filter(|k| self.mem.due(Chore::Site(*k), self.now))
            .filter_map(|k| {
                let (at, _) = self.find_site(k)?;
                let year = if k == B::Farm { FARM_YEAR } else { 1.0 };
                let food = output(k, R::Food) * self.quality(k, at) * year;
                // A lodge with nothing in sight to hunt brings home mushrooms.
                let food = match k {
                    B::HuntingLodge if self.count(k) > 0 => 0.0,
                    B::HuntingLodge => food * self.sim.game_near(center(k, at)),
                    _ => food,
                };
                // A varied table keeps people happy and carries them through winter.
                let variety = if self.count(k) == 0 { 1.35 } else { 1.0 };
                Some((k, food * variety / (k.def().workers as f32 + 0.6)))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((k, _)) = best {
            out.push((if short { 99.0 } else { 74.0 }, k));
        }
    }

    /// Everything that would do the realm good right now.
    fn wishes(&self) -> Vec<Wish> {
        let mut out: Vec<Wish> = Vec::new();
        let p = self.persona;
        let pop = self.own.population as f32;
        let gold = self.stock(R::Gold);
        let income = self.rate(R::Gold);
        // Can we carry more upkeep?
        let solvent = income > 1.0 || gold > 120.0 && income > -4.0 || gold > 400.0;
        // Posts including those still being built, against hands to fill them.
        let posts: u32 = self.mine.iter().map(|b| b.kind.def().workers).sum();
        let free = pop - posts as f32;
        let staffed = |k: BuildingKind| free + pop * 0.08 >= k.def().workers as f32;
        let level = |r: Resource| self.stock(r) / self.own.storage.max(1.0);
        let n = |k: BuildingKind| self.count(k);

        self.food_wish(&mut out);
        let fed = self.stock(R::Food) > pop * 1.0 || self.rate(R::Food) >= 0.0;
        let room = self.beds() as f32 - pop;
        // Grow with the work there is; idle crowds only eat.
        let work = posts as f32 * 1.2 + self.own.builders as f32 + 14.0;
        if room < 3.0 + pop * 0.14 && pop < work && fed && self.own.happiness > 24.0 {
            out.push((if room <= 1.0 { 88.0 } else { 76.0 }, B::House));
        }

        // Raw materials: enough for the workshops and for building at our pace.
        let raw = |out: &mut Vec<Wish>, kind: BuildingKind, r: Resource, need: f32, first: f32, more: f32| {
            let have = self.capacity(r);
            if n(kind) == 0 {
                out.push((first, kind));
            } else if have < need && level(r) < 0.6 && staffed(kind)
                || have < need * 1.5 && level(r) < 0.08 && free > 0.0
            {
                out.push((more, kind));
            }
        };
        let wood = 26.0 + pop * 0.30 + self.appetite(R::Wood) * 0.8;
        raw(&mut out, B::LumberCamp, R::Wood, wood, 96.0, 67.0);
        if pop >= 9.0 {
            raw(&mut out, B::Quarry, R::Stone, 12.0 + pop * 0.22, 72.0, 54.0);
        }
        if self.knows(Tech::Kilns) && pop > 25.0 {
            raw(
                &mut out,
                B::ClayPit,
                R::Clay,
                self.appetite(R::Clay).max(18.0) * 0.9,
                57.0,
                47.0,
            );
        }
        if self.knows(Tech::BronzeWorking) && pop > 25.0 {
            raw(
                &mut out,
                B::Mine,
                R::Ore,
                self.appetite(R::Ore).max(16.0) * 0.9,
                53.0,
                46.0,
            );
        }
        if self.knows(Tech::Weaving) && pop > 30.0 {
            raw(
                &mut out,
                B::Pasture,
                R::Fiber,
                self.appetite(R::Fiber).max(12.0) * 0.9,
                50.0,
                43.0,
            );
        }

        // Workshops: a first one of each soon, more as the realm grows and stocks stay low.
        let shop = |out: &mut Vec<Wish>, kind: BuildingKind, r: Resource, min: f32, per: f32, first: f32| {
            let have = n(kind) as f32;
            if pop < min || !solvent && have > 0.0 {
                return;
            }
            if have == 0.0 {
                out.push((first, kind));
            } else if pop > min + have * per && level(r) < 0.25 && staffed(kind) {
                out.push((first - 14.0, kind));
            }
        };
        shop(&mut out, B::Sawmill, R::Planks, 14.0, 55.0, 66.0);
        if n(B::ClayPit) > 0 {
            shop(&mut out, B::Brickworks, R::Bricks, 25.0, 65.0, 56.0);
        }
        if n(B::Mine) > 0 {
            shop(&mut out, B::Smelter, R::Metal, 25.0, 60.0, 52.0);
        }
        if n(B::Smelter) > 0 {
            shop(&mut out, B::Toolsmith, R::Tools, 25.0, 130.0, 55.0);
            shop(&mut out, B::Mint, R::Gold, 60.0, 60.0, 58.0);
            shop(&mut out, B::Armory, R::Weapons, 60.0, 200.0, 36.0 + 8.0 * p.war);
        }
        if n(B::Pasture) > 0 {
            shop(&mut out, B::Weaver, R::Cloth, 30.0, 70.0, 49.0);
        }
        if n(B::Tavern) > 0 && self.rate(R::Food) > -10.0 {
            shop(&mut out, B::Brewery, R::Ale, 35.0, 90.0, 46.0);
        }

        // Services: whatever keeps homes from growing.
        let serve = |out: &mut Vec<Wish>, kind: BuildingKind, s: Service, min: usize, weight: f32| {
            let lacking = self.unserved(s);
            if lacking >= min && (solvent || kind.def().upkeep == 0.0 || n(kind) == 0) && self.all_done(kind) {
                out.push((weight + (lacking as f32 * 0.4).min(6.0), kind));
            }
        };
        let many = |k: usize| k.max(n(B::House) / 6);
        serve(&mut out, B::Well, Service::Water, 3, 62.0);
        serve(&mut out, B::Shrine, Service::Faith, 3, 61.0);
        serve(&mut out, B::Market, Service::Trade, many(4), 59.0);
        serve(&mut out, B::Tavern, Service::Leisure, many(4), 58.0);
        serve(&mut out, B::Library, Service::Learning, many(6), 50.0);
        serve(&mut out, B::Healer, Service::Health, many(5), 48.0);
        if gold > 50.0 && pop > 25.0 {
            serve(&mut out, B::Garden, Service::Beauty, 3, 36.0 + 5.0 * p.build);
            // A little green between the houses, for its own sake.
            if gold > 200.0 && n(B::Garden) as f32 + 1.0 < n(B::House) as f32 * 0.4 * p.build {
                out.push((27.0 + 4.0 * p.build, B::Garden));
            }
        }

        // Knowledge drives everything else.
        let libraries = n(B::Library) as f32;
        if libraries == 0.0 {
            out.push((71.0, B::Library));
        } else if solvent && libraries < (pop / 45.0 * p.science).max((pop / 25.0).min(2.0)) && staffed(B::Library) {
            out.push((51.0 + 4.0 * p.science, B::Library));
        }
        if solvent && (n(B::University) as f32) < pop / 110.0 * p.science {
            out.push((60.0, B::University));
        }

        // Coin.
        let poor = income < 6.0 + pop * 0.06;
        if n(B::Market) == 0 {
            out.push((60.0, B::Market));
        } else if poor && staffed(B::Market) && (n(B::Market) as f32) < 1.0 + pop / 45.0 * p.trade {
            out.push((53.0, B::Market));
        }
        if staffed(B::Dock) && (n(B::Dock) as f32) < pop / 40.0 * p.trade {
            out.push((52.0, B::Dock));
        }
        if n(B::Shipyard) == 0 && pop > 38.0 && solvent {
            out.push((49.0 + 3.0 * p.trade, B::Shipyard));
        }
        if self.own.routes.len() >= 2 && (n(B::TradingPost) as f32) < self.towns.len() as f32 * p.trade - 0.4 {
            out.push((34.0, B::TradingPost));
        }

        // Storage.
        let wants = 380.0 + pop * 5.0;
        let enough = n(B::Storehouse) >= 2 + self.towns.len();
        if !enough && (self.stores_full() || self.own.storage < wants) {
            out.push((if self.stores_full() { 63.0 } else { 45.0 }, B::Storehouse));
        }

        // Finer things.
        if n(B::Farm) >= 2 && n(B::Windmill) * 4 < n(B::Farm) && solvent {
            out.push((54.0, B::Windmill));
        }
        if solvent {
            if (n(B::Monument) as f32) < pop / 45.0 * p.build {
                out.push((44.0, B::Monument));
            }
            if (n(B::Temple) as f32) < pop / 90.0 {
                out.push((43.0, B::Temple));
            }
            if (n(B::Theatre) as f32) < pop / 100.0 {
                out.push((42.0, B::Theatre));
            }
            if (n(B::Bathhouse) as f32) < pop / 80.0 {
                out.push((41.0, B::Bathhouse));
            }
            self.added_wishes(&mut out);
            self.wild_wishes(&mut out);
            self.military_wishes(&mut out);
            self.wonder_wish(&mut out);
        }
        out
    }

    /// What mods have added, as often as they ask for it.
    fn added_wishes(&self, out: &mut Vec<Wish>) {
        for k in B::in_play().filter(|k| k.wanted() > 0) {
            if (self.count(k) as u32) < self.own.population / k.wanted() && self.all_done(k) {
                out.push((44.0, k));
            }
        }
    }

    /// No unfinished building of this kind, whose effect we should wait for.
    pub(super) fn all_done(&self, kind: BuildingKind) -> bool {
        self.count(kind) == self.count_done(kind)
    }

    fn military_wishes(&self, out: &mut Vec<Wish>) {
        let pop = self.own.population as f32;
        let p = self.persona;
        let urgent = if self.alarmed() || self.at_war() { 22.0 } else { 0.0 };
        let n = |k: BuildingKind| self.count(k);
        if pop > 28.0 && n(B::Barracks) == 0 {
            out.push((42.0 + 6.0 * p.war + urgent, B::Barracks));
        }
        if pop > 32.0 && n(B::ArcheryRange) == 0 {
            out.push((38.0 + 6.0 * p.war + urgent, B::ArcheryRange));
        }
        if pop > 70.0 && n(B::Stable) == 0 {
            out.push((28.0 + 8.0 * p.war, B::Stable));
        }
        if pop > 80.0 && n(B::SiegeWorkshop) == 0 && p.war > 0.9 {
            out.push((22.0 + 9.0 * p.war, B::SiegeWorkshop));
        }
        let towers = (pop / 45.0).min(self.towns.len() as f32 * 3.0) * if urgent > 0.0 { 1.6 } else { 1.0 };
        if pop > 22.0 && (n(B::Watchtower) as f32) < towers && self.all_done(B::Watchtower) {
            out.push((40.0 + urgent, B::Watchtower));
        }
    }

    /// One wonder at a time, once the realm can carry it.
    fn wonder_wish(&self, out: &mut Vec<Wish>) {
        let pop = self.own.population as f32;
        if pop < 90.0 || self.at_war() || self.mine.iter().any(|b| b.kind.is_wonder() && !done(b)) {
            return;
        }
        let gone = |k: BuildingKind| self.civs.iter().any(|c| c.wonders.contains(&k));
        let next = B::ALL
            .iter()
            .copied()
            .filter(|k| k.is_wonder() && k.def().tech.is_some_and(|t| self.knows(t)) && !gone(*k))
            .filter(|k| self.mem.due(Chore::Site(*k), self.now))
            .max_by_key(|k| (*k == B::WorldTree, (chance(self.me, k.index() as u64) * 1000.0) as i32));
        let Some(k) = next else { return };
        let largest = k
            .def()
            .cost
            .iter()
            .filter(|c| c.0 != R::Gold)
            .map(|c| c.1)
            .fold(0.0, f32::max);
        if largest > self.own.storage * 0.95 {
            out.push((47.0, B::Storehouse));
            return;
        }
        // Start saving in earnest once most of it is there; before that it would only starve the rest.
        let have: f32 = k
            .def()
            .cost
            .iter()
            .map(|(r, a)| (self.stock(*r) / a).min(1.0))
            .sum::<f32>()
            / k.def().cost.len() as f32;
        out.push((
            if have > 0.75 {
                64.0
            } else {
                24.0 + 6.0 * self.persona.build
            },
            k,
        ));
    }
}
