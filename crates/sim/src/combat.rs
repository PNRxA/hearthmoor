//! Targets, blows and their consequences: deaths, fires, captured towns and fallen realms.

use crate::folk::Fate;
use crate::land::gap;
use crate::mods::{TempKind, mult};
use crate::naval::can_strike;
use crate::*;
use hm_words::say;

pub(crate) struct Hit {
    attacker: Option<UnitId>,
    owner: Option<CivId>,
    target: Target,
    /// Before armour and class.
    damage: f32,
    class: UnitClass,
    pierce: bool,
    melee: bool,
}

/// Ticks between searches for a way to a target that could not be reached.
const BALK: u64 = 20;

/// How far defenders stray from their post before turning back.
fn leash(s: Stance) -> f32 {
    match s {
        Stance::Aggressive => 18.0,
        Stance::Defensive => 8.0,
        Stance::HoldGround => 0.5,
    }
}

impl Sim {
    pub(crate) fn refresh_war(&mut self) {
        let n = self.civs.len();
        self.war.clear();
        self.war.resize(n * n, false);
        for (&(a, b), p) in &self.pacts {
            if p.relation == Relation::War {
                let (a, b) = (usize::from(a), usize::from(b));
                self.war[a * n + b] = true;
                self.war[b * n + a] = true;
            }
        }
    }

    /// Whether `a` may strike `b` on sight. `None` stands for raiders.
    pub(crate) fn hostile(&self, a: Option<CivId>, b: Option<CivId>) -> bool {
        match (a, b) {
            (None, None) => false,
            (Some(_), None) => true,
            (None, Some(b)) => {
                let c = &self.civs[usize::from(b.0)];
                c.protected_until <= self.tick || c.provoked_until > self.tick
            }
            (Some(a), Some(b)) => self.war[usize::from(a.0) * self.civs.len() + usize::from(b.0)],
        }
    }

    /// Position of a target that still exists and may be struck by `owner`, with the distance to its edge.
    fn sight_target(&self, owner: Option<CivId>, from: Pos, t: Target) -> Option<(Pos, f32)> {
        match t {
            Target::Unit(id) => {
                let u = self.units.get(id.0)?;
                let seen = owner.is_none_or(|o| self.can_see(o, u.pos.tile()));
                (u.hp > 0.0 && seen && self.hostile(owner, u.owner)).then(|| (u.pos, u.pos.dist(from)))
            }
            Target::Building(id) => {
                let b = self.buildings.get(id.0)?;
                self.hostile(owner, Some(b.owner))
                    .then(|| (b.center(), gap(from, b.at, b.size())))
            }
        }
    }

