//! Finding room for new realms, including ones that join a world already in motion.

use crate::land::center;
use crate::state::Civ;
use crate::*;
use hm_words::say;
use std::collections::BTreeSet;

/// Starting stock of a realm in a young world.
const START: &[Amount] = &[
    (Resource::Gold, 80.0),
    (Resource::Food, 200.0),
    (Resource::Wood, 190.0),
    (Resource::Stone, 75.0),
];
const START_POP: u32 = 10;
/// Slate, umber and onyx: hard to make out among trees and roofs, so they are handed out last.
const DULL_BANNERS: [u8; 3] = [9, 12, 15];

fn median(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v.get(v.len().saturating_sub(1) / 2).copied().unwrap_or(0.0)
}

impl Sim {
    /// An AI realm with a culture that is not overrepresented yet.
    pub(crate) fn random_ai(&mut self) -> CivSpec {
        let count = |k: Culture| self.civs.iter().filter(|c| c.culture_kind == k).count();
        let least = Culture::ALL.iter().map(|k| count(*k)).min().unwrap_or(0);
        let rare: Vec<Culture> = Culture::ALL.iter().copied().filter(|k| count(*k) == least).collect();
        let culture = rare[self.rng.below(rare.len())];
        CivSpec {
            name: culture.name().into(),
            culture,
            controller: Controller::Ai,
        }
    }

    /// The next rival of a new world: one the scenario names, or whoever fits.
    pub(crate) fn settle_rival(&mut self, k: usize) -> bool {
        let named = self.scenario().and_then(|s| s.def().realms.get(k));
        let Some(r) = named else {
            let spec = self.random_ai();
            return self.spawn_civ(spec).is_some();
        };
        let spec = CivSpec {
            name: r.name.into(),
            culture: r.culture,
            controller: Controller::Ai,
        };
        let Some(id) = self.spawn_at(spec, r.start) else {
            return false;
        };
        let c = usize::from(id.0);
        for t in r.lore {
            if !self.civs[c].knows(*t) {
                self.learn(c, *t, true);
            }
        }
        self.civs[c].refund(r.gifts, 1.0);
        true
    }

    fn unique_name(&self, wanted: &str) -> String {
        let clean: String = (wanted.chars())
            .filter(|c| !c.is_control())
            .take(MAX_NAME_LEN)
            .collect();
        let base = match clean.trim() {
            "" => "Nameless Realm".to_string(),
            s => s.to_string(),
        };
        let taken = |n: &str| self.civs.iter().any(|c| c.name == n);
        if !taken(&base) {
            return base;
        }
        (["New", "Greater", "Upper", "Far", "Elder"]
            .iter()
            .map(|p| format!("{p} {base}")))
        .chain((2..).map(|n| format!("{base} {n}")))
        .find(|n| !taken(n))
        .unwrap_or(base)
    }

    /// Whether a town hall centred here has solid, unclaimed ground and distance from others.
    pub(crate) fn start_ok(&self, at: TilePos, spacing: f32) -> bool {
        let (w, h) = (self.land.w, self.land.h);
        if at.x < 4 || at.y < 4 || at.x + 5 > w || at.y + 5 > h {
            return false;
        }
        let nw = TilePos::new(at.x - 1, at.y - 1);
        let clear = self.land.square(nw, 3).all(|p| {
            let t = self.land.tiles[self.land.idx(p)];
            t.terrain.buildable()
                && t.feature.clearable()
                && !t.road
                && t.owner.is_none()
                && self.land.building_at(p).is_none()
        });
        clear
            && !(self.buildings.iter()).any(|b| b.is_town() && b.center().dist(at.center()) < spacing)
            && !(self.pois.iter()).any(|p| p.camp.is_none() && p.at.center().dist(at.center()) < 2.5)
    }

