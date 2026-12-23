//! One second in the life of a realm: staffing, building work, production, households, mood and growth.

use crate::folk::Fate;
use crate::mods::{Mods, TempKind, mult, wonder_effects};
use crate::*;
use hm_words::{known, say};

/// Food eaten by one citizen per minute.
pub(crate) const FOOD_PER_CITIZEN: f32 = 3.0;
/// What an idle citizen scrapes together per minute, for the first `IDLE_FORAGERS` of them.
pub(crate) const IDLE_FOOD: f32 = 2.4;
const IDLE_FORAGERS: u32 = 10;
/// Citizens a town hall shelters.
const TOWN_CAPACITY: f32 = 10.0;
const TOOL_BONUS: f32 = 1.2;
/// Tools worn out per worker per minute.
const TOOL_WEAR: f32 = 0.015;
const ROAD_BONUS: f32 = 1.1;
const MILL_BONUS: f32 = 1.33;
/// Share of the people who may be between jobs without anyone minding.
const IDLE_POOL: f32 = 0.25;
/// Each further market, dock or mint earns this much less than the one before.
const COIN_FALLOFF: f32 = 0.8;
/// Ale poured per tavern per minute.
const TAVERN_ALE: f32 = 0.8;
const KNOWLEDGE_PER_CITIZEN: f32 = 0.045;
/// Each further place of learning of the same kind adds this much less than the one before.
const LEARNING_FALLOFF: f32 = 0.6;
const MIN: f32 = 60.0;
/// What living in a place where everyone knows everyone is worth, and the size at which that is over.
const CLOSE_KNIT: f32 = 12.0;
const STRANGERS: f32 = 90.0;

pub(crate) fn service_bit(s: Service) -> u8 {
    1 << s.index()
}

pub(crate) fn makes_food(k: BuildingKind) -> bool {
    k.def()
        .recipe
        .is_some_and(|r| r.outputs.iter().any(|(r, _)| *r == Resource::Food))
}

/// Order in which automatic staffing fills workplaces of equal priority.
fn staffing_rank(k: BuildingKind) -> u8 {
    use BuildingKind::*;
    match k {
        Forager | HuntingLodge | Fishery | Farm => 0,
        LumberCamp | ForesterLodge => 1,
        Quarry | Windmill | Sawmill => 2,
        Library | Healer | Tavern | Temple | Bathhouse | TradingPost => 3,
        Market | Toolsmith | Pasture | ClayPit | Mine => 4,
        _ => 5,
    }
}

/// What keeps a workplace from working, if anything.
fn stall_of(civ: &Civ, b: &Building) -> Option<Stall> {
    let r = b.def().recipe?;
    // Once full, wait for a little room instead of flickering.
    let cap = civ.storage
        * if matches!(b.stall, Some(Stall::Full(_))) {
            0.97
        } else {
            0.999
        };
    if r.outputs
        .iter()
        .all(|(o, _)| *o != Resource::Gold && civ.has(*o) >= cap)
    {
        return Some(Stall::Full(r.outputs[0].0));
    }
    if !b.started {
        return civ.lacks(r.inputs).map(Stall::Input);
    }
    None
}

impl Sim {
    /// Advances realm `c` by one second.
    pub(crate) fn economy(&mut self, c: usize) {
        let civ = CivId(c as u16);
        self.refresh_mods(c);
        // Positions stay valid until `settle` below, which is the only step that adds or removes buildings.
        let mine: Vec<usize> = (0..self.buildings.len())
            .filter(|&i| self.buildings[i].owner == civ)
            .collect();
        let m = &mut self.civs[c];
        m.rates = Stock::default();
        m.storage = (mine.iter().map(|&i| &self.buildings[i]))
            .filter(|b| b.done)
            .map(|b| b.def().storage + b.grandeur() * HALL_STORAGE)
            .sum::<f32>()
            * mult(m.mods.storage);

        self.assign_people(c, &mine);
        let finished = self.building_work(c, &mine);
        self.produce(c, &mine);
        self.households(c, &mine);
        self.pay_upkeep(c, &mine);
        self.read_letters(c);
        self.feed(c);
        self.mood(c, &mine);
        self.grow(c, self.town_count(&mine));
        self.research_step(c);
        self.train_step(&mine);
        let burnt = self.burn(&mine);

        self.civs[c].settle_flows();

        // From here on indices are stale.
        for id in finished {
            self.finish(id, false);
        }
        for id in burnt {
            self.destroy(id, None);
        }
        if self.civs[c].fallen {
            return;
        }
        self.dilemma_step(c);
        self.goals_step(c);
        self.life_step(c);
        if (self.tick / ECON_TICKS + c as u64).is_multiple_of(5) {
            self.update_score(c);
        }
    }