    pub(crate) fn pick_target(&mut self, i: usize) {
        let u = &self.units[i];
        let def = u.def();
        if def.attack <= 0.0 {
            return;
        }
        let (owner, pos, post) = (u.owner, u.pos, u.post);
        let calm = self.tick < u.calm_until && u.target.is_none_or(|t| self.sight_target(owner, pos, t).is_some());
        if calm {
            return;
        }
        if let Order::Attack(t) = u.order {
            let alive = self.sight_target(owner, pos, t).is_some();
            let u = &mut self.units[i];
            if alive {
                u.target = Some(t);
            } else {
                u.target = None;
                u.order = Order::Idle;
                u.post = u.pos;
                u.path.clear();
            }
            return;
        }
        let marching = matches!(u.order, Order::Move { attack: true, .. });
        let resolved = matches!(u.order, Order::Move { .. } | Order::Board(_) | Order::Land { .. });
        let may_fight = u.kind.is_military() && (marching || !resolved);
        if !may_fight {
            self.units[i].target = None;
            return;
        }
        let reach = def.range + 0.4;
        let radius = match u.stance {
            _ if marching => def.vision.min(7.0).max(reach),
            Stance::Aggressive => def.vision.max(reach),
            Stance::Defensive => 5.0f32.max(reach),
            Stance::HoldGround => reach,
        };
        let limit = if marching {
            f32::INFINITY
        } else {
            leash(u.stance) + def.range
        };
        let in_reach = |p: Pos, d: f32| d <= reach || p.dist(post) <= limit;
        if let Some(t) = u.target
            && let Some((p, d)) = self.sight_target(owner, pos, t)
            && d <= radius + 3.0
            && in_reach(p, d)
        {
            // Stay on a living target, but let siege crews and marchers prefer people over walls.
            if matches!(t, Target::Unit(_)) || def.class == UnitClass::Siege {
                return;
            }
        }
        let mut best: Option<(f32, Target)> = None;
        for j in self.cells.near(pos, radius) {
            let e = &self.units[j];
            let d = e.pos.dist(pos);
            if d > radius
                || !in_reach(e.pos, d)
                || !self.hostile(owner, e.owner)
                || !can_strike(u.kind, e.kind.is_ship())
            {
                continue;
            }
            if owner.is_some_and(|o| !self.can_see(o, e.pos.tile())) {
                continue;
            }
            // Prefer whoever can hit back, and whoever this class is good against.
            let mut score = d / def.class.versus(e.def().class);
            if !e.kind.is_military() {
                score += 3.0;
            }
            if def.class == UnitClass::Siege {
                score += 6.0;
            }
            if best.is_none_or(|(b, _)| score < b) {
                best = Some((score, Target::Unit(e.id)));
            }
        }
        // Buildings are for attackers, not for a garrison minding its own business.
        if def.class.versus_buildings() > 0.0
            && (marching || u.stance == Stance::Aggressive)
            && (best.is_none() || def.class == UnitClass::Siege)
        {
            for b in self.buildings.iter() {
                let d = gap(pos, b.at, b.size());
                if d > radius || !self.hostile(owner, Some(b.owner)) || !in_reach(b.center(), d) {
                    continue;
                }
                // Walls only matter when they are the thing in the way.
                let dull = matches!(b.kind, BuildingKind::Wall | BuildingKind::Gate) && d > 1.6;
                let score = d + if dull { 20.0 } else { 0.0 };
                if best.is_none_or(|(b, _)| score < b) {
                    best = Some((score, Target::Building(b.id)));
                }
            }
        }
        let u = &mut self.units[i];
        let had = u.target.is_some();
        u.target = best.map(|b| b.1);
        if u.target.is_none() && had {
            // Pick up where it left off.
            u.path.clear();
            match u.order {
                Order::Move { to, .. } => self.send(i, to),
                Order::Idle | Order::Return if pos.dist(post) > 1.5 => {
                    u.order = Order::Return;
                    self.send(i, post);
                }
                _ => {}
            }
        }
    }

