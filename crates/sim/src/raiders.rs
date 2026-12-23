//! Raider camps: they recruit while left alone, and send raids in proportion to what there is to steal.

use crate::*;
use hm_words::say;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
const MAX_GUARDS: usize = 9;
/// Quiet time between the end of a newcomer's protection and the first raid.
pub(crate) const GRACE: u64 = 3 * MINUTE;
/// Raids give up after this long.
const RAID_TICKS: u64 = 4 * MINUTE;
/// How far raiders will walk for loot.
const RAID_RANGE: f32 = 95.0;

impl Sim {
    pub(crate) fn new_camp(&mut self) -> Camp {
        let (a, b) = (self.rng.range(1.5, 4.0), self.rng.range(6.0, 11.0));
        Camp {
            born: self.tick,
            next_recruit: self.tick + (a * MINUTE as f32) as u64,
            next_raid: self.tick + (b * MINUTE as f32) as u64,
        }
    }

    /// Adds guards to a camp.
    pub(crate) fn garrison(&mut self, camp: PoiId, n: usize) {
        let Some(at) = self.pois.get(camp.0).map(|p| p.at.center()) else {
            return;
        };
        for _ in 0..n {
            let kind = if self.rng.chance(0.35) {
                UnitKind::RaiderArcher
            } else {
                UnitKind::Raider
            };
            self.add_raider(kind, camp, at, RaidPhase::Guard);
        }
    }

    pub(crate) fn add_raider(&mut self, kind: UnitKind, camp: PoiId, at: Pos, phase: RaidPhase) {
        let near = Pos::new(at.x + self.rng.range(-2.0, 2.0), at.y + self.rng.range(-2.0, 2.0));
        let spot = self.on_map(near).and_then(|p| self.open_spot(None, p)).unwrap_or(at);
        let id = self.add_unit(kind, None, spot);
        if let Some(u) = self.units.get_mut(id.0) {
            u.raider = Some(Raider { camp, phase });
        }
    }

    pub(crate) fn raiders_step(&mut self) {
        if !self.tick.is_multiple_of(10) {
            return;
        }
        for i in 0..self.units.len() {
            if self.units[i].raider.is_some() && (self.tick / 10 + i as u64).is_multiple_of(2) {
                self.raider_orders(i);
            }
        }
        // Stragglers whose camp is gone and who made it home.
        let lost: Vec<UnitId> = (self.units.iter())
            .filter(|u| {
                u.raider.is_some_and(|r| {
                    r.phase == RaidPhase::Home && u.path.is_empty() && u.want.is_none() && !self.camp_alive(r.camp)
                })
            })
            .map(|u| u.id)
            .collect();
        for id in lost {
            self.units.remove(id.0);
        }
        // In a world without raiders nobody lives in camps, but a story can still send some.
        if !self.cfg.raiders {
            return;
        }
        for p in 0..self.pois.len() {
            let poi = &self.pois[p];
            let (id, cove) = (poi.id, poi.kind == PoiKind::PirateCove);
            if let Some(camp) = poi.camp.filter(|_| poi.spent.is_none()) {
                if cove {
                    self.cove_step(id, camp);
                } else {
                    self.camp_step(id, camp);
                }
            }
        }
        if self.tick >= self.next_camp {
            self.next_camp = self.tick + 4 * MINUTE;
            self.settle_camp();
            self.settle_cove();
        }
    }

    pub(crate) fn camp_alive(&self, id: PoiId) -> bool {
        self.pois.get(id.0).is_some_and(|p| p.spent.is_none())
    }

    fn camp_step(&mut self, id: PoiId, mut camp: Camp) {
        let guards = (self.units.iter())
            .filter(|u| u.raider.is_some_and(|r| r.camp == id && r.phase == RaidPhase::Guard))
            .count();
        let now = self.tick;
        if now >= camp.next_recruit {
            let age = (now - camp.born) / TICKS_PER_YEAR;
            let cap = (3 + age as usize + self.world_age()).min(MAX_GUARDS);
            if guards < cap {
                self.garrison(id, 1);
            }
            camp.next_recruit = now + (self.rng.range(1.5, 3.0) * MINUTE as f32) as u64;
        }
        if now >= camp.next_raid {
            camp.next_raid = now + (self.rng.range(6.0, 11.0) * MINUTE as f32) as u64;
            self.launch_raid(id);
        }
        if let Some(p) = self.pois.get_mut(id.0) {
            p.camp = Some(camp);
        }
    }