    /// Once a second, whatever the pace of the world.
    pub(crate) fn shield_step(&mut self, c: usize) {
        if self.civs[c].fallen {
            return;
        }
        let shield = self.civs[c].protected_until;
        if shield > 0 && shield <= self.tick && shield + ECON_TICKS > self.tick {
            self.tell(
                CivId(c as u16),
                NoticeKind::Warning,
                say!("Your newcomer's protection has ended. Raiders and rivals may now come for you."),
                None,
            );
        }
    }

    pub(crate) fn refresh_mods(&mut self, c: usize) {
        let now = self.tick;
        let civ = &mut self.civs[c];
        let before = civ.temps.len();
        civ.temps.retain(|t| t.until > now);
        if !civ.mods_dirty && civ.temps.len() == before {
            return;
        }
        let mut m = Mods::default();
        m.add_all(civ.culture_kind.def().effects);
        for t in civ.known() {
            m.add_all(t.def().effects);
        }
        for p in civ.policies.iter().flatten() {
            m.add_all(p.def().effects);
        }
        for t in &civ.temps {
            m.add_all(t.kind.effects());
            m.output += t.kind.output();
        }
        civ.all_seeing = false;
        for b in self.buildings.iter() {
            if b.owner == civ.id && b.done {
                m.add_all(wonder_effects(b.kind));
                civ.all_seeing |= b.kind == BuildingKind::SkyObservatory;
            }
        }
        self.life_mods(c, &mut m);
        for e in self.nature_mods(c) {
            m.add(e);
        }
        for e in self.hero_mods(c) {
            m.add(e);
        }
        let civ = &mut self.civs[c];
        civ.mods = m;
        civ.mods_dirty = false;
    }

    /// Decides who works where and who builds.
    fn assign_people(&mut self, c: usize, mine: &[usize]) {
        let civ = &mut self.civs[c];
        let hungry = civ.has(Resource::Food) < civ.pop as f32 * FOOD_PER_CITIZEN;
        let mut left = civ.pop;
        let mut jobs = 0;
        // (level, rank, index, wanted)
        let mut posts: Vec<(u8, u8, usize, u8)> = Vec::new();
        let mut site_room = 0;
        let mut sites = 0;
        for &i in mine {
            let b = &mut self.buildings[i];
            b.workers = 0;
            b.builders = 0;
            if !b.done && !b.paused || b.repairing {
                sites += 1;
                site_room += builder_room(b);
            }
            let max = b.def().workers as u8;
            if max == 0 || !b.done {
                continue;
            }
            if b.active() {
                jobs += u32::from(max);
                b.stall = stall_of(civ, b);
                let want = match b.wanted {
                    Some(w) => w.min(max),
                    None if b.stall.is_some() => 0,
                    None => max,
                };
                if want > 0 {
                    let urgent = hungry && makes_food(b.kind);
                    let level = if urgent { 3 } else { b.priority.min(2) };
                    let rank = if b.wanted.is_some() {
                        0
                    } else {
                        1 + staffing_rank(b.kind)
                    };
                    posts.push((level, rank, i, want));
                }
            }
        }
        posts.sort_by_key(|&(level, rank, i, _)| (std::cmp::Reverse(level), rank, i));
        let reserve = (sites * 2).min((civ.pop / 5).max(1)).min(site_room);
        let split = posts.iter().position(|p| p.0 < 2).unwrap_or(posts.len());
        let (first, rest) = posts.split_at(split);
        self.fill_posts(first, &mut left);
        let mut builders = reserve.min(left);
        left -= builders;
        let civ = CivId(c as u16);
        // Ordinary and low priority are separate levels.
        let low = rest.iter().position(|p| p.0 == 0).unwrap_or(rest.len());
        self.fill_posts(&rest[..low], &mut left);
        self.fill_posts(&rest[low..], &mut left);
        let extra = left.min(site_room - builders);
        builders += extra;

        let mut order: Vec<usize> = (mine.iter().copied())
            .filter(|&i| {
                let b = &self.buildings[i];
                !b.done && !b.paused || b.repairing
            })
            .collect();
        order.sort_by_key(|&i| {
            let b = &self.buildings[i];
            (std::cmp::Reverse(b.priority), b.kind.is_wonder(), !b.repairing, i)
        });
        let mut hands = builders;
        for i in order {
            let b = &mut self.buildings[i];
            let n = builder_room(b).min(hands);
            b.builders = n as u8;
            hands -= n;
        }
        let me = &mut self.civs[usize::from(civ.0)];
        me.jobs = jobs;
        me.builders = builders;
        me.employed = mine.iter().map(|&i| u32::from(self.buildings[i].workers)).sum();
    }

    /// Staffs one priority level: everyone gets half a crew before anyone gets a full one.
    fn fill_posts(&mut self, posts: &[(u8, u8, usize, u8)], left: &mut u32) {
        for half in [true, false] {
            for &(_, rank, i, want) in posts {
                let b = &mut self.buildings[i];
                let goal = if half && rank > 0 { want.div_ceil(2) } else { want };
                let add = u32::from(goal.saturating_sub(b.workers)).min(*left);
                b.workers += add as u8;
                *left -= add;
            }
        }
    }