    /// In a world that a player has made, the first starting place belongs to whoever founds it, however long they take: the one the
    /// scenario names, or else the first that it promises to no other realm.
    pub(crate) fn place_for_founder(&self) -> Option<u16> {
        let d = self.scenario().map(Scenario::def);
        let named = d.and_then(|d| d.start).filter(|s| usize::from(*s) < self.starts.len());
        let promised = |s: u16| d.is_some_and(|d| d.realms.iter().any(|r| r.start == Some(s)));
        let free = |s: &u16| !promised(*s) && self.start_ok(self.starts[usize::from(*s)], 0.0);
        named.or_else(|| (0..self.starts.len() as u16).find(free))
    }

    /// Whether somebody who settles here leaves the founder their place.
    pub(crate) fn off_seat(&self, at: Pos, spacing: f32) -> bool {
        let seat = self.seat.and_then(|s| self.starts.get(usize::from(s)));
        seat.is_none_or(|s| s.center().dist(at) >= spacing)
    }

    /// Whether a scenario keeps this start for somebody who is not there yet.
    fn kept(&self, start: usize) -> bool {
        let Some(d) = self.scenario().map(Scenario::def).filter(|_| self.waiting()) else {
            return false;
        };
        let rivals = (d.realms.iter().skip(self.civs.len())).filter_map(|r| r.start);
        rivals.chain(d.start).any(|s| usize::from(s) == start)
    }

