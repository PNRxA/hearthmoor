//! What each realm gets to see of the world.

use crate::economy::{FOOD_PER_CITIZEN, service_bit, side_product};
use crate::mods::mult;
use crate::*;
use hm_words::{known, say};

impl Sim {
    /// The server fills in the speed.
    pub fn world_info(&self) -> WorldInfo {
        // The first day starts mid-morning.
        let clock = (self.tick + TICKS_PER_DAY * 3 / 10) % TICKS_PER_DAY;
        WorldInfo {
            tick: self.tick,
            season: self.season(),
            year: (self.tick / TICKS_PER_YEAR) as u32 + 1,
            time_of_day: clock as f32 / TICKS_PER_DAY as f32,
            weather: self.weather,
            speed: 1,
        }
    }

    /// Everything currently in sight; own buildings always, with details.
    pub fn buildings_for(&self, civ: CivId) -> Vec<BuildingView> {
        if self.living(civ).is_none() {
            return Vec::new();
        }
        (self.buildings.iter())
            .filter(|b| b.owner == civ || self.land.square(b.at, b.size()).any(|p| self.can_see(civ, p)))
            .map(|b| self.building_view(b, b.owner == civ))
            .collect()
    }

    fn building_view(&self, b: &Building, own: bool) -> BuildingView {
        let owner = &self.civs[usize::from(b.owner.0)];
        let max_hp = b.full_hp(owner.mods.walls);
        let def = b.def();
        let state = if !b.done {
            BuildingState::Constructing(b.built.clamp(0.0, 1.0))
        } else if b.burning > 0 {
            BuildingState::Burning
        } else if b.paused {
            BuildingState::Paused
        } else if let Some(s) = b.stall.filter(|_| own) {
            match s {
                Stall::Input(r) => BuildingState::MissingInput(r),
                Stall::Full(r) => BuildingState::StorageFull(r),
            }
        } else if def.workers > 0 {
            if b.workers > 0 {
                BuildingState::Working
            } else {
                BuildingState::NoWorkers
            }
        } else if b.queue.is_empty() || !own {
            BuildingState::Passive
        } else {
            BuildingState::Working
        };
        BuildingView {
            id: b.id,
            kind: b.kind,
            owner: b.owner,
            at: b.at,
            tier: b.tier,
            hp: (b.hp.clamp(0.0, 1.0) * max_hp).ceil(),
            max_hp,
            state,
            name: b.name.clone(),
            focus: self.sign_of(b),
            faith: self.faiths.kept_in(b.id),
            detail: own.then(|| self.building_detail(b, owner)),
        }
    }

    fn building_detail(&self, b: &Building, owner: &Civ) -> BuildingDetail {
        let def = b.def();
        let mut flows: Vec<(Resource, f32)> = Vec::new();
        let mut flow = |r: Resource, v: f32| {
            if v != 0.0 {
                match flows.iter_mut().find(|f| f.0 == r) {
                    Some(f) => f.1 += v,
                    None => flows.push((r, v)),
                }
            }
        };
        let gold = mult(owner.mods.gold) * mult(owner.local_mods(b.town).gold);
        if let Some(r) = def.recipe
            && b.operating()
            && b.stall.is_none()
        {
            let per_min = b.staffing() * b.efficiency * 60.0 / r.secs;
            for (r, a) in r.outputs.iter().chain(&side_product(b)) {
                flow(*r, a * per_min * if *r == Resource::Gold { gold } else { 1.0 });
            }
            for (r, a) in r.inputs {
                flow(*r, -a * per_min);
            }
        }
        if b.done && !b.paused {
            flow(Resource::Gold, -def.upkeep * mult(owner.mods.upkeep));
        }
        let house = b.kind == BuildingKind::House;
        let mut missing = Vec::new();
        if b.residents > 0 {
            let tier = b.home_tier();
            let n = b.residents as f32;
            flow(Resource::Gold, tier.tax * n * owner.taxes.income_mult() * gold);
            flow(Resource::Food, -FOOD_PER_CITIZEN * n);
            for (r, a) in tier.consumes.iter().filter(|_| house) {
                flow(*r, -a * n);
            }
        }
        let rate = self.cfg.rules.pace.rate();
        flows.iter_mut().for_each(|f| f.1 *= rate);
        if house && let Some(next) = HOUSE_TIERS.get(usize::from(b.tier)) {
            missing.extend(next.needs.iter().filter(|s| b.services & service_bit(**s) == 0));
        }
        BuildingDetail {
            workers: b.workers,
            workers_wanted: b.wanted,
            priority: b.priority,
            efficiency: b.efficiency,
            progress: b.progress.clamp(0.0, 1.0),
            flows,
            residents: b.residents.min(255) as u8,
            capacity: b.capacity.min(255) as u8,
            services: (Service::ALL.iter().copied())
                .filter(|s| b.services & service_bit(*s) != 0)
                .collect(),
            missing,
            queue: b.queue.clone(),
            train_progress: b.train.clamp(0.0, 1.0),
            rally: b.rally,
            trouble: b.trouble,
        }
    }