    /// Construction and repairs. Returns sites that were completed.
    fn building_work(&mut self, c: usize, mine: &[usize]) -> Vec<BuildingId> {
        let speed = mult(self.civs[c].mods.build);
        let mut finished = Vec::new();
        for &i in mine {
            let b = &mut self.buildings[i];
            if b.repairing && b.done {
                b.burning = 0;
                b.hp += (0.01 + 0.02 * f32::from(b.builders).sqrt()) * speed;
                if b.hp >= 1.0 {
                    b.hp = 1.0;
                    b.repairing = false;
                }
            } else if !b.done && !b.paused {
                // Settlers raise their own town hall.
                let hands = f32::from(b.builders) + if b.is_town() { 3.0 } else { 0.0 };
                let step = hands.powf(0.7) * speed / b.def().build_secs;
                b.built += step;
                b.hp = (b.hp + step * 0.9).min(1.0);
                if b.built >= 1.0 {
                    finished.push(b.id);
                }
            }
        }
        finished
    }

    fn produce(&mut self, c: usize, mine: &[usize]) {
        let season = self.season();
        let mills: Vec<Pos> = (mine.iter().map(|&i| &self.buildings[i]))
            .filter(|b| b.kind == BuildingKind::Windmill && b.operating())
            .map(Building::center)
            .collect();
        let sky: Vec<f32> = mine
            .iter()
            .map(|&i| {
                let b = &self.buildings[i];
                let game = if b.kind == BuildingKind::HuntingLodge {
                    self.game_near(b.center())
                } else {
                    1.0
                };
                self.weather_output(b.kind) * game
            })
            .collect();
        let civ = &mut self.civs[c];
        let spirit = productivity(civ.happiness, civ.health);
        let tools = civ.has(Resource::Tools) >= 1.0;
        let gold_mult = mult(civ.mods.gold);
        let mut crew = 0;
        let mut repeats: [f32; BuildingKind::COUNT] = [1.0; BuildingKind::COUNT];
        let mut knowledge = 0.0;
        let mut culture = 0.0;
        let mut town_culture: Vec<(BuildingId, f32)> = Vec::new();
        // Rounds finished by those who take something out of the woods.
        let mut harvests: Vec<BuildingId> = Vec::new();
        for (&i, sky) in mine.iter().zip(sky) {
            let b = &mut self.buildings[i];
            if !b.done {
                continue;
            }
            let def = b.def();
            let farm = b.kind == BuildingKind::Farm;
            b.milled = farm
                && mills
                    .iter()
                    .any(|m| m.dist(b.center()) <= BuildingKind::Windmill.def().radius);
            let town = civ.local_mods(b.town);
            let gold_mult = gold_mult * mult(town.gold);
            let mut eff = b.site * b.strain * sky * civ.mods.output_for(b.kind) * town.output_for(b.kind) * spirit;
            if matches!(def.site, Site::Fertile) {
                eff *= season.farm_mult();
            }
            if b.milled {
                eff *= MILL_BONUS;
            }
            if def.workers > 0 {
                eff *= if tools { TOOL_BONUS } else { 1.0 };
                eff *= if b.connected { ROAD_BONUS } else { 1.0 };
                crew += u32::from(b.workers);
            }
            if def.recipe.is_some_and(|r| r.outputs[0].0 == Resource::Gold) {
                let share = &mut repeats[b.kind.index()];
                eff *= *share;
                *share *= COIN_FALLOFF;
            }
            b.efficiency = eff;
            if !b.operating() {
                continue;
            }
            let staff = b.staffing();
            // Scholars feel the mood of the realm, but tools do not help them think.
            if def.knowledge > 0.0 {
                let share = &mut repeats[b.kind.index()];
                b.efficiency = *share * spirit;
                knowledge += def.knowledge * staff * b.efficiency * mult(town.knowledge);
                *share *= LEARNING_FALLOFF;
            }
            let art = (def.culture + b.grandeur() * HALL_CULTURE) * staff * mult(civ.mods.culture) * mult(town.culture);
            culture += art;
            town_culture.push((b.town, art));

            let Some(r) = def.recipe else { continue };
            b.stall = stall_of(civ, b);
            if b.stall.is_some() {
                continue;
            }
            if !b.started {
                for (r, a) in r.inputs {
                    civ.take(*r, *a);
                }
                b.started = true;
            }
            let speed = staff * eff;
            b.progress += speed / r.secs;
            let per_min = speed * MIN / r.secs;
            let side = side_product(b);
            for (res, a) in r.outputs.iter().chain(&side) {
                let a = if *res == Resource::Gold { a * gold_mult } else { *a };
                civ.rates[res.index()] += a * per_min;
            }
            for (res, a) in r.inputs {
                civ.rates[res.index()] -= a * per_min;
            }
            if b.progress >= 1.0 {
                b.progress = (b.progress - 1.0).min(0.99);
                b.started = false;
                if matches!(b.kind, BuildingKind::LumberCamp | BuildingKind::HuntingLodge) {
                    harvests.push(b.id);
                }
                self.folk.made(c, r.outputs);
                for (res, a) in r.outputs.iter().chain(&side) {
                    let a = if *res == Resource::Gold { a * gold_mult } else { *a };
                    civ.gain(*res, a);
                }
            }
        }
        if tools {
            let wear = crew as f32 * TOOL_WEAR;
            civ.take(Resource::Tools, wear / MIN);
            civ.rates[Resource::Tools.index()] -= wear;
        }
        civ.knowledge_rate = (knowledge + civ.pop as f32 * KNOWLEDGE_PER_CITIZEN * spirit) * mult(civ.mods.knowledge);
        civ.culture_rate = culture;
        civ.culture += culture / MIN;
        for (id, art) in town_culture {
            if let Some(t) = self.buildings.get_mut(id.0) {
                t.culture += art / MIN;
            }
        }
        for id in harvests {
            self.harvested(id);
        }
        // Idle hands forage, and gather firewood when there is none at all, so no realm is ever stuck for good.
        let civ = &mut self.civs[c];
        let idle = civ.pop.saturating_sub(civ.employed + civ.builders).min(IDLE_FORAGERS) as f32;
        civ.gain(Resource::Food, idle * IDLE_FOOD / MIN);
        civ.rates[Resource::Food.index()] += idle * IDLE_FOOD;
        if civ.has(Resource::Wood) < 45.0 {
            let wood = (idle * 0.8).max(1.0);
            civ.gain(Resource::Wood, wood / MIN);
            civ.rates[Resource::Wood.index()] += wood;
        }
    }