    /// The best remaining site: good land, away from strong neighbours.
    fn pick_start(&mut self) -> Option<TilePos> {
        let score = |sim: &Self, at: TilePos, rank: usize| {
            let mut s = -(rank as f32) * 1.5;
            for b in sim.buildings.iter().filter(|b| b.is_town()) {
                let d = b.center().dist(at.center());
                let might = 1.0 + sim.civs[usize::from(b.owner.0)].score.total() as f32 / 400.0;
                s -= (70.0 - d).max(0.0) * 0.8 * might.min(3.0);
            }
            s
        };
        for spacing in [34.0, 27.0, 22.0] {
            let best = (self.starts.iter().enumerate())
                .filter(|(i, _)| !self.kept(*i))
                .filter(|(_, at)| self.start_ok(**at, spacing) && self.off_seat(at.center(), spacing))
                .map(|(i, at)| (score(self, *at, i), *at))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, at)) = best {
                return Some(at);
            }
        }
        // Every prepared site is taken: look for any decent patch.
        let mut best: Option<(f32, TilePos)> = None;
        for _ in 0..1500 {
            let at = self.land.pos_of(self.rng.below(self.land.tiles.len()));
            // Nobody starts out marooned.
            let marooned = !self.starts.is_empty() && !self.starts.iter().any(|s| self.land.joined(*s, at));
            if marooned || !self.start_ok(at, 22.0) || !self.off_seat(at.center(), 22.0) {
                continue;
            }
            let c = at.center();
            let trees = self
                .land
                .count(c, 9.0, &[Feature::Forest, Feature::Pine, Feature::Palm]);
            let stone = self.land.count(c, 11.0, &[Feature::StoneDeposit]);
            let fertile: f32 = (self.land.disc(c, 8.0))
                .map(|p| self.land.tiles[self.land.idx(p)].terrain.fertility())
                .sum();
            if trees < 12 || fertile < 60.0 {
                continue;
            }
            let s = score(self, at, 0) + fertile / 10.0 + if stone > 0 { 20.0 } else { 0.0 };
            if best.is_none_or(|(b, _)| s > b) {
                best = Some((s, at));
            }
        }
        best.map(|b| b.1)
    }

    /// Settles a new realm. `None` if the world is full.
    pub fn spawn_civ(&mut self, spec: CivSpec) -> Option<CivId> {
        if spec.controller != Controller::Human {
            return self.spawn_at(spec, None);
        }
        let first = self.scenario().and_then(|s| s.def().start).filter(|_| self.waiting());
        // From here on nothing is kept for anybody. If there is no room even now, the place was not good enough either.
        let seat = self.seat.take().or(first);
        self.spawn_at(spec, seat)
    }

    /// `start` is one of the prepared places, by number. If it cannot be had, another one is found.
    fn spawn_at(&mut self, spec: CivSpec, start: Option<u16>) -> Option<CivId> {
        let living: Vec<usize> = (0..self.civs.len()).filter(|c| !self.civs[*c].fallen).collect();
        if living.len() >= MAX_CIVS || self.civs.len() >= usize::from(u16::MAX) {
            return None;
        }
        let used: Vec<u8> = living.iter().map(|c| self.civs[*c].color).collect();
        // Each culture leans towards its own colours; any free one will do.
        let color = (0..MAX_CIVS as u8)
            .map(|k| (k + spec.culture.index() as u8 * 3) % MAX_CIVS as u8)
            .filter(|k| !used.contains(k))
            .min_by_key(|k| DULL_BANNERS.contains(k))?;
        let wanted = start.and_then(|s| self.starts.get(usize::from(s)).copied());
        let at = match wanted.filter(|at| self.start_ok(*at, 16.0)) {
            Some(at) => at,
            None => self.pick_start()?,
        };
        let c = self.civs.len();
        let id = CivId(c as u16);
        let name = self.unique_name(&spec.name);

        // Newcomers start at a share of what the median realm has, never ahead of it.
        let mid = |f: &dyn Fn(&Civ) -> f32| median(living.iter().map(|c| f(&self.civs[*c])).collect());
        let techs = (mid(&|c| c.tech_count() as f32) * 0.7) as usize;
        let mid_pop = mid(&|c| c.pop as f32);
        let stock: Vec<f32> = Resource::ALL.iter().map(|r| mid(&|c| c.has(*r)) * 0.5).collect();
        let human = spec.controller == Controller::Human;
        let (least_techs, least_pop, extra) = self.head_start(human);
        let pop = START_POP.max((mid_pop * 0.35) as u32).min(35).max(least_pop);

        let first_dilemma = self.tick + (self.rng.range(4.5, 7.0) * 600.0) as u64;
        let mut civ = Civ {
            id,
            name: name.clone(),
            culture_kind: spec.culture,
            controller: spec.controller,
            color,
            fallen: false,
            since: self.tick,
            stock: Stock::default(),
            rates: Stock::default(),
            flows: Stock::default(),
            storage: BuildingKind::TownCenter.def().storage,
            pop,
            pop_part: 0.0,
            housing: START_POP,
            employed: 0,
            jobs: 0,
            builders: 0,
            growth: 0.0,
            happiness: 60.0,
            happiness_factors: Vec::new(),
            health: 55.0,
            health_factors: Vec::new(),
            coverage: Default::default(),
            tech_mask: 0,
            tech_points: vec![0.0; Tech::COUNT],
            researching: None,
            research_queue: Vec::new(),
            spare_points: 0.0,
            knowledge_rate: 0.0,
            age: Age::Hearth,
            policies: vec![None],
            taxes: TaxRate::Normal,
            culture: 0.0,
            culture_rate: 0.0,
            festival_ready: 0,
            temps: Vec::new(),
            mods: Default::default(),
            mods_dirty: true,
            upkeep: 0.0,
            roadworks: Default::default(),
            // 0: there is no truce, so there is no end of it to announce either.
            protected_until: match self.cfg.protection_ticks {
                0 => 0,
                n => self.tick + u64::from(n),
            },
            provoked_until: 0,
            raids: 0,
            next_raid: self.tick + u64::from(self.cfg.protection_ticks) + raiders::GRACE,
            hungry: 0,
            broke: 0,
            weariness: 0,
            dilemma: None,
            next_dilemma: first_dilemma,
            opinions: BTreeMap::new(),
            gifts: BTreeMap::new(),
            heralds: BTreeMap::new(),
            met: BTreeSet::new(),
            nags: BTreeMap::new(),
            built: 0,
            best_house: 1,
            trades: 0,
            explored_sites: 0,
            camps_cleared: 0,
            land: 0,
            score: ScoreCard::default(),
            goals: objectives::Goals {
                active: human,
                ..Default::default()
            },
            life: life::Life {
                next_candidates: self.tick + governors::FIRST_CANDIDATES,
                ..Default::default()
            },
            memory: ai::Memory::default(),
            sight: vec![Sight::Unknown; self.land.tiles.len()],
            all_seeing: false,
        };
        for (r, n) in START {
            civ.stock[r.index()] = *n;
        }
        for (s, half) in civ.stock.iter_mut().zip(stock) {
            *s = s.max(half.min(350.0));
        }
        for (r, n) in extra {
            civ.stock[r.index()] = civ.stock[r.index()].max(*n);
        }
        self.civs.push(civ);
        for t in self.lore(human) {
            self.learn(c, *t, true);
        }
        // Cheapest first, so prerequisites and earlier ages come before what builds on them.
        while (self.civs[c].tech_count() as usize) < techs.max(least_techs) {
            let next = (Tech::ALL.iter())
                .filter(|t| {
                    let civ = &self.civs[c];
                    !civ.knows(**t) && t.def().age <= civ.age && t.def().requires.iter().all(|r| civ.knows(*r))
                })
                .min_by(|a, b| a.def().cost.total_cmp(&b.def().cost));
            match next {
                Some(t) => self.learn(c, *t, true),
                None => break,
            }
        }

        let nw = TilePos::new(at.x - 1, at.y - 1);
        self.banish_camps(at.center());
        let town = self.place(id, BuildingKind::TownCenter, nw);
        let town_name = self.town_name(spec.culture);
        if let Some(b) = self.buildings.get_mut(town.0) {
            b.name = Some(town_name.clone());
        }
        self.finish(town, true);
        self.refresh_mods(c);
        self.territory_step();
        self.shelter(id, at, pop.saturating_sub(START_POP));
        if pop > START_POP {
            self.starter_works(id, at);
        }
        self.look(c);
        self.reveal(c, at.center(), 17.0);
        let door = Pos::new(f32::from(at.x) + 0.5, f32::from(at.y) + 3.0);
        let spot = self.open_spot(Some(id), door).unwrap_or(door);
        self.add_unit(UnitKind::Scout, Some(id), spot);

        self.fx(at.center(), Fx::TownFounded { at: nw });
        self.chronicle(
            Some(id),
            ChronicleKind::Founded,
            say!("{name} was founded at {town_name}.", name, town_name),
        );
        if self.tick > 0 {
            let text = say!("A new realm has been founded: {name}, at {town_name}.", name, town_name);
            self.notice(Audience::All, NoticeKind::Info, text, None);
        }
        if human {
            self.trial_founded(c, at);
        }
        if human && self.cfg.protection_ticks > 0 {
            let mins = self.cfg.protection_ticks / (60 * TICKS_PER_SECOND);
            let text = if self.scenario().is_some_and(Scenario::is_lesson) {
                say!("Welcome to {town_name}. It is a quiet valley, for now.", town_name)
            } else {
                say!(
                    "Welcome to {town_name}. For {mins} minutes no realm or raider will touch you.",
                    town_name,
                    mins
                )
            };
            self.tell(id, NoticeKind::Good, text, Some(at));
        }
        Some(id)
    }

    /// Finished huts for the extra families of a late joiner.
    pub(crate) fn shelter(&mut self, id: CivId, at: TilePos, people: u32) {
        let mut spots: Vec<TilePos> = self.land.disc(at.center(), 7.5).collect();
        spots.sort_by(|a, b| a.center().dist(at.center()).total_cmp(&b.center().dist(at.center())));
        let mut left = people.div_ceil(HOUSE_TIERS[0].capacity);
        for p in spots {
            if left == 0 {
                break;
            }
            // Leave a lane between the houses and around the hall.
            let clear = self.land.square(p, 2).chain(self.land.edge(p, 2)).all(|q| {
                let t = self.land.tiles[self.land.idx(q)];
                self.land.building_at(q).is_none() && t.terrain.buildable() && t.feature.clearable()
            });
            if clear && self.land.square(p, 2).count() == 4 {
                let h = self.place(id, BuildingKind::House, p);
                self.finish(h, true);
                left -= 1;
            }
        }
        let civ = &mut self.civs[usize::from(id.0)];
        civ.housing += people.div_ceil(HOUSE_TIERS[0].capacity).saturating_sub(left) * HOUSE_TIERS[0].capacity;
        civ.pop = civ.pop.min(civ.housing);
    }

    /// A well, a shrine, fields and a lumber camp, already running, so that a late joiner's families are fed from the first day.
    fn starter_works(&mut self, id: CivId, at: TilePos) {
        let c = usize::from(id.0);
        let need = self.civs[c].pop as f32 * economy::FOOD_PER_CITIZEN;
        let farming = self.civs[c].knows(Tech::Agriculture);
        let food = if farming {
            BuildingKind::Farm
        } else {
            BuildingKind::Forager
        };
        for kind in [BuildingKind::Well, BuildingKind::Shrine, BuildingKind::LumberCamp] {
            self.starter_work(id, at, kind, false);
        }
        let mut made = 0.0;
        for kind in [BuildingKind::Forager, food, food, food, food, food] {
            if made > need * 1.5 {
                break;
            }
            if let (Some(quality), Some(r)) = (self.starter_work(id, at, kind, false), kind.def().recipe) {
                made += r.outputs[0].1 * 60.0 / r.secs * quality;
            }
        }
    }

    /// Puts one finished workplace on the best spot near the town hall. Returns how good that spot is. If it may stand `afar`, land
    /// that belongs to nobody will do as well, as long as one can walk there.
    pub(crate) fn starter_work(&mut self, id: CivId, at: TilePos, kind: BuildingKind, afar: bool) -> Option<f32> {
        let mut best: Option<(f32, f32, TilePos)> = None;
        for p in self.land.disc(at.center(), if afar { 24.0 } else { 9.5 }) {
            let size = kind.def().size;
            let lane = self.land.edge(p, size).all(|q| self.land.building_at(q).is_none());
            let ours = |o: Option<CivId>| o == Some(id) || afar && o.is_none();
            if !lane || self.check_ground(kind, p, ours, Some(id)).is_err() || afar && !self.land.joined(at, p) {
                continue;
            }
            let Some(q) = self.land.site_quality(kind, p) else {
                continue;
            };
            let score = q - center(p, size).dist(at.center()) * 0.03;
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, q, p));
            }
        }
        let (_, quality, p) = best?;
        let b = self.place(id, kind, p);
        self.finish(b, true);
        Some(quality)
    }

    /// No camp sits on a newcomer's doorstep.
    fn banish_camps(&mut self, at: Pos) {
        let close: Vec<PoiId> = (self.pois.iter())
            .filter(|p| p.camp.is_some() && p.at.center().dist(at) < 24.0)
            .map(|p| p.id)
            .collect();
        for id in close {
            self.pois.remove(id.0);
            let gang: Vec<UnitId> = (self.units.iter())
                .filter(|u| u.raider.is_some_and(|r| r.camp == id))
                .map(|u| u.id)
                .collect();
            for u in gang {
                self.units.remove(u.0);
            }
        }
    }

    /// Changes who gives the orders. Fallen civs cannot be controlled.
    pub fn set_controller(&mut self, civ: CivId, who: Controller) {
        let Some(c) = self.living(civ) else { return };
        if self.civs[c].controller == who {
            return;
        }
        self.civs[c].controller = who;
        self.civs[c].memory = ai::Memory::default();
        if who == Controller::Human && self.trial_joined(civ) {
            return;
        }
        let me = &mut self.civs[c];
        if who == Controller::Human && !me.goals.active {
            // Taking over a running realm: skip the lessons it has outgrown.
            me.goals.active = true;
            if me.age > Age::Hearth || me.pop >= 30 {
                me.goals.learned = u32::MAX;
            }
        }
    }

    pub fn capital(&self, civ: CivId) -> Option<TilePos> {
        (self.buildings.iter())
            .filter(|b| b.owner == civ && b.is_town())
            .min_by_key(|b| (!b.done, b.id))
            .map(|b| center(b.at, b.size()).tile())
    }
}