    /// How far along the leading realms are, as an age index.
    pub(crate) fn world_age(&self) -> usize {
        (self.civs.iter().filter(|c| !c.fallen))
            .map(|c| c.age.index())
            .max()
            .unwrap_or(0)
    }

    /// What a realm looks like to a hungry outlaw, in raiders.
    pub(crate) fn temptation(&self, c: usize) -> f32 {
        let civ = &self.civs[c];
        civ.pop as f32 / 22.0 + civ.stock_value() / 1100.0 + civ.age.index() as f32 * 0.8
    }

    fn launch_raid(&mut self, camp: PoiId) {
        let Some(at) = self.pois.get(camp.0).map(|p| p.at.center()) else {
            return;
        };
        let mut best: Option<(f32, usize, f32, Pos)> = None;
        for b in self.buildings.iter().filter(|b| b.is_town() && b.done) {
            let c = usize::from(b.owner.0);
            let d = b.center().dist(at);
            if d > RAID_RANGE
                || self.civs[c].protected_until > self.tick
                || self.tick < self.civs[c].next_raid
                || self.civs[c].pop < 18
            {
                continue;
            }
            let want = self.temptation(c);
            let score = want - d / 14.0;
            if best.is_none_or(|(s, ..)| score > s) {
                best = Some((score, c, want, b.center()));
            }
        }
        let Some((_, c, want, town)) = best else { return };
        // Raiders have no boats.
        let path = self.path_for(None, at, town, units::PATH_NODES);
        if !(path.and_then(|p| p.last().copied())).is_some_and(|end| end.dist(town) < 14.0) {
            return;
        }
        // Nobody suffers two raids at once.
        let busy = (self.units.iter()).any(|u| {
            u.raider
                .is_some_and(|r| matches!(r.phase, RaidPhase::Raid { on, .. } if usize::from(on.0) == c))
        });
        if busy {
            return;
        }
        let civ = CivId(c as u16);
        // Word of easy pickings spreads slowly: the first raid is a single band, and each one after may bring one
        // more, up to what the realm's size can bear. Realms minded by a steward are left mostly in peace.
        let steward = self.civs[c].controller == Controller::Steward;
        let past = self.civs[c].raids as usize;
        let cap = if steward {
            3
        } else {
            (2 + self.civs[c].pop as usize / 25).min(12)
        };
        let might = self.cfg.rules.might;
        let cap = (cap as f32 * might.bands()).ceil() as usize;
        let bold = want * self.rng.range(0.75, 1.15) * if steward { 0.5 } else { 1.0 } * might.bands();
        let n = (bold.round().max(1.0) as usize).min(1 + past).min(cap);
        let rest = self.rng.range(6.0, 10.0) * if steward { 2.0 } else { 1.0 } * might.rest();
        self.civs[c].raids += 1;
        self.civs[c].next_raid = self.tick + (rest * MINUTE as f32) as u64;
        let phase = RaidPhase::Raid {
            on: civ,
            until: self.tick + RAID_TICKS,
        };
        for k in 0..n {
            let kind = match k {
                0 if n >= 8 => UnitKind::Warlord,
                k if k % 3 == 2 => UnitKind::RaiderArcher,
                _ => UnitKind::Raider,
            };
            self.add_raider(kind, camp, at, phase);
        }
        let text = say!(n => "A small band of raiders has been sighted, heading for your lands. Your town hall and a few militia should see them off.",
            "Raiders have been sighted: {n} bands are heading for your lands!");
        let tile = Some(at.tile());
        self.nag(civ, Nag::RaidSighted, 30, NoticeKind::Danger, text, tile);
    }