    /// Services, house tiers, household goods and taxes.
    fn households(&mut self, c: usize, mine: &[usize]) {
        let services: Vec<(u8, Pos, f32)> = (mine.iter().map(|&i| &self.buildings[i]))
            .filter(|b| !b.def().services.is_empty() && b.operating())
            .map(|b| {
                let mask = b.def().services.iter().fold(0, |m, s| m | service_bit(*s));
                (mask, b.center(), b.def().radius)
            })
            .collect();
        let civ = &mut self.civs[c];
        let mut homes: Vec<usize> = (mine.iter().copied())
            .filter(|&i| {
                let b = &self.buildings[i];
                b.done && (b.kind == BuildingKind::House || b.is_town())
            })
            .collect();
        // The better the home, the sooner it fills. Town halls are a last resort.
        homes.sort_by_key(|&i| {
            let b = &self.buildings[i];
            (b.is_town(), std::cmp::Reverse(b.tier), i)
        });
        let mut people = civ.pop;
        let mut reached = [0u32; Service::COUNT];
        let mut tax = 0.0;
        let mut upgraded = None;
        civ.housing = 0;
        for i in homes {
            let b = &mut self.buildings[i];
            let tier = b.home_tier();
            let beds = if b.is_town() {
                TOWN_CAPACITY + b.grandeur() * HALL_BEDS
            } else {
                tier.capacity as f32
            };
            b.capacity = (beds * mult(civ.mods.house)).round() as u32;
            civ.housing += b.capacity;
            b.residents = people.min(b.capacity);
            people -= b.residents;
            let pos = b.center();
            b.services = (services.iter())
                .filter(|(_, at, r)| at.dist(pos) <= *r)
                .fold(0, |m, s| m | s.0);
            for (s, n) in reached.iter_mut().enumerate() {
                if b.services >> s & 1 == 1 {
                    *n += b.residents;
                }
            }
            tax += b.residents as f32 * tier.tax * mult(civ.local_mods(b.town).gold);
            if b.is_town() {
                continue;
            }
            let mut content = tier.needs.iter().all(|s| b.services & service_bit(*s) != 0);
            for (r, a) in tier.consumes {
                let use_up = a * b.residents as f32;
                civ.rates[r.index()] -= use_up;
                content &= civ.take(*r, use_up / MIN) >= use_up / MIN * 0.99;
            }
            let next = HOUSE_TIERS.get(usize::from(b.tier));
            let ready = next.is_some_and(|n| {
                n.needs.iter().all(|s| b.services & service_bit(*s) != 0)
                    && n.consumes.iter().all(|(r, _)| civ.has(*r) >= 2.0)
                    && b.residents * 10 >= b.capacity * 6
                    && civ.happiness >= 32.0
            });
            if !content {
                b.tier_secs = b.tier_secs.min(0) - 1;
                if b.tier_secs <= -90 {
                    b.tier -= 1;
                    b.tier_secs = 0;
                }
            } else if let Some(n) = next.filter(|_| ready) {
                b.tier_secs = b.tier_secs.max(0) + 1;
                if b.tier_secs >= 12 && upgraded.is_none() && civ.pay(n.upgrade_cost).is_ok() {
                    b.tier += 1;
                    b.tier_secs = 0;
                    upgraded = Some((b.at, pos, b.tier));
                }
                b.tier_secs = b.tier_secs.min(20);
            } else {
                b.tier_secs = 0;
            }
        }
        let pop = civ.pop.max(1) as f32;
        for (cover, n) in civ.coverage.iter_mut().zip(reached) {
            *cover = n as f32 / pop;
        }
        // People without work have nothing to tax.
        let tax = tax * (1.0 - idlers(civ)) * civ.taxes.income_mult() * mult(civ.mods.gold);
        civ.rates[Resource::Gold.index()] += tax;
        civ.gain(Resource::Gold, tax / MIN);

        if let Some((at, pos, tier)) = upgraded {
            let id = civ.id;
            let first = tier > civ.best_house;
            civ.best_house = civ.best_house.max(tier);
            self.fx(pos, Fx::HouseUpgraded { at });
            if first {
                let house = HOUSE_TIERS[usize::from(tier) - 1].word();
                let text = say!(
                    "A family has moved up in the world. Your first of its kind: {house}!",
                    house
                );
                self.tell(id, NoticeKind::Good, text, Some(at));
            }
        }
    }