    pub fn units_for(&self, civ: CivId) -> Vec<UnitView> {
        if self.living(civ).is_none() {
            return Vec::new();
        }
        (self.units.iter())
            .filter(|u| u.owner == Some(civ) || self.can_see(civ, u.pos.tile()))
            .map(|u| {
                let hp_mod = u.owner.map_or(0.0, |o| self.civs[usize::from(o.0)].mods.hp) + self.heroes.hp(u.id);
                let max_hp = u.full_hp(hp_mod);
                let activity = if u.shown_target.is_some() {
                    UnitActivity::Fighting
                } else if u.route.is_some() {
                    UnitActivity::Trading
                } else if u.trip.is_some() {
                    UnitActivity::Fishing
                } else if u.explore {
                    UnitActivity::Exploring
                } else if u.moving {
                    UnitActivity::Moving
                } else {
                    UnitActivity::Idle
                };
                UnitView {
                    id: u.id,
                    kind: u.kind,
                    owner: u.owner,
                    pos: u.pos,
                    hp: (u.hp.clamp(0.0, 1.0) * max_hp).ceil(),
                    max_hp,
                    activity,
                    target: u.shown_target,
                    stance: u.stance,
                    rank: u.rank(),
                    cargo: (u.cargo.iter())
                        .filter(|_| u.owner == Some(civ))
                        .map(|c| Passenger {
                            id: c.id,
                            kind: c.kind,
                            hp: c.hp.clamp(0.0, 1.0),
                        })
                        .collect(),
                }
            })
            .collect()
    }

    /// Every place this realm has discovered.
    pub fn pois_for(&self, civ: CivId) -> Vec<PoiView> {
        let Some(c) = self.living(civ) else { return Vec::new() };
        (self.pois.iter())
            .filter(|p| self.explored(c, p.at))
            .map(|p| PoiView {
                id: p.id,
                kind: p.kind,
                at: p.at,
                spent: p.spent.is_some(),
            })
            .collect()
    }

    fn town_of(&self, b: BuildingId) -> String {
        (self.buildings.get(b.0))
            .and_then(|b| self.buildings.get(b.town.0))
            .and_then(|t| t.name.clone())
            // translators: stands where the name of a town would
            .unwrap_or_else(|| say!("the wilds"))
    }

    /// The full private state of a civ. Default for ids that never existed.
    pub fn own(&self, civ: CivId) -> OwnCiv {
        let c = usize::from(civ.0);
        let Some(v) = self.civs.get(c) else {
            return OwnCiv::default();
        };
        let left = |until: u64| until.saturating_sub(self.tick).min(u64::from(u32::MAX)) as u32;
        let festival = v.temp(mods::TempKind::Festival).unwrap_or(0);
        let rate = self.cfg.rules.pace.rate();
        OwnCiv {
            stock: v.stock.to_vec(),
            // As the player's clock sees it, whatever the pace of the world.
            rates: v.flows.iter().map(|f| f * rate).collect(),
            storage: v.storage,
            population: v.pop,
            housing: v.housing,
            employed: v.employed,
            jobs: v.jobs,
            builders: v.builders,
            happiness: v.happiness,
            happiness_factors: v.happiness_factors.clone(),
            health: v.health,
            health_factors: v.health_factors.clone(),
            growth: v.growth * rate,
            knowledge_rate: v.knowledge_rate * rate,
            culture: v.culture,
            culture_rate: v.culture_rate * rate,
            researching: v.researching,
            research_points: v.researching.map_or(v.spare_points, |t| v.tech_points[t.index()]),
            research_queue: v.research_queue.clone(),
            known: v.known().collect(),
            policies: v.policies.clone(),
            taxes: Some(v.taxes),
            festival_ticks: left(festival),
            festival_cooldown: left(v.festival_ready),
            upkeep: v.upkeep * rate,
            score: v.score,
            routes: (self.routes.iter())
                .filter(|r| r.civ == civ)
                .map(|r| RouteView {
                    id: r.id,
                    caravan: r.caravan,
                    from: r.from,
                    to: r.to,
                    label: say!("{from} to {to}", from = self.town_of(r.from), to = self.town_of(r.to)),
                    gold_per_minute: r.income,
                    by_sea: (self.units.get(r.caravan.0)).is_some_and(|u| u.kind.is_ship()),
                })
                .collect(),
            offers: (self.offers.iter())
                .filter(|o| o.from == civ || o.to == civ)
                .map(|o| OfferView {
                    id: o.id,
                    from: o.from,
                    to: o.to,
                    deal: o.deal.clone(),
                    ticks_left: left(o.until),
                })
                .collect(),
            dilemma: v.dilemma.map(|(dilemma, until)| DilemmaView {
                dilemma,
                ticks_left: left(until),
            }),
            objectives: self.objective_views(c),
            protected_ticks: left(v.protected_until),
            modifiers: (v.temps.iter())
                .map(|t| (known(t.kind.label(), &[]), left(t.until)))
                .collect(),
            life: self.life_view(c),
            faith: self.faith_view(c),
            agents: self.agents_view(c),
            trial: self.trial_view(c),
        }
    }