    /// Strikes or chases the current target. Returns false if there is none and the unit should just walk.
    pub(crate) fn fight(&mut self, i: usize, hits: &mut Vec<Hit>) -> bool {
        let u = &self.units[i];
        let Some(target) = u.target else { return false };
        let (who, owner, pos, def) = (u.mover(), u.owner, u.pos, u.def());
        let Some((at, dist)) = self.sight_target(owner, pos, target) else {
            self.pick_target(i);
            return self.units[i].want.is_some();
        };
        let bonus = owner.map_or(0.0, |o| self.civs[usize::from(o.0)].mods.attack) + self.heroes.attack(u.id);
        let tick = self.tick;
        // Melee units reach across the gap between a tile centre and a wall.
        let reach = def.range
            + if matches!(target, Target::Building(_)) {
                0.35
            } else {
                0.1
            };
        if dist <= reach {
            let u = &mut self.units[i];
            u.path.clear();
            u.want = None;
            if u.cooldown > 0 {
                return true;
            }
            u.cooldown = (def.attack_secs * TICKS_PER_SECOND as f32) as u16;
            // A charge needs a run-up of about two seconds.
            let charge = if def.class == UnitClass::Cavalry && u.run >= 18 {
                1.6
            } else {
                1.0
            };
            let vigour = 0.55 + 0.45 * u.hp;
            let damage = def.attack * mult(bonus) * (1.0 + 0.1 * f32::from(u.rank())) * vigour * charge;
            u.last_fight = tick;
            u.shown_target = Some(at);
            let melee = def.range < 2.0;
            // Broadsides break walls as well as any siege engine.
            let siege = def.class == UnitClass::Siege || u.kind == UnitKind::Frigate;
            let class = match target {
                Target::Building(_) if siege => UnitClass::Siege,
                _ => def.class,
            };
            let hit = Hit {
                attacker: Some(u.id),
                owner,
                target,
                damage,
                class,
                pierce: def.pierce,
                melee,
            };
            hits.push(hit);
            if !melee {
                self.fx(
                    pos,
                    Fx::Shot {
                        from: pos,
                        to: at,
                        siege,
                    },
                );
                if siege {
                    self.splash(owner, self.units[i].id, target, at, damage, hits);
                }
            }
            return true;
        }
        let u = &self.units[i];
        if u.stance == Stance::HoldGround && !matches!(u.order, Order::Attack(_) | Order::Move { .. }) {
            return false;
        }
        if dist < 4.0 && matches!(target, Target::Unit(_)) && self.clear_line(who, pos, at) {
            let u = &mut self.units[i];
            u.want = None;
            u.path.clear();
            u.path.push(at);
            u.heading = at;
        } else if u.want.is_none() && (u.path.is_empty() || u.heading.dist(at) > 2.0) {
            if u.path.is_empty() && tick < u.balked_until {
                return true;
            }
            self.send(i, at);
        }
        // Out of path, a search is under way; if it leads no closer, `break_through` decides.
        if !self.units[i].path.is_empty() {
            self.follow_path(i);
        }
        true
    }

    /// As close to the target as the ground allows: strike whatever stands in the way, or give up for a while.
    pub(crate) fn break_through(&mut self, i: usize) {
        let u = &self.units[i];
        let (owner, pos, order, beyond) = (u.owner, u.pos, u.order, u.target);
        let obstacle = (self.buildings.iter())
            .filter(|b| u.def().class.versus_buildings() > 0.0 && self.hostile(owner, Some(b.owner)))
            .map(|b| (gap(pos, b.at, b.size()), b.id))
            .filter(|(d, id)| *d < 2.5 && Some(Target::Building(*id)) != beyond)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let u = &mut self.units[i];
        u.calm_until = self.tick + if obstacle.is_some() { 100 } else { 40 };
        u.balked_until = self.tick + BALK;
        u.target = obstacle.map(|(_, b)| Target::Building(b));
        match order {
            _ if u.target.is_some() => {}
            Order::Move { to, .. } => self.send(i, to),
            Order::Attack(_) => {
                u.order = Order::Idle;
                u.post = pos;
            }
            _ => {}
        }
    }

    /// Boulders do not care who else is standing there.
    fn splash(&self, owner: Option<CivId>, by: UnitId, main: Target, at: Pos, damage: f32, hits: &mut Vec<Hit>) {
        for j in self.cells.near(at, 1.5) {
            let e = &self.units[j];
            if e.pos.dist(at) <= 1.5 && Target::Unit(e.id) != main && self.hostile(owner, e.owner) {
                hits.push(Hit {
                    attacker: Some(by),
                    owner,
                    target: Target::Unit(e.id),
                    damage: damage * 0.4,
                    class: UnitClass::Siege,
                    pierce: false,
                    melee: false,
                });
            }
        }
    }