    fn pay_upkeep(&mut self, c: usize, mine: &[usize]) {
        let id = CivId(c as u16);
        let buildings: f32 = (mine.iter().map(|&i| &self.buildings[i]))
            .filter(|b| b.done && !b.paused)
            .map(|b| b.def().upkeep)
            .sum();
        let towns = self.town_count(mine);
        let army: f32 = (self.units.iter())
            .filter(|u| u.owner == Some(id))
            .flat_map(|u| std::iter::once(u).chain(&u.cargo))
            .map(|u| u.def().upkeep)
            .sum();
        let wages = self.wages(c);
        // Boats and caravans keep the time of the world, not that of the realm.
        let rate = self.cfg.rules.pace.rate();
        let nets = self.fishing_income(id) / rate;
        let civ = &mut self.civs[c];
        // Clerks, sheriffs and road wardens: governing many costs more per head than governing few.
        let towns = towns.max(1) as f32 - 1.0;
        let grandeur = (1.0 + 0.1 * towns) * (1.0 + 0.2 * civ.age.index() as f32);
        let administration = 0.02 * (civ.pop as f32).powf(1.5) * grandeur;
        // A great hoard needs guards, clerks and vaults, and never quite adds up.
        let hoard = civ.has(Resource::Gold) - 1500.0 - 8.0 * civ.pop as f32;
        let vaults = hoard.max(0.0) * 0.04;
        civ.upkeep = (buildings + army + administration + vaults + wages) * mult(civ.mods.upkeep);
        civ.rates[Resource::Gold.index()] -= civ.upkeep;
        civ.rates[Resource::Food.index()] += nets;
        civ.rates[Resource::Gold.index()] += (self.routes.iter())
            .filter(|r| r.civ == id)
            .map(|r| r.income)
            .sum::<f32>()
            / rate;
        let due = civ.upkeep / MIN;
        if civ.take(Resource::Gold, due) >= due * 0.99 {
            civ.broke = civ.broke.saturating_sub(2);
            return;
        }
        civ.broke += 1;
        if civ.broke < 30 {
            return;
        }
        let deserts = army > 0.0 && civ.broke.is_multiple_of(60);
        let text = say!("The treasury is empty. Raise taxes, sell goods or trim your upkeep before soldiers desert.");
        self.nag(id, Nag::Broke, 120, NoticeKind::Danger, text, None);
        if deserts {
            // Below deck is no place to hide from an empty purse. Passengers leave where their ship is.
            let costliest = (self.units.iter())
                .filter(|u| u.owner == Some(id))
                .flat_map(|u| std::iter::once((u, u)).chain(u.cargo.iter().map(move |c| (c, u))))
                .filter(|(u, _)| u.kind.is_military() && u.cargo.is_empty())
                .max_by(|a, b| a.0.def().upkeep.total_cmp(&b.0.def().upkeep))
                .map(|(u, at)| (u.id, u.kind, at.id, at.pos));
            if let Some((unit, kind, ship, pos)) = costliest {
                let gone = if ship == unit {
                    self.units.remove(unit.0)
                } else {
                    let s = self.units.get_mut(ship.0);
                    s.and_then(|s| Some(s.cargo.remove(s.cargo.iter().position(|c| c.id == unit)?)))
                };
                let back = kind.def().pop / 2;
                self.civs[c].pop += back;
                if let Some(u) = gone {
                    self.folk.end(&u, Fate::Dismissed, back);
                }
                let text = say!("Unpaid, and gone home: {unit}.", unit = kind.word());
                self.tell(id, NoticeKind::Danger, text, Some(pos.tile()));
            }
        }
    }