    fn ruler(&self, c: &Civ) -> Ruler {
        match c.controller {
            _ if c.fallen => Ruler::Fallen,
            Controller::Human => Ruler::Human,
            Controller::Steward => Ruler::Steward,
            Controller::Ai => Ruler::Ai,
        }
    }

    /// Everyone's public face from `civ`'s point of view. `rulers` is left for the server to fill.
    pub fn civs_for(&self, civ: CivId) -> Vec<CivPublic> {
        let Some(me) = self.civs.get(usize::from(civ.0)) else {
            return Vec::new();
        };
        let mut wonders: Vec<Vec<BuildingKind>> = vec![Vec::new(); self.civs.len()];
        for b in self.buildings.iter().filter(|b| b.done && b.kind.is_wonder()) {
            wonders[usize::from(b.owner.0)].push(b.kind);
        }
        (self.civs.iter())
            .map(|o| {
                let met = o.id == civ || me.met.contains(&o.id.0);
                let pact = if o.id == civ {
                    Pact::default()
                } else {
                    self.pact(civ, o.id)
                };
                CivPublic {
                    id: o.id,
                    name: o.name.clone(),
                    culture: o.culture_kind,
                    color: o.color,
                    ruler: self.ruler(o),
                    rulers: Vec::new(),
                    age: if met { o.age } else { Age::Hearth },
                    score: if met { o.score.total() } else { 0 },
                    population: if met { o.pop } else { 0 },
                    capital: self.capital(o.id).filter(|_| met),
                    relation: pact.relation,
                    trade_pact: pact.trade,
                    opinion: if o.controller == Controller::Human || o.id == civ {
                        0
                    } else {
                        self.opinion(o.id, civ) as i8
                    },
                    met,
                    wonders: std::mem::take(&mut wonders[usize::from(o.id.0)]),
                    laurels: o.life.laurels,
                    feast: o.life.feast.filter(|_| met).and_then(|f| f.0.feast()),
                    faith: self.faiths.main(usize::from(o.id.0)).filter(|_| met),
                    stance: if met { o.life.stance } else { FaithStance::Tolerance },
                }
            })
            .collect()
    }

    /// Living realms, for the join screen. `rulers` is left for the server to fill.
    pub fn lobby(&self) -> Vec<LobbyCiv> {
        (self.civs.iter().filter(|c| !c.fallen))
            .map(|c| self.lobby_civ(c))
            .collect()
    }

    /// One realm as [`Self::lobby`] shows it, but also if it has fallen.
    pub fn realm(&self, civ: CivId) -> Option<LobbyCiv> {
        self.civs.get(usize::from(civ.0)).map(|c| self.lobby_civ(c))
    }

    fn lobby_civ(&self, c: &Civ) -> LobbyCiv {
        LobbyCiv {
            id: c.id,
            name: c.name.clone(),
            culture: c.culture_kind,
            color: c.color,
            ruler: self.ruler(c),
            rulers: Vec::new(),
            age: c.age,
            score: c.score.total(),
            population: c.pop,
        }
    }
}