    /// Watchtowers and town halls defend themselves.
    pub(crate) fn towers_step(&mut self, hits: &mut Vec<Hit>) {
        for i in 0..self.buildings.len() {
            let b = &mut self.buildings[i];
            let (range, damage, wait) = match b.kind {
                BuildingKind::Watchtower => (b.def().radius, 13.0, 15),
                BuildingKind::TownCenter => (6.5, 12.0, 18),
                _ => continue,
            };
            b.cooldown = b.cooldown.saturating_sub(1);
            if !b.active() || b.cooldown > 0 || !(self.tick + u64::from(b.id.0)).is_multiple_of(3) {
                continue;
            }
            let b = &self.buildings[i];
            let (pos, owner) = (b.center(), b.owner);
            let age = self.civs[usize::from(owner.0)].age.index() as f32;
            let foe = (self.cells.near(pos, range + 1.0))
                .map(|j| &self.units[j])
                .filter(|e| self.hostile(Some(owner), e.owner))
                .map(|e| (gap(e.pos, b.at, b.size()), e.id, e.pos))
                .filter(|e| e.0 <= range)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, id, at)) = foe {
                hits.push(Hit {
                    attacker: None,
                    owner: Some(owner),
                    target: Target::Unit(id),
                    damage: damage * (1.0 + 0.25 * age),
                    class: UnitClass::Ranged,
                    pierce: false,
                    melee: false,
                });
                self.buildings[i].cooldown = wait;
                self.fx(
                    pos,
                    Fx::Shot {
                        from: pos,
                        to: at,
                        siege: false,
                    },
                );
            }
        }
    }

    pub(crate) fn apply_hits(&mut self, hits: Vec<Hit>) {
        for h in hits {
            match h.target {
                Target::Unit(id) => self.hit_unit(&h, id),
                Target::Building(id) => self.hit_building(&h, id),
            }
        }
    }

    fn reward(&mut self, attacker: Option<UnitId>, xp: f32) {
        if let Some(u) = attacker.and_then(|a| self.units.get_mut(a.0)) {
            u.xp = (u.xp + xp).min(5000.0);
        }
    }

    fn hit_unit(&mut self, h: &Hit, id: UnitId) {
        let Some(i) = self.units.index(id.0) else { return };
        let v = &self.units[i];
        let tile = self.tile(v.pos.tile());
        let cover = match tile.terrain {
            _ if tile.feature.is_tree() && !h.melee => 0.75,
            Terrain::Hills => 0.85,
            Terrain::Marsh => 1.1,
            _ => 1.0,
        };
        let armor = v.def().armor * if h.pierce { 0.3 } else { 1.0 };
        let raw = h.damage * h.class.versus(v.def().class) * cover;
        let damage = (raw - armor).max(raw * 0.25);
        let hp_mod = v.owner.map_or(0.0, |o| self.civs[usize::from(o.0)].mods.hp) + self.heroes.hp(id);
        let full = v.full_hp(hp_mod);
        let tick = self.tick;
        // Can it answer whoever did this?
        let armed = (h.attacker.and_then(|a| self.units.get(a.0)))
            .is_some_and(|a| can_strike(self.units[i].kind, a.kind.is_ship()));
        let v = &mut self.units[i];
        v.hp -= damage / full;
        v.last_fight = tick;
        let (owner, pos, kind, dead) = (v.owner, v.pos, v.kind, v.hp <= 0.0);
        // Idle soldiers answer whoever hurt them.
        if v.target.is_none()
            && armed
            && v.kind.is_military()
            && matches!(v.order, Order::Idle | Order::Return)
            && v.stance != Stance::HoldGround
        {
            v.target = h.attacker.map(Target::Unit);
        }
        self.reward(h.attacker, damage.min(full));
        if owner.is_none()
            && let Some(c) = h.owner
            && self.picked_a_fight(h.attacker, c)
        {
            self.civs[usize::from(c.0)].provoked_until = tick + 300;
        }
        if dead {
            self.reward(h.attacker, 25.0);
            self.kill_unit(id, h.owner);
        } else if let Some(o) = owner {
            let text = say!("Under attack: {unit}!", unit = kind.word());
            self.nag(o, Nag::UnderAttack, 30, NoticeKind::Danger, text, Some(pos.tile()));
        }
    }

    /// Towers, and soldiers defending their own land unbidden, do not count as provoking raiders.
    fn picked_a_fight(&self, attacker: Option<UnitId>, civ: CivId) -> bool {
        let Some(u) = attacker.and_then(|a| self.units.get(a.0)) else {
            return false;
        };
        let ordered = matches!(u.order, Order::Attack(_) | Order::Move { attack: true, .. });
        ordered || self.tile(u.pos.tile()).owner != Some(civ)
    }

    pub(crate) fn kill_unit(&mut self, id: UnitId, by: Option<CivId>) {
        let Some(u) = self.units.remove(id.0) else { return };
        let mut back = 0;
        self.fx(
            u.pos,
            Fx::UnitDied {
                at: u.pos,
                kind: u.kind,
            },
        );
        let at = Some(u.pos.tile());
        if let Some(r) = u.route {
            self.routes.remove(r.0);
        }
        if u.kind.trades() {
            let ship = u.kind.is_ship();
            if let Some(b) = by {
                let gold = if ship { 60.0 } else { 30.0 };
                self.civs[usize::from(b.0)].gain(Resource::Gold, gold);
                self.tell(
                    b,
                    NoticeKind::Good,
                    if ship {
                        say!("You plundered a trade ship for {gold} gold.", gold)
                    } else {
                        say!("You plundered a caravan for {gold} gold.", gold)
                    },
                    at,
                );
            }
            if let Some(o) = u.owner {
                let text = if ship {
                    say!("One of your trade ships was lost at sea.")
                } else {
                    say!("One of your caravans was lost on the road.")
                };
                self.nag(o, Nag::CaravanLost, 20, NoticeKind::Danger, text, at);
            }
        } else if let Some(o) = u.owner {
            // Close to home, half of a beaten squad limps back to its families.
            if self.tile(u.pos.tile()).owner == Some(o) {
                back = u.crew() / 2;
                self.civs[usize::from(o.0)].pop += back;
            }
            if u.cargo.is_empty() {
                let text = if u.kind.is_ship() {
                    say!("Lost at sea: {ship}.", ship = u.kind.word())
                } else {
                    say!("Fallen: {unit}.", unit = u.kind.word())
                };
                self.nag(o, Nag::UnitLost, 15, NoticeKind::Danger, text, at);
            } else {
                // Too grave to be swallowed by an earlier, smaller loss.
                let text = say!(u.cargo.len() => "Lost at sea with a squad aboard: {ship}.", "Lost at sea with {n} squads aboard: {ship}.", ship = u.kind.word());
                self.tell(o, NoticeKind::Danger, text, at);
            }
        }
        self.folk.end(&u, Fate::Fell, back);
        self.squad_fell(&u);
        if u.kind == UnitKind::PirateShip
            && let Some(b) = by
        {
            self.civs[usize::from(b.0)].gain(Resource::Gold, 40.0);
            self.tell(
                b,
                NoticeKind::Good,
                say!("Pirate ship sunk! You fished 40 gold out of the wreck."),
                at,
            );
        }
        if u.kind == UnitKind::Warlord
            && let Some(b) = by
        {
            self.civs[usize::from(b.0)].gain(Resource::Gold, 60.0);
            let text = say!(
                "{name} has slain a raider warlord!",
                name = self.civs[usize::from(b.0)].name
            );
            self.notice(Audience::Seen(u.pos), NoticeKind::Good, text, at);
        }
    }

    fn hit_building(&mut self, h: &Hit, id: BuildingId) {
        let Some(b) = self.buildings.get_mut(id.0) else { return };
        let owner = b.owner;
        let walls = self.civs[usize::from(owner.0)].mods.walls;
        let full = b.full_hp(walls);
        let damage = h.damage * h.class.versus_buildings();
        b.hp -= damage / full;
        b.last_hit = self.tick;
        b.repairing = false;
        let (kind, at, hp) = (b.kind, b.at, b.hp);
        let burns = hp < 0.6 && !matches!(kind, BuildingKind::Wall | BuildingKind::Gate) && b.done;
        if burns && b.burning == 0 && self.rng.chance(0.06) {
            b.burning = 25;
        }
        self.reward(h.attacker, damage.min(full) * 0.3);
        if h.owner.is_none() {
            self.loot(owner, damage * 0.12);
        }
        if hp <= 0.0 {
            if kind == BuildingKind::TownCenter {
                let done = self.buildings.get(id.0).is_some_and(|b| b.done);
                if done && !h.melee {
                    // Only boots on the ground can take a town.
                    if let Some(b) = self.buildings.get_mut(id.0) {
                        b.hp = 0.01;
                    }
                } else if done {
                    self.take_town(id, h.owner);
                } else {
                    self.destroy(id, h.owner);
                }
            } else {
                self.destroy(id, h.owner);
            }
        } else {
            let text = say!("Under attack: {building}!", building = kind.word());
            self.nag(owner, Nag::UnderAttack, 30, NoticeKind::Danger, text, Some(at));
        }
    }

    /// Raiders carry off goods worth about `value` gold.
    fn loot(&mut self, from: CivId, value: f32) {
        let r = Resource::ALL[self.rng.below(Resource::COUNT)];
        let civ = &mut self.civs[usize::from(from.0)];
        let most = civ.has(r) * 0.03;
        civ.take(r, (value / r.base_price()).min(most));
    }

    /// A building is lost for good.
    pub(crate) fn destroy(&mut self, id: BuildingId, by: Option<CivId>) {
        let Some(b) = self.remove_building(id) else { return };
        self.folk.lose(b.owner, id);
        self.shelf_lost(b.owner, id);
        self.fx(b.center(), Fx::Destroyed { at: b.at, kind: b.kind });
        let civ = &mut self.civs[usize::from(b.owner.0)];
        // Most residents get out in time.
        let lost = (b.residents / 4).min(civ.pop.saturating_sub(4));
        civ.pop -= lost;
        if b.kind.is_wonder() && b.done {
            let text = say!(
                "A wonder has been destroyed: {wonder}. The world is poorer for it.",
                wonder = b.kind.word()
            );
            self.notice(Audience::All, NoticeKind::Epic, text, Some(b.at));
        } else if !matches!(b.kind, BuildingKind::Wall) {
            let text = say!("Destroyed: {building}.", building = b.kind.word());
            self.tell(b.owner, NoticeKind::Danger, text, Some(b.at));
        }
        if let Some(by) = by {
            let loot = b.def().cost.iter().map(|(r, a)| a * r.base_price()).sum::<f32>() * 0.2;
            self.civs[usize::from(by.0)].gain(Resource::Gold, loot);
        }
        if b.is_town() {
            self.fall_if_homeless(b.owner);
        }
    }

    /// Ends a realm without a single town hall, not even an unfinished one. Settlers on the road do not save it.
    fn fall_if_homeless(&mut self, civ: CivId) {
        let home = self.buildings.iter().any(|b| b.owner == civ && b.is_town());
        if !home && self.living(civ).is_some() {
            self.fall(civ);
        }
    }

    /// The town hall fell to soldiers on foot: a realm takes it over, raiders sack it.
    pub(crate) fn take_town(&mut self, id: BuildingId, by: Option<CivId>) {
        let Some(b) = self.buildings.get(id.0) else { return };
        let (loser, at, pos) = (b.owner, b.at, b.center());
        let town = b.name.clone().unwrap_or_default();
        let l = usize::from(loser.0);
        let Some(winner) = by else {
            let civ = &mut self.civs[l];
            for r in Resource::ALL {
                let part = civ.has(*r) * 0.25;
                civ.take(*r, part);
            }
            civ.pop -= (civ.pop / 6).min(civ.pop.saturating_sub(6));
            civ.set_temp(TempKind::Pillaged, self.tick + TICKS_PER_DAY);
            if let Some(b) = self.buildings.get_mut(id.0) {
                b.hp = 0.35;
                b.burning = 0;
            }
            // Bellies full and sacks heavy, they go home.
            for u in self.units.iter_mut() {
                if let Some(r) = &mut u.raider
                    && u.pos.dist(pos) < 25.0
                {
                    r.phase = RaidPhase::Home;
                    u.target = None;
                    u.path.clear();
                    u.order = Order::Idle;
                }
            }
            let text = say!(
                "Raiders have sacked {town} and made off with a quarter of your stores!",
                town
            );
            self.tell(loser, NoticeKind::Danger, text, Some(at));
            return;
        };

        let w = usize::from(winner.0);
        let spoils: Vec<BuildingId> = (self.buildings.iter())
            .filter(|b| b.owner == loser && (b.id == id || b.town == id))
            .map(|b| b.id)
            .collect();
        let mut moved = 0;
        let mut taken: Vec<BuildingId> = Vec::new();
        for s in spoils {
            let Some(b) = self.buildings.get_mut(s.0) else { continue };
            if !b.done && s != id {
                self.remove_building(s);
                continue;
            }
            moved += b.residents;
            b.owner = winner;
            b.hp = b.hp.clamp(0.35, 1.0);
            b.burning = 0;
            b.repairing = false;
            b.queue.clear();
            b.train = 0.0;
            b.rally = None;
            b.wanted = None;
            b.workers = 0;
            b.stall = None;
            taken.push(s);
        }
        let moved = moved.min(self.civs[l].pop);
        self.civs[l].pop -= moved;
        self.civs[w].pop += moved * 7 / 10;
        for r in Resource::ALL {
            let part = self.civs[l].has(*r) * 0.2;
            self.civs[l].take(*r, part);
            self.civs[w].gain(*r, part);
        }
        for c in [l, w] {
            self.civs[c].mods_dirty = true;
        }
        self.reassign_towns(loser);
        self.reassign_towns(winner);
        self.land_dirty = true;
        self.roads_dirty = true;
        let (victor, victim) = (self.civs[w].name.clone(), self.civs[l].name.clone());
        let text = say!("{victor} has captured {town} from {victim}!", victor, town, victim);
        self.notice(Audience::All, NoticeKind::Epic, text, Some(at));
        self.chronicle(
            Some(winner),
            ChronicleKind::Conquest,
            say!("{victor} captured {town} from {victim}.", victor, town, victim),
        );
        self.folk_captured(l, w, id, &taken);
        self.shift_opinion(loser, winner, -30.0);
        self.fall_if_homeless(loser);
    }

    /// The end of a realm. What is left of it scatters to the winds. Public only for the server's tests.
    #[doc(hidden)]
    pub fn fall(&mut self, civ: CivId) {
        let c = usize::from(civ.0);
        self.civs[c].fallen = true;
        self.civs[c].pop = 0;
        self.civs[c].dilemma = None;
        self.civs[c].life.governors.clear();
        self.civs[c].life.candidates.clear();
        self.civs[c].life.cloak.agents.clear();
        let doomed: Vec<BuildingId> = (self.buildings.iter())
            .filter(|b| b.owner == civ)
            .map(|b| b.id)
            .collect();
        for id in doomed {
            self.remove_building(id);
        }
        let units: Vec<UnitId> = (self.units.iter())
            .filter(|u| u.owner == Some(civ))
            .map(|u| u.id)
            .collect();
        for id in units {
            self.units.remove(id.0);
        }
        let routes: Vec<RouteId> = (self.routes.iter()).filter(|r| r.civ == civ).map(|r| r.id).collect();
        for id in routes {
            self.end_route(id);
        }
        let offers: Vec<OfferId> = (self.offers.iter())
            .filter(|o| o.from == civ || o.to == civ)
            .map(|o| o.id)
            .collect();
        for id in offers {
            self.offers.remove(id.0);
        }
        self.heroes_fall(civ);
        self.pacts.retain(|(a, b), _| *a != civ.0 && *b != civ.0);
        self.land_dirty = true;
        let text = say!(
            "{name} has fallen. Its people take to the roads.",
            name = self.civs[c].name
        );
        self.chronicle(
            Some(civ),
            ChronicleKind::Fallen,
            say!("{name} fell.", name = self.civs[c].name),
        );
        self.notice(Audience::All, NoticeKind::Epic, text, None);
    }
}