    fn feed(&mut self, c: usize) {
        let civ = &mut self.civs[c];
        let need = civ.pop as f32 * FOOD_PER_CITIZEN;
        civ.rates[Resource::Food.index()] -= need;
        let need = need / MIN;
        if civ.take(Resource::Food, need) >= need * 0.95 {
            civ.hungry = civ.hungry.saturating_sub(3);
            return;
        }
        civ.hungry = (civ.hungry + 1).min(600);
        if civ.hungry == 15 {
            let id = civ.id;
            let text =
                say!("The granaries are empty and your people are starving. Build farms, foragers or fisheries.");
            self.nag(id, Nag::Starving, 90, NoticeKind::Danger, text, None);
        }
    }

    /// Works out happiness and health from everything that affects them, and moves both towards the result.
    fn mood(&mut self, c: usize, mine: &[usize]) {
        let winter = self.season() == Season::Winter;
        let now = self.tick;
        let at_war = self
            .pacts
            .iter()
            .any(|((a, b), p)| p.relation == Relation::War && (usize::from(*a) == c || usize::from(*b) == c));
        let food_kinds = (mine.iter().map(|&i| &self.buildings[i]))
            .filter(|b| b.operating() && makes_food(b.kind))
            .fold(0u128, |m, b| m | 1 << b.kind.index())
            .count_ones();
        let towns = self.town_count(mine).max(1) as f32;
        let taverns = (mine.iter().map(|&i| &self.buildings[i]))
            .filter(|b| b.kind == BuildingKind::Tavern && b.operating())
            .count() as f32;
        let legends: Vec<Effect> = self.nature_mods(c).collect();
        let heroes = self.hero_mods(c);
        let civ = &mut self.civs[c];
        civ.weariness = if at_war {
            (civ.weariness + 1).min(1800)
        } else {
            civ.weariness.saturating_sub(4)
        };
        let poured = if taverns > 0.0 {
            let want = taverns * TAVERN_ALE;
            civ.rates[Resource::Ale.index()] -= want;
            civ.take(Resource::Ale, want / MIN) >= want / MIN * 0.9
        } else {
            false
        };

        let sum = |es: &[Effect], health: bool| -> f32 {
            es.iter()
                .map(|e| match e {
                    Effect::Happiness(v) if !health => *v,
                    Effect::Health(v) if health => *v,
                    _ => 0.0,
                })
                .sum()
        };
        let beasts = [sum(&legends, false), sum(&legends, true)];
        let heroes = [sum(&heroes, false), sum(&heroes, true)];
        let learnt: Vec<Tech> = civ.known().collect();
        let techs = |h| learnt.iter().map(|t| sum(t.def().effects, h)).sum::<f32>();
        let laws = |h| {
            civ.policies
                .iter()
                .flatten()
                .map(|p| sum(p.def().effects, h))
                .sum::<f32>()
        };
        let wonders = |h| {
            (mine.iter().map(|&i| &self.buildings[i]))
                .filter(|b| b.done && b.kind.is_wonder())
                .map(|b| sum(wonder_effects(b.kind), h))
                .sum::<f32>()
        };
        let pop = civ.pop.max(1) as f32;
        let homeless = civ.pop.saturating_sub(civ.housing) as f32;
        let cover = |s: Service| civ.coverage[s.index()];
        let hunger = (civ.hungry as f32 / 40.0).min(1.0);

        let mut happy: Vec<Factor> = vec![(say!("Everyday life"), 50.0)];
        let mut add = |label: String, v: f32| {
            if v.abs() >= 0.05 {
                happy.push((label, v));
            }
        };
        add(
            say!("Close-knit village"),
            CLOSE_KNIT * ((STRANGERS - pop) / 60.0).clamp(0.0, 1.0),
        );
        add(say!("Taxes"), civ.taxes.happiness());
        add(say!("Culture and customs"), sum(civ.culture_kind.def().effects, false));
        add(say!("Discoveries"), techs(false));
        add(say!("Policies"), laws(false));
        add(say!("Wonders"), wonders(false));
        add(say!("Governors"), civ.life.moods[0][0]);
        add(say!("Town life"), civ.life.moods[1][0]);
        add(say!("What people believe"), civ.life.moods[2][0]);
        add(say!("Beasts of legend"), beasts[0]);
        add(say!("Heroes and relics"), heroes[0]);
        for (s, weight) in [
            (Service::Water, 3.0),
            (Service::Faith, 5.0),
            (Service::Trade, 3.0),
            (Service::Leisure, 7.0),
            (Service::Learning, 3.0),
            (Service::Health, 3.0),
            (Service::Beauty, 5.0),
        ] {
            add(s.word(), weight * cover(s));
        }
        if poured {
            add(say!("Ale in the taverns"), 5.0 * cover(Service::Leisure));
        }
        if food_kinds > 1 {
            add(say!("Varied diet"), (food_kinds - 1).min(3) as f32 * 1.5);
        }
        // Each age brings grander expectations.
        add(say!("Rising expectations"), -7.0 * civ.age.index() as f32);
        add(say!("Homeless families"), -(homeless / pop * 60.0).min(20.0));
        add(say!("Too little work"), -40.0 * idlers(civ));
        if winter {
            add(say!("Winter gloom"), -2.0);
        }
        add(say!("Hunger"), -28.0 * hunger);
        add(say!("War weariness"), -(civ.weariness as f32 / 180.0).min(9.0));
        if civ.broke > 20 {
            add(say!("Empty treasury"), -8.0);
        }
        for t in &civ.temps {
            add(known(t.kind.label(), &[]), sum(t.kind.effects(), false));
        }

        let mut fit: Vec<Factor> = vec![(say!("Hardy folk"), 52.0)];
        let mut add = |label: String, v: f32| {
            if v.abs() >= 0.05 {
                fit.push((label, v));
            }
        };
        add(say!("Culture and customs"), sum(civ.culture_kind.def().effects, true));
        add(say!("Discoveries"), techs(true));
        add(say!("Policies"), laws(true));
        add(say!("Wonders"), wonders(true));
        add(say!("Governors"), civ.life.moods[0][1]);
        add(say!("Town life"), civ.life.moods[1][1]);
        add(say!("What people believe"), civ.life.moods[2][1]);
        add(say!("Beasts of legend"), beasts[1]);
        add(say!("Heroes and relics"), heroes[1]);
        add(say!("Clean water"), 14.0 * cover(Service::Water));
        add(say!("Healers"), 16.0 * cover(Service::Health));
        add(say!("Green spaces"), 3.0 * cover(Service::Beauty));
        if food_kinds > 1 {
            add(say!("Varied diet"), (food_kinds - 1).min(3) as f32 * 2.0);
        }
        add(say!("Crowding"), -(pop / towns / 9.0).min(28.0));
        add(say!("Sleeping rough"), -(homeless / pop * 50.0).min(15.0));
        if winter {
            add(say!("Winter chills"), -5.0);
        }
        add(say!("Hunger"), -35.0 * hunger);
        for t in &civ.temps {
            // Good healers soften an outbreak.
            let v = sum(t.kind.effects(), true);
            let soften = if t.kind == TempKind::Sickness {
                1.0 - 0.6 * cover(Service::Health)
            } else {
                1.0
            };
            add(known(t.kind.label(), &[]), v * soften);
        }

        let drift = |now: f32, factors: &[Factor]| {
            let goal = factors.iter().map(|f| f.1).sum::<f32>().clamp(0.0, 100.0);
            now + ((goal - now) * 0.05).clamp(-0.6, 0.6)
        };
        civ.happiness = drift(civ.happiness, &happy);
        civ.health = drift(civ.health, &fit);
        civ.happiness_factors = happy;
        civ.health_factors = fit;

        let (id, unhappy, pop, housing) = (civ.id, civ.happiness < 28.0, civ.pop, civ.housing);
        if unhappy && now > 600 {
            let text = say!("Your people are miserable. Open the realm panel to see what weighs on them.");
            self.nag(id, Nag::Unhappy, 180, NoticeKind::Warning, text, None);
        } else if pop >= housing && housing > 0 && !self.about_to_learn(c, BuildingKind::House) {
            let text = say!("Every bed is taken. Build more houses so your people can grow.");
            self.nag(id, Nag::Homeless, 240, NoticeKind::Info, text, None);
        }
    }