    fn raider_orders(&mut self, i: usize) {
        let u = &self.units[i];
        let Some(r) = u.raider else { return };
        if u.kind.is_ship() {
            return self.pirate_orders(i, r);
        }
        let idle = matches!(u.order, Order::Idle) && u.target.is_none() && u.want.is_none();
        let pos = u.pos;
        let home = self.pois.get(r.camp.0).map(|p| p.at.center());
        match r.phase {
            RaidPhase::Guard => {
                if !self.camp_alive(r.camp) && idle {
                    self.set_phase(i, RaidPhase::Home);
                }
            }
            RaidPhase::Raid { on, until } => {
                let c = usize::from(on.0);
                let called_off =
                    self.tick > until || self.civs[c].fallen || self.civs[c].protected_until > self.tick || u.hp < 0.25;
                if called_off {
                    self.set_phase(i, RaidPhase::Home);
                    let u = &mut self.units[i];
                    u.target = None;
                    u.order = Order::Idle;
                    u.path.clear();
                } else if idle {
                    let prey = (self.buildings.iter())
                        .filter(|b| b.owner == on && !matches!(b.kind, BuildingKind::Wall | BuildingKind::Gate))
                        .min_by(|a, b| a.center().dist(pos).total_cmp(&b.center().dist(pos)))
                        .map(Building::center);
                    if let Some(to) = prey {
                        let u = &mut self.units[i];
                        u.stance = Stance::Aggressive;
                        u.order = Order::Move { to, attack: true };
                        self.send(i, to);
                    }
                }
            }
            RaidPhase::Home => {
                let Some(home) = home.filter(|_| idle) else { return };
                if pos.dist(home) < 4.0 {
                    self.set_phase(i, RaidPhase::Guard);
                    self.units[i].stance = Stance::Defensive;
                    // The camp only has room for so many: the rest melt into the woods.
                    let guards = (self.units.iter())
                        .filter(|u| {
                            u.raider
                                .is_some_and(|o| o.camp == r.camp && o.phase == RaidPhase::Guard)
                        })
                        .count();
                    if guards > MAX_GUARDS {
                        let id = self.units[i].id;
                        self.retire(id);
                    }
                } else {
                    self.units[i].stance = Stance::HoldGround;
                    self.units[i].order = Order::Move {
                        to: home,
                        attack: false,
                    };
                    self.send(i, home);
                }
            }
        }
    }

    pub(crate) fn set_phase(&mut self, i: usize, phase: RaidPhase) {
        if let Some(r) = &mut self.units[i].raider {
            r.phase = phase;
        }
    }

    /// Marks a raider so that the next sweep removes it.
    pub(crate) fn retire(&mut self, id: UnitId) {
        if let Some(u) = self.units.get_mut(id.0) {
            u.raider = Some(Raider {
                camp: PoiId(u32::MAX),
                phase: RaidPhase::Home,
            });
            u.path.clear();
            u.want = None;
        }
    }

    pub(crate) fn clear_camp(&mut self, p: usize, civ: CivId) {
        let (at, camp) = (self.pois[p].at, self.pois[p].camp);
        self.pois[p].spent = Some(self.tick);
        let c = usize::from(civ.0);
        let years = camp.map_or(0, |k| (self.tick - k.born) / TICKS_PER_YEAR) as f32;
        let cove = self.pois[p].kind == PoiKind::PirateCove;
        let share = if cove { 1.6 } else { 1.0 };
        let gold = ((70.0 + 25.0 * years.min(8.0) + 20.0 * self.world_age() as f32) * share).round();
        self.civs[c].camps_cleared += 1;
        self.civs[c].gain(Resource::Gold, gold);
        self.add_culture(c, 15.0);
        self.coins(at, gold);
        let text = if cove {
            say!(
                "Pirate cove burnt out! You recovered {gold} gold of stolen goods.",
                gold
            )
        } else {
            say!(
                "Raider camp destroyed! You recovered {gold} gold of stolen goods.",
                gold
            )
        };
        self.tell(civ, NoticeKind::Good, text, Some(at));
        // The neighbours sleep better too.
        for o in 0..self.civs.len() {
            let other = CivId(o as u16);
            let near = self.capital(other).is_some_and(|t| t.center().dist(at.center()) < 70.0);
            if o != c && near {
                self.shift_opinion(other, civ, 5.0);
            }
        }
    }

    /// New outlaws gather far from any town as old camps are cleared.
    pub(crate) fn settle_camp(&mut self) {
        let camps = (self.pois.iter())
            .filter(|p| p.kind == PoiKind::RaiderCamp && p.spent.is_none())
            .count();
        let area = self.land.tiles.len();
        if camps >= (area / 8000).max(2) {
            return;
        }
        for _ in 0..60 {
            let i = self.rng.below(area);
            let at = self.land.pos_of(i);
            let t = self.land.tiles[i];
            let wild = t.owner.is_none()
                && t.terrain.buildable()
                && t.feature == Feature::None
                && !t.road
                && self.land.building_at(at).is_none();
            let p = at.center();
            // They walk to their victims, so islands are of no use to them.
            let mainland = self.starts.is_empty() || self.starts.iter().any(|s| self.land.joined(*s, at));
            let lonely = wild
                && mainland
                && !(self.buildings.iter()).any(|b| b.is_town() && b.center().dist(p) < 32.0)
                && !self.pois.iter().any(|o| o.at.center().dist(p) < 12.0)
                && !(self.civs.iter()).any(|c| !c.fallen && c.sight[i] == Sight::Visible);
            if lonely {
                self.add_poi(PoiKind::RaiderCamp, at);
                return;
            }
        }
    }
}
