//! Scouts, soldiers and campaigns.

use super::*;

/// Fighting value of a squad; about 1 for fresh militia.
fn power(u: &UnitView) -> f32 {
    let d = u.kind.def();
    strength(u.kind) * (u.hp / d.hp.max(1.0)).clamp(0.0, 1.6) * (1.0 + 0.1 * f32::from(u.rank))
}

fn strength(kind: UnitKind) -> f32 {
    let d = kind.def();
    let hits = d.attack / d.attack_secs.max(0.1);
    let reach = if d.range > 3.0 { 1.35 } else { 1.0 };
    (hits * reach * d.hp * (1.0 + d.armor * 0.09) / 466.0).sqrt()
}

pub(super) fn total<'u>(units: impl Iterator<Item = &'u UnitView>) -> f32 {
    units.map(power).sum()
}

/// Towns this close to the sea can be stormed from ships.
const COASTAL: f32 = 14.0;

impl Mind<'_> {
    pub(super) fn army_power(&self) -> f32 {
        total(self.soldiers())
    }

    /// Squads in training, everywhere.
    pub(super) fn queued(&self) -> impl Iterator<Item = UnitKind> + '_ {
        self.mine
            .iter()
            .filter_map(|b| b.detail.as_ref())
            .flat_map(|d| d.queue.iter().copied())
    }

    /// Hostile squads that come too close to anything of ours.
    fn intruders(&self) -> Vec<&UnitView> {
        let near = |u: &UnitView| {
            let t = u.pos.tile();
            let on_our_land = self.sim.tile(t).owner == Some(self.me);
            on_our_land || self.home_dist(u.pos) < 13.0
        };
        (self.foes.iter())
            .filter(|u| u.kind.is_military() && !u.kind.is_ship() && near(u))
            .collect()
    }

    /// Meets whoever crosses our borders with everything we have.
    pub(super) fn defend(&mut self) {
        let intruders = self.intruders();
        let threat = total(intruders.iter().copied());
        let hall = self.capital();
        // The one closest to something precious.
        let Some(lead) = intruders
            .iter()
            .min_by(|a, b| self.home_dist(a.pos).total_cmp(&self.home_dist(b.pos)))
            .map(|u| u.pos)
        else {
            return;
        };
        self.mem.alarm = Some((lead.tile(), self.now));
        self.mem.menace = self.mem.menace.max(threat);
        let abroad = |u: &UnitView| self.home_dist(u.pos) > 45.0;
        let ready: Vec<&UnitView> = (self.soldiers())
            .filter(|u| !abroad(u) && self.walkable(u.pos, lead))
            .collect();
        let ours = total(ready.iter().copied());
        let march: Vec<UnitId> = ready
            .iter()
            .filter(|u| u.activity != UnitActivity::Fighting && u.pos.dist(lead) > 3.0)
            .map(|u| u.id)
            .collect();
        // Outmatched soldiers hold out near the hall and its towers rather than trickle into the enemy.
        let near = self.home_dist(lead);
        let brave = ours > threat * 0.55 || near < 6.0;
        let goal = if brave { lead } else { hall };
        if !march.is_empty() && self.mem.take(Chore::Defend, self.now, 4 * SECOND) {
            if self.mem.mission.is_some_and(|m| m.marching)
                && !matches!(self.mem.mission, Some(m) if self.home_dist(m.at.center()) < 20.0)
            {
                self.mem.mission = None;
            }
            self.out.push(Command::Move {
                units: march,
                to: goal,
                attack: true,
            });
        }
        // Call up the townsfolk if that can still make a difference.
        if ours < threat * 1.3 && self.own.population > 9 && self.queued().filter(|k| k.is_military()).count() < 4 {
            let hall = self
                .mine
                .iter()
                .filter(|b| b.kind == BuildingKind::TownCenter && done(b))
                .min_by(|a, b| {
                    let d = |b: &BuildingView| center(b.kind, b.at).dist(lead);
                    d(a).total_cmp(&d(b))
                })
                .map(|b| b.id);
            if let Some(hall) = hall
                && self.own.stock[Resource::Food.index()] > 40.0
            {
                self.train(hall, UnitKind::Militia, true);
            }
        }
    }

    pub(super) fn train(&mut self, building: BuildingId, unit: UnitKind, urgent: bool) -> bool {
        let cost = unit.def().cost;
        let ok = if urgent {
            cost.iter().all(|(r, a)| self.purse[r.index()] >= *a)
        } else {
            self.affords(cost)
        };
        if ok {
            self.set_aside(cost);
            self.out.push(Command::Train { building, unit });
        }
        ok
    }

    /// Puts out fires and mends what is broken.
    pub(super) fn repair(&mut self) {
        let hurt = |b: &BuildingView| done(b) && (b.state == BuildingState::Burning || b.hp < b.max_hp * 0.85);
        let danger = self.mem.alarm.is_some_and(|(_, t)| self.now < t + 8 * SECOND);
        let worst = self
            .mine
            .iter()
            .filter(|b| hurt(b) && self.mem.due(Chore::Repair(b.id), self.now))
            // Hopeless to mend what is still being hacked at, but fires cannot wait.
            .filter(|b| b.state == BuildingState::Burning || !danger)
            .min_by(|a, b| {
                let key = |b: &BuildingView| (b.state != BuildingState::Burning, b.kind != BuildingKind::TownCenter);
                key(a)
                    .cmp(&key(b))
                    .then((a.hp / a.max_hp).total_cmp(&(b.hp / b.max_hp)))
            })
            .map(|b| b.id);
        if let Some(building) = worst {
            self.mem.pause(Chore::Repair(building), self.now + 30 * SECOND);
            self.out.push(Command::Repair { building });
        }
    }

    /// How many squads this realm wants under arms.
    fn army_goal(&self) -> f32 {
        let pop = self.own.population as f32;
        // A watch in peacetime; trouble, not wealth, is what raises an army.
        let mut n = 1.0 + pop / 42.0 * (0.55 + 0.45 * self.persona.war);
        // Be ready by the time the truce for newcomers runs out.
        if u64::from(self.own.protected_ticks) < 4 * MINUTE && pop > 18.0 {
            n += 1.5;
        }
        // Enough to beat the last raid with a margin, as far as the realm can carry it.
        let squads = self.soldiers().count().max(1) as f32;
        let each = (self.army_power() / squads).max(1.0);
        n = n.max((self.mem.menace * 1.25 / each).min(1.5 + pop / 7.5));
        if self.at_war() {
            n = n * 1.4 + 2.0;
        }
        n.min(if self.steward {
            10.0
        } else {
            20.0 + 7.0 * self.persona.war
        })
    }

    /// Trains scouts and soldiers.
    pub(super) fn recruit(&mut self) {
        let pop = self.own.population as f32;
        let hall = self
            .mine
            .iter()
            .find(|b| b.kind == BuildingKind::TownCenter && done(b))
            .map(|b| b.id);
        let scouts = self.units.iter().filter(|u| u.kind == UnitKind::Scout).count()
            + self.queued().filter(|k| *k == UnitKind::Scout).count();
        if let Some(hall) = hall
            && scouts == 0
            && !self.steward
            && pop >= 10.0
            && self.stock(Resource::Food) > 80.0
            && self.now < 40 * MINUTE
        {
            self.train(hall, UnitKind::Scout, false);
        }

        let coming: Vec<UnitKind> = (self.queued()).filter(|k| k.is_military() && !k.is_ship()).collect();
        let squads = self.soldiers().filter(|u| u.kind != UnitKind::Scout).count() + coming.len();
        if squads as f32 + 1.0 > self.army_goal() || coming.len() >= 3 {
            return;
        }
        let danger = self.alarmed() || self.at_war();
        let broke = self.stock(Resource::Gold) < 40.0 && self.rate(Resource::Gold) < 3.0;
        let hungry = self.stock(Resource::Food) < pop * 1.5;
        if pop < 14.0 || broke || hungry && !danger {
            return;
        }
        let count = |f: &dyn Fn(UnitClass) -> bool| {
            (self.soldiers().map(|u| u.kind))
                .chain(coming.iter().copied())
                .filter(|k| *k != UnitKind::Scout && f(k.def().class))
                .count() as f32
        };
        let all = squads.max(1) as f32;
        // The richer the realm, the less it haggles over good soldiers.
        let thrift = 1.0 - (self.stock(Resource::Gold) / 1500.0).min(0.65);
        let mut best: Option<(f32, BuildingId, UnitKind)> = None;
        for b in self.mine.iter().filter(|b| done(b)) {
            let Some(d) = &b.detail else { continue };
            if d.queue.len() >= 2 {
                continue;
            }
            for &k in b.kind.def().trains {
                let def = k.def();
                if !k.is_military()
                    || k.is_ship()
                    || k == UnitKind::Scout
                    || !def.tech.is_none_or(|t| self.knows(t))
                    || !self.affords(def.cost)
                    || self.rate(Resource::Gold) < def.upkeep - 1.0 && self.stock(Resource::Gold) < 60.0 * def.upkeep
                {
                    continue;
                }
                // Strength for the money, in a healthy mix.
                let price: f32 =
                    def.cost.iter().map(|(r, a)| a * self.prices[r.index()]).sum::<f32>() + def.upkeep * 12.0;
                let mix = match def.class {
                    UnitClass::Ranged => 1.5 - 1.4 * count(&|c| c == UnitClass::Ranged) / all,
                    UnitClass::Cavalry => 1.2 - 2.5 * count(&|c| c == UnitClass::Cavalry) / all,
                    UnitClass::Siege if self.at_war() => 2.6 - 9.0 * count(&|c| c == UnitClass::Siege) / all,
                    // Warlike rulers keep a few engines ready.
                    UnitClass::Siege if self.persona.war > 1.1 && all > 7.0 => {
                        1.1 - 12.0 * count(&|c| c == UnitClass::Siege) / all
                    }
                    UnitClass::Siege => 0.0,
                    _ => 1.4 - 0.9 * count(&|c| matches!(c, UnitClass::Infantry | UnitClass::Spear)) / all,
                };
                let hasty = if k == UnitKind::Militia && !danger { 0.55 } else { 1.0 };
                let value = strength(k).powf(1.6) / price.powf(thrift) * mix * hasty;
                if mix > 0.05 && best.is_none_or(|b| value > b.0) {
                    best = Some((value, b.id, k));
                }
            }
        }
        if let Some((_, building, unit)) = best {
            self.train(building, unit, false);
        }
    }

    /// Sends scouts out into the unknown.
    pub(super) fn scouting(&mut self) {
        let idle: Vec<UnitId> = self
            .units
            .iter()
            .filter(|u| u.kind == UnitKind::Scout && u.activity == UnitActivity::Idle)
            .map(|u| u.id)
            .collect();
        if !idle.is_empty() && self.mem.take(Chore::Scout, self.now, 20 * SECOND) {
            self.out.push(Command::AutoExplore { units: idle, on: true });
        }
    }

    /// Plans and leads attacks on raider camps and enemy towns, and brings the army home afterwards.
    pub(super) fn campaign(&mut self) {
        // Whoever cannot walk there is of no use.
        let post = self.mem.mission.map_or(self.capital(), |m| m.at.center());
        let army: Vec<(UnitId, Pos, UnitActivity)> = self
            .soldiers()
            .filter(|u| u.kind != UnitKind::Scout && self.walkable(u.pos, post) && !self.booked(u.id))
            .map(|u| (u.id, u.pos, u.activity))
            .collect();
        if army.is_empty() {
            self.mem.mission = None;
            return;
        }
        let force = self.army_power();
        let invaded = self.mem.alarm.is_some_and(|(_, t)| self.now < t + 15 * SECOND);
        if invaded {
            return;
        }
        if let Some(m) = self.mem.mission {
            // Those who sailed are on their own.
            let there = total((self.soldiers()).filter(|u| army.iter().any(|a| a.0 == u.id)));
            if !self.still_worth_it(&m, if there < force { there } else { force }) {
                self.mem.mission = None;
                self.mem.pause(Chore::Mission, self.now + 2 * MINUTE);
                self.go_home(&army);
                return;
            }
            self.advance(m, &army);
            return;
        }
        let ready = self.mem.voyage.is_none() && self.mem.take(Chore::Mission, self.now, 25 * SECOND);
        if ready && let Some((goal, at)) = self.pick_mission(force) {
            if let Goal::Siege(on, hall) = goal
                && self.by_sea(at)
            {
                self.invade(on, hall, at);
                return;
            }
            let m = Mission {
                goal,
                at,
                since: self.now,
                force,
                marching: false,
            };
            self.mem.mission = Some(m);
            self.advance(m, &army);
            return;
        }
        if self.mem.take(Chore::Muster, self.now, 15 * SECOND) {
            self.go_home(&army);
        }
    }

    /// Whether to come by ship: when there is no other way, and in some wars to surprise a town near the coast.
    fn by_sea(&self, at: TilePos) -> bool {
        let coast = || (self.sim.land.disc(at.center(), COASTAL)).any(|p| self.sim.land.open_water(p));
        // One decision for each war, or sooner or later everyone would sail.
        let bold = self.mem.war.is_some_and(|w| chance(self.me, w.1) < 0.5);
        !self.walkable(self.capital(), at.center()) || bold && self.has_transport() && coast()
    }

    /// Puts the best of the army aboard whatever transports there are.
    fn invade(&mut self, on: CivId, hall: BuildingId, at: TilePos) {
        let home = self.capital();
        let mut best: Vec<(f32, UnitId)> = (self.soldiers())
            .filter(|u| u.kind != UnitKind::Scout && self.walkable(u.pos, home))
            .map(|u| (power(u), u.id))
            .collect();
        best.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        // A boatload of heroes at least; a few militia would only be fed to the towers.
        let boatload: f32 = best.iter().take(6).map(|b| b.0).sum();
        if boatload < 5.0 || !self.has_transport() {
            return;
        }
        let squads = best.into_iter().map(|b| b.1).collect();
        self.set_sail(sea::Purpose::Siege(on, hall), at, squads);
    }

    /// The landing party goes to work.
    pub(super) fn lay_siege(&mut self, on: CivId, hall: BuildingId, at: TilePos) {
        let there: Vec<&UnitView> = (self.soldiers())
            .filter(|u| self.walkable(u.pos, at.center()))
            .collect();
        self.mem.mission = Some(Mission {
            goal: Goal::Siege(on, hall),
            at,
            since: self.now,
            force: total(there.iter().copied()),
            marching: true,
        });
    }

    fn pick_mission(&self, force: f32) -> Option<(Goal, TilePos)> {
        // The enemy we are at war with comes first, weakest and nearest town.
        let hall = self.capital();
        let enemy = |c: CivId| self.civ(c).is_some_and(|c| c.relation == Relation::War);
        let siege = (self.mem.places.iter())
            .filter(|(_, p)| p.kind == BuildingKind::TownCenter && enemy(p.owner))
            .map(|(id, p)| (*id, *p, self.home_dist(p.at.center()) + p.at.center().dist(hall) * 0.2))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((id, p, _)) = siege {
            let guard = total(self.foes.iter().filter(|u| u.owner == Some(p.owner)));
            if force >= 5.0 && force > guard * 1.15 {
                return Some((Goal::Siege(p.owner, id), p.at));
            }
            return None;
        }
        // Raider camps within reach, if we can take them comfortably.
        self.sim
            .pois_for(self.me)
            .into_iter()
            .filter(|p| p.kind == PoiKind::RaiderCamp && !p.spent)
            .map(|p| (p.id, p.at, self.home_dist(p.at.center())))
            .filter(|(_, at, _)| self.walkable(hall, at.center()))
            .filter(|(_, at, d)| *d < 55.0 && force > self.guards(*at) * 1.35 + d * 0.02)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(id, at, _)| (Goal::Camp(id), at))
    }

    /// Strength seen around a raider camp, or a guess if nobody is looking.
    fn guards(&self, at: TilePos) -> f32 {
        let seen = total(self.foes.iter().filter(|u| u.pos.dist(at.center()) < 9.0));
        if self.sim.can_see(self.me, at) {
            seen.max(0.5)
        } else {
            // Camps grow with time.
            seen.max(3.2 + (self.now / MINUTE) as f32 * 0.03)
        }
    }

    fn still_worth_it(&self, m: &Mission, force: f32) -> bool {
        if self.now > m.since + 8 * MINUTE || force < m.force * 0.45 {
            return false;
        }
        match m.goal {
            Goal::Camp(id) => {
                let open = (self.sim.pois_for(self.me).iter()).any(|p| p.id == id && !p.spent);
                open && force > self.guards(m.at) * 0.6
            }
            Goal::Siege(on, id) => {
                self.civ(on).is_some_and(|c| c.relation == Relation::War)
                    && (self.mem.places.get(&id)).is_some_and(|p| p.owner == on)
            }
        }
    }

    /// One step of a campaign: gather, march, strike.
    fn advance(&mut self, m: Mission, army: &[(UnitId, Pos, UnitActivity)]) {
        let goal = m.at.center();
        let hall = self.capital();
        // Assemble a little outside the capital on the way to the goal.
        let d = hall.dist(goal).max(1.0);
        let out = (d * 0.35).min(9.0) / d;
        let muster = Pos::new(hall.x + (goal.x - hall.x) * out, hall.y + (goal.y - hall.y) * out);
        let gathered = army.iter().filter(|u| u.1.dist(muster) < 7.0).count();
        let late = self.now > m.since + 45 * SECOND;
        if !m.marching {
            if gathered * 4 >= army.len() * 3 || late {
                if let Some(m) = &mut self.mem.mission {
                    m.marching = true;
                }
            } else {
                let units: Vec<UnitId> = army
                    .iter()
                    .filter(|u| u.1.dist(muster) > 5.0 && u.2 == UnitActivity::Idle)
                    .map(|u| u.0)
                    .collect();
                if !units.is_empty() {
                    self.out.push(Command::Move {
                        units,
                        to: muster,
                        attack: true,
                    });
                }
                return;
            }
        }
        let busy = |a: UnitActivity| a == UnitActivity::Fighting;
        let close: Vec<UnitId> = army
            .iter()
            .filter(|u| u.1.dist(goal) <= 11.0 && !busy(u.2))
            .map(|u| u.0)
            .collect();
        let far: Vec<UnitId> = army
            .iter()
            .filter(|u| u.1.dist(goal) > 11.0 && u.2 == UnitActivity::Idle)
            .map(|u| u.0)
            .collect();
        if !far.is_empty() {
            self.out.push(Command::Move {
                units: far,
                to: goal,
                attack: true,
            });
        }
        if close.is_empty() {
            return;
        }
        match m.goal {
            Goal::Siege(on, hall) => {
                // Clear defenders and towers first; the town hall falls last.
                let guarded = self
                    .foes
                    .iter()
                    .any(|u| u.kind.is_military() && u.pos.dist(goal) < 10.0);
                let tower = self
                    .theirs
                    .iter()
                    .filter(|b| b.owner == on && b.kind == BuildingKind::Watchtower)
                    .filter(|b| center(b.kind, b.at).dist(goal) < 10.0)
                    .min_by_key(|b| b.id)
                    .map(|b| b.id);
                if guarded {
                    self.out.push(Command::Move {
                        units: close,
                        to: goal,
                        attack: true,
                    });
                } else {
                    self.out.push(Command::AttackBuilding {
                        units: close,
                        target: tower.unwrap_or(hall),
                    });
                }
            }
            Goal::Camp(_) => {
                let idle: Vec<UnitId> = army
                    .iter()
                    .filter(|u| close.contains(&u.0) && u.2 == UnitActivity::Idle && u.1.dist(goal) > 1.5)
                    .map(|u| u.0)
                    .collect();
                if !idle.is_empty() {
                    self.out.push(Command::Move {
                        units: idle,
                        to: goal,
                        attack: true,
                    });
                }
            }
        }
    }

    /// Off-duty soldiers camp by the capital, on the side trouble tends to come from.
    fn go_home(&mut self, army: &[(UnitId, Pos, UnitActivity)]) {
        let hall = self.capital();
        let post = match self.mem.alarm {
            Some((p, _)) => {
                let d = hall.dist(p.center()).max(1.0);
                let k = 6.5 / d;
                Pos::new(
                    hall.x + (p.center().x - hall.x) * k,
                    hall.y + (p.center().y - hall.y) * k,
                )
            }
            None => Pos::new(hall.x, hall.y + 7.5),
        };
        let units: Vec<UnitId> = army
            .iter()
            .filter(|u| u.2 == UnitActivity::Idle && u.1.dist(post) > 9.0)
            .map(|u| u.0)
            .collect();
        if !units.is_empty() {
            self.out.push(Command::Move {
                units,
                to: post,
                attack: true,
            });
        }
    }
}