    fn town_count(&self, mine: &[usize]) -> usize {
        (mine.iter())
            .filter(|&&i| self.buildings[i].is_town() && self.buildings[i].done)
            .count()
    }

    fn grow(&mut self, c: usize, towns: usize) {
        let civ = &mut self.civs[c];
        let pop = civ.pop as f32;
        let towns = towns as f32;
        let sick = civ.temp(TempKind::Sickness).is_some();
        civ.growth = if civ.hungry > 45 {
            -(1.0 + 0.05 * pop)
        } else if civ.happiness < 15.0 {
            -(0.5 + 0.03 * pop)
        } else if civ.pop > civ.housing {
            -(0.5 + 0.2 * (civ.pop - civ.housing) as f32)
        } else if civ.pop < civ.housing && civ.hungry == 0 {
            let cheer = ((civ.happiness - 18.0) / 34.0).clamp(0.0, 1.4);
            let vigour = (0.4 + civ.health / 85.0).clamp(0.4, 1.4);
            (1.9 + 0.25 * towns) * cheer * vigour * mult(civ.mods.growth) * (1.0 - 1.3 * idlers(civ)).max(0.1)
        } else {
            0.0
        };
        // Old age. The larger the realm, the more it takes to keep growing.
        if civ.pop > 20 {
            civ.growth -= 0.008 * pop * (1.6 - civ.health / 100.0);
        }
        if sick {
            civ.growth -= 0.04 * pop * (1.0 - 0.7 * civ.coverage[Service::Health.index()]);
        }
        civ.pop_part += civ.growth / MIN;
        while civ.pop_part >= 1.0 {
            civ.pop_part -= 1.0;
            if civ.pop < civ.housing {
                civ.pop += 1;
            }
        }
        while civ.pop_part <= -1.0 {
            civ.pop_part += 1.0;
            // A handful always stay behind to keep the hearth lit.
            if civ.pop > 4 {
                civ.pop -= 1;
            }
        }
    }

    fn burn(&mut self, mine: &[usize]) -> Vec<BuildingId> {
        let quench = if matches!(self.weather, Weather::Rain | Weather::Storm | Weather::Snow) {
            3
        } else {
            1
        };
        let mut burnt = Vec::new();
        for &i in mine {
            let b = &mut self.buildings[i];
            if b.burning == 0 {
                continue;
            }
            b.burning = b.burning.saturating_sub(quench);
            // Fire alone does not bring down a hall or a wonder, but it never mends one that is under siege either.
            let floor: f32 = if b.is_town() || b.kind.is_wonder() { 0.2 } else { 0.0 };
            b.hp = (b.hp - 0.009).max(floor.min(b.hp));
            if b.hp <= 0.0 {
                burnt.push(b.id);
            }
        }
        burnt
    }

    pub(crate) fn update_score(&mut self, c: usize) {
        let id = CivId(c as u16);
        let mut might = 0.0;
        let afoot = self.units.iter().filter(|u| u.owner == Some(id));
        for u in afoot.flat_map(|u| std::iter::once(u).chain(&u.cargo)) {
            let worth: f32 = u.def().cost.iter().map(|(r, a)| a * r.base_price()).sum();
            might += worth * (1.0 + 0.25 * f32::from(u.rank())) / 18.0;
        }
        let wonders = (self.wonders_of(id))
            .map(|(k, _)| if k == BuildingKind::WorldTree { 1200 } else { 300 })
            .sum();
        let civ = &mut self.civs[c];
        let learning: f32 = civ.known().map(|t| t.def().cost).sum();
        civ.score = ScoreCard {
            people: civ.pop * 2,
            land: civ.land / 8,
            knowledge: (learning / 8.0) as u32,
            culture: (civ.culture / 20.0) as u32,
            wealth: (civ.stock_value() / 60.0) as u32,
            might: might as u32,
            wonders,
            prestige: civ.life.prestige,
        };
        let full = Resource::ALL.iter().find(|r| {
            matches!(r, Resource::Food | Resource::Wood | Resource::Stone) && civ.has(**r) >= civ.storage * 0.998
        });
        if let Some(r) = full {
            let text = say!(
                "Your stores are full: {goods}. A storehouse or the market would help.",
                goods = r.word()
            );
            self.nag(id, Nag::StorageFull, 420, NoticeKind::Info, text, None);
        }
    }
}

impl Civ {
    /// Eases the published rates towards the real ones. Slowly while the stores are full: then workshops stop and
    /// start every few seconds, and only the average means anything.
    fn settle_flows(&mut self) {
        for r in Resource::ALL {
            let i = r.index();
            let full = *r != Resource::Gold && self.stock[i] >= self.storage * 0.96;
            self.flows[i] += (self.rates[i] - self.flows[i]) * if full { 0.05 } else { 0.4 };
        }
    }
}

/// How hard people work, given their happiness and health. 1.0 at an ordinary mood.
fn productivity(happiness: f32, health: f32) -> f32 {
    (0.7 + 0.006 * happiness) * (0.75 + health / 160.0).min(1.0)
}

/// Share of the people out of work beyond what is healthy. Closed or overstocked workplaces still count as work,
/// and a young village is given time.
fn idlers(civ: &Civ) -> f32 {
    let pop = civ.pop.max(1) as f32;
    let busy = civ.jobs.max(civ.employed) + civ.builders;
    let idle = civ.pop.saturating_sub(busy) as f32 / pop;
    (idle - IDLE_POOL).max(0.0) * ((pop - 12.0) / 30.0).clamp(0.0, 1.0)
}

fn builder_room(b: &Building) -> u32 {
    if b.kind.is_wonder() { 10 } else { b.size() + 1 }
}

/// Mines near gold and foragers near wild flax bring home a little extra each cycle.
pub(crate) fn side_product(b: &Building) -> Option<Amount> {
    match b.kind {
        _ if b.side <= 0.0 => None,
        BuildingKind::Mine => Some((Resource::Gold, 5.0 * b.side)),
        BuildingKind::Forager => Some((Resource::Fiber, 1.5 * b.side)),
        _ => None,
    }
}
