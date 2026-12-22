//! Fishing fleets, sea trade, warships, and voyages with settlers or soldiers aboard.

use super::army::total;
use super::*;
use Resource as R;

/// An undertaking overseas: squads go aboard, sail and land.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Voyage {
    pub purpose: Purpose,
    /// Where they want to be in the end.
    pub at: TilePos,
    pub squads: Vec<UnitId>,
    since: u64,
    sailing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Purpose {
    Settle,
    Siege(CivId, BuildingId),
    /// Fetching those left behind on a foreign shore.
    Return,
}

/// How far from a harbour of ours we still care who sails by.
const WATERS: f32 = 26.0;

impl Mind<'_> {
    fn harbours(&self) -> impl Iterator<Item = (BuildingKind, TilePos)> + '_ {
        use BuildingKind::*;
        (self.mine.iter())
            .filter(|b| done(b) && matches!(b.kind, Fishery | Dock | Shipyard))
            .filter_map(|b| Some((b.kind, self.sim.land.berth(b.at, b.kind.def().size)?)))
    }
    /// Whether one of our towns lies within reach of the sea.
    pub(super) fn coastal(&self) -> bool {
        let sea = |t: &Town| (self.sim.land.disc(t.center, 12.0)).any(|p| self.sim.land.open_water(p));
        self.towns.iter().any(|t| t.done && sea(t))
    }
    fn ships(&self, kind: UnitKind) -> usize {
        self.units.iter().filter(|u| u.kind == kind).count() + self.queued().filter(|k| *k == kind).count()
    }
    fn warships(&self) -> impl Iterator<Item = &UnitView> {
        self.units.iter().filter(|u| u.kind.is_ship() && u.kind.is_military())
    }
    fn cogs(&self) -> impl Iterator<Item = &UnitView> {
        self.units.iter().filter(|u| u.kind.hold() > 0)
    }
    /// Whether somebody could walk from one place to the other.
    pub(super) fn walkable(&self, a: Pos, b: Pos) -> bool {
        self.sim.land.joined(a.tile(), b.tile())
    }
    /// Food per minute that our boats can be counted on for.
    pub(super) fn netted(&self) -> f32 {
        self.ships(UnitKind::FishingBoat) as f32 * 17.0
    }

    /// Sends the warships against whoever threatens our harbours and ships, and mends them afterwards.
    pub(super) fn guard_waters(&mut self) {
        let ports: Vec<Pos> = self.harbours().map(|h| h.1.center()).collect();
        if ports.is_empty() || !self.mem.take(Chore::Waters, self.now, 4 * SECOND) {
            return;
        }
        let port_dist = |p: Pos| ports.iter().map(|q| q.dist(p)).fold(f32::MAX, f32::min);
        let ours: Vec<Pos> = (self.units.iter())
            .filter(|u| u.kind.is_ship())
            .map(|u| u.pos)
            .collect();
        let threats: Vec<&UnitView> = (self.foes.iter())
            .filter(|u| u.kind.is_ship() && u.kind.is_military())
            .filter(|u| port_dist(u.pos) < WATERS || ours.iter().any(|p| p.dist(u.pos) < 12.0))
            .collect();
        let threat = total(threats.iter().copied());
        let lead = (threats.iter())
            .min_by(|a, b| port_dist(a.pos).total_cmp(&port_dist(b.pos)))
            .map(|u| u.pos);
        let fleet: Vec<(UnitId, Pos, UnitActivity, f32)> = (self.warships())
            .map(|u| (u.id, u.pos, u.activity, u.hp / u.max_hp.max(1.0)))
            .collect();
        let force = total(self.warships());
        if let Some(lead) = lead {
            self.mem.pirates_seen = self.now;
            // Towers and archers on the shore help too.
            if port_dist(lead) < 12.0 {
                self.mem.menace = self.mem.menace.max(threat * 0.6);
            }
            if force > threat * 0.7 || port_dist(lead) < 7.0 {
                let units: Vec<UnitId> = (fleet.iter())
                    .filter(|s| s.2 != UnitActivity::Fighting && s.3 > 0.35 && s.1.dist(lead) > 3.0)
                    .map(|s| s.0)
                    .collect();
                if !units.is_empty() {
                    self.out.push(Command::Move {
                        units,
                        to: lead,
                        attack: true,
                    });
                }
                return;
            }
        }
        // Dry dock.
        let yards: Vec<Pos> = (self.harbours())
            .filter(|h| h.0 != BuildingKind::Fishery)
            .map(|h| h.1.center())
            .collect();
        let near_yard = |p: Pos| {
            (yards.iter().copied())
                .min_by(|a, b| a.dist(p).total_cmp(&b.dist(p)))
                .unwrap_or(ports[0])
        };
        for s in fleet.iter().filter(|s| s.3 < 0.6 && s.2 != UnitActivity::Fighting) {
            let to = near_yard(s.1);
            if s.1.dist(to) > 3.0 && s.2 == UnitActivity::Idle || lead.is_some() && s.1.dist(to) > 5.0 {
                self.out.push(Command::Move {
                    units: vec![s.0],
                    to,
                    attack: false,
                });
            }
        }
        if self.steward || self.mem.voyage.as_ref().is_some_and(|v| v.sailing) {
            return;
        }
        let ready: Vec<UnitId> = (fleet.iter())
            .filter(|s| s.3 > 0.8 && s.2 == UnitActivity::Idle)
            .map(|s| s.0)
            .collect();
        if ready.is_empty() {
            return;
        }
        // Burn out a cove, or cannonade an enemy harbour; otherwise lie at anchor at home.
        let coves = self.sim.pois_for(self.me).into_iter();
        let cove = coves
            .filter(|p| p.kind == PoiKind::PirateCove && !p.spent)
            .map(|p| p.at.center())
            .filter(|p| port_dist(*p) < 110.0)
            .min_by(|a, b| port_dist(*a).total_cmp(&port_dist(*b)));
        let guess = 3.0 + (self.now / MINUTE) as f32 * 0.03;
        let raid = (self.mem.places.values())
            .filter(|p| p.kind == BuildingKind::Dock)
            .filter(|p| self.civ(p.owner).is_some_and(|c| c.relation == Relation::War))
            .map(|p| center(p.kind, p.at))
            .min_by(|a, b| port_dist(*a).total_cmp(&port_dist(*b)));
        let goal = match (raid, cove) {
            (Some(p), _) if force > 6.0 => Some(p),
            (_, Some(p)) if force > guess * 1.2 => Some(p),
            _ => None,
        };
        if let Some(to) = goal {
            if self.mem.take(Chore::SeaRaid, self.now, 40 * SECOND) {
                self.out.push(Command::Move {
                    units: ready,
                    to,
                    attack: true,
                });
            }
            return;
        }
        let strays: Vec<UnitId> = (fleet.iter())
            .filter(|s| ready.contains(&s.0) && port_dist(s.1) > 9.0)
            .map(|s| s.0)
            .collect();
        if !strays.is_empty() {
            self.out.push(Command::Move {
                units: strays,
                to: near_yard(fleet[0].1),
                attack: true,
            });
        }
    }

    /// Everything peaceful: what to launch next, sea routes, and where the transports go.
    pub(super) fn sea(&mut self) {
        if self.count_done(BuildingKind::Dock) + self.count_done(BuildingKind::Shipyard) == 0 {
            return;
        }
        self.launch();
        self.sea_routes();
        self.voyage();
        // An empty transport may as well draw maps.
        let idle: Vec<UnitId> = (self.cogs())
            .filter(|u| u.activity == UnitActivity::Idle && u.cargo.is_empty())
            .map(|u| u.id)
            .collect();
        if self.mem.voyage.is_none()
            && self.waters_safe()
            && !idle.is_empty()
            && self.now < 160 * MINUTE
            && self.mem.take(Chore::Charts, self.now, 30 * SECOND)
        {
            self.out.push(Command::AutoExplore { units: idle, on: true });
        }
    }

    fn launch(&mut self) {
        if !self.mem.take(Chore::Launch, self.now, 10 * SECOND) {
            return;
        }
        let yard = (self.mine.iter())
            .find(|b| {
                b.kind == BuildingKind::Shipyard && done(b) && b.detail.as_ref().is_some_and(|d| d.queue.len() < 2)
            })
            .map(|b| b.id);
        let Some(yard) = yard else { return };
        let pop = self.own.population as f32;
        let ports: Vec<(BuildingKind, TilePos)> = self.harbours().collect();
        let docks = ports.iter().filter(|p| p.0 == BuildingKind::Dock).count();
        let level = self.stock(R::Food) / self.own.storage.max(1.0);
        let income = self.rate(R::Gold);
        let solvent = |upkeep: f32| income > upkeep + 1.0 || self.stock(R::Gold) > 100.0 * upkeep + 80.0;
        let mut wants: Vec<(f32, UnitKind)> = Vec::new();

        let shoals: usize = (ports.iter())
            .map(|p| self.features(p.1.center(), 15.0, &[Feature::Fish]))
            .sum();
        let boats = (ports.len() * 3).min(shoals / 3).min(1 + (pop / 40.0) as usize);
        let have = self.ships(UnitKind::FishingBoat);
        if have < boats && (level < 0.7 || have == 0) {
            wants.push((if level < 0.2 { 9.0 } else { 6.0 }, UnitKind::FishingBoat));
        }
        let traders = (docks + 1).min(1 + (pop / 55.0 * self.persona.trade) as usize);
        if docks > 0 && self.ships(UnitKind::TradeShip) < traders && self.best_sea_route().is_some() {
            wants.push((5.0, UnitKind::TradeShip));
        }
        let pirates = self.mem.pirates_seen > 0 && self.now < self.mem.pirates_seen + 12 * MINUTE;
        let sea_trade = self.own.routes.iter().filter(|r| r.by_sea).count();
        let guards = usize::from(pirates) * 2 + sea_trade / 2 + usize::from(self.at_war());
        let fleet = self.warships().count() + self.queued().filter(|k| k.is_ship() && k.is_military()).count();
        if fleet < guards.min(5) && pop > 40.0 {
            let kind = if self.knows(Tech::Gunpowder) && solvent(UnitKind::Frigate.def().upkeep) {
                UnitKind::Frigate
            } else {
                UnitKind::Galley
            };
            wants.push((if pirates { 7.0 } else { 4.0 }, kind));
        }
        let overseas = self.war_overseas();
        let cogs = if overseas { 2 } else { 1 };
        if pop > 45.0 && self.ships(UnitKind::TransportCog) < cogs {
            wants.push((if overseas { 6.5 } else { 5.5 }, UnitKind::TransportCog));
        }
        wants.sort_by(|a, b| b.0.total_cmp(&a.0));
        let pick = wants.into_iter().map(|w| w.1).find(|k| {
            let def = k.def();
            def.tech.is_none_or(|t| self.knows(t)) && solvent(def.upkeep) && self.affords(def.cost)
        });
        if let Some(k) = pick {
            self.train(yard, k, false);
        }
    }

    /// The most rewarding pair of docks for one more trade ship.
    fn best_sea_route(&self) -> Option<(BuildingId, BuildingId)> {
        let land = &self.sim.land;
        let size = BuildingKind::Dock.def().size;
        let mine: Vec<(BuildingId, TilePos)> = (self.mine.iter())
            .filter(|b| b.kind == BuildingKind::Dock && done(b))
            .filter_map(|b| Some((b.id, land.berth(b.at, size)?)))
            .collect();
        let foreign = (self.mem.places.iter())
            .filter(|(_, p)| p.kind == BuildingKind::Dock)
            .filter_map(|(id, p)| {
                let them = self.civ(p.owner).filter(|c| c.met && c.relation != Relation::War)?;
                Some((*id, land.berth(p.at, size)?, if them.trade_pact { 2.0 } else { 1.35 }))
            });
        let ends: Vec<_> = (mine.iter().map(|m| (m.0, m.1, 1.0))).chain(foreign).collect();
        let mut best: Option<(f32, BuildingId, BuildingId)> = None;
        for (a, from) in &mine {
            for (b, to, favour) in &ends {
                let d = from.center().dist(to.center());
                if d < crate::trade::MIN_ROUTE + 4.0
                    || !land.sea_joined(*from, *to)
                    || !self.mem.due(Chore::Route(*a, *b), self.now)
                {
                    continue;
                }
                let used = (self.own.routes.iter())
                    .filter(|r| r.by_sea && (r.to == *b || r.from == *b))
                    .count() as f32;
                let v = crate::trade::sea_leg_worth(d) * favour / (d / 2.0 + 3.0) / (1.0 + used * 0.25);
                if best.is_none_or(|x| v > x.0) {
                    best = Some((v, *a, *b));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }

    fn sea_routes(&mut self) {
        let idle = (self.units.iter())
            .find(|u| u.kind == UnitKind::TradeShip && u.activity == UnitActivity::Idle)
            .map(|u| u.id);
        let Some(caravan) = idle else { return };
        if !self.mem.take(Chore::SeaTrade, self.now, 10 * SECOND) {
            return;
        }
        if let Some((from, to)) = self.best_sea_route() {
            self.mem.pause(Chore::Route(from, to), self.now + 8 * MINUTE);
            self.out.push(Command::CreateRoute { caravan, from, to });
        }
    }

    // -- voyages --

    /// Whether an enemy town can only be reached by ship.
    fn war_overseas(&self) -> bool {
        let hall = self.capital();
        (self.mem.places.values())
            .filter(|p| p.kind == BuildingKind::TownCenter)
            .filter(|p| self.civ(p.owner).is_some_and(|c| c.relation == Relation::War))
            .any(|p| !self.walkable(hall, center(p.kind, p.at)))
    }

    /// No hostile sail near our harbours or ships lately. Families and mapmakers stay in port until then.
    pub(super) fn waters_safe(&self) -> bool {
        self.mem.pirates_seen == 0 || self.now > self.mem.pirates_seen + 90 * SECOND
    }

    /// Whether this squad is waiting to go aboard. Nobody should call it away.
    pub(super) fn booked(&self, id: UnitId) -> bool {
        (self.mem.voyage.as_ref()).is_some_and(|v| !v.sailing && v.squads.contains(&id))
    }

    pub(super) fn has_transport(&self) -> bool {
        self.cogs().any(|u| u.cargo.is_empty())
    }

    /// Books passage for these squads. False if there are no berths.
    pub(super) fn set_sail(&mut self, purpose: Purpose, at: TilePos, mut squads: Vec<UnitId>) -> bool {
        let room: usize = self.cogs().map(|c| c.kind.hold() - c.cargo.len()).sum();
        squads.truncate(room);
        if squads.is_empty() || self.mem.voyage.is_some() {
            return false;
        }
        self.mem.voyage = Some(Voyage {
            purpose,
            at,
            squads,
            since: self.now,
            sailing: false,
        });
        self.board();
        true
    }

    /// Calls everyone who is not aboard yet to the ships.
    fn board(&mut self) {
        let Some(v) = &self.mem.voyage else { return };
        let mut waiting: Vec<UnitId> = (v.squads.iter().copied())
            .filter(|s| self.units.iter().any(|u| u.id == *s))
            .collect();
        let cogs: Vec<(UnitId, usize)> = (self.cogs())
            .map(|c| (c.id, c.kind.hold().saturating_sub(c.cargo.len())))
            .collect();
        for (ship, room) in cogs {
            let units: Vec<UnitId> = waiting.drain(..room.min(waiting.len())).collect();
            if !units.is_empty() {
                // It may still be out drawing maps.
                self.out.push(Command::Stop { units: vec![ship] });
                self.out.push(Command::Embark { units, ship });
            }
        }
    }

    fn voyage(&mut self) {
        let laden: Vec<(UnitId, UnitActivity)> = (self.cogs())
            .filter(|c| !c.cargo.is_empty())
            .map(|c| (c.id, c.activity))
            .collect();
        let hall = self.capital();
        let Some(v) = self.mem.voyage.clone() else {
            // Nobody stays below deck for ever.
            if !laden.is_empty() && self.mem.take(Chore::Ashore, self.now, 30 * SECOND) {
                self.out.push(Command::Disembark {
                    ships: laden.iter().map(|l| l.0).collect(),
                    at: hall,
                    only: None,
                });
                return;
            }
            let stranded: Vec<UnitId> = (self.soldiers())
                .filter(|u| u.activity == UnitActivity::Idle && !self.walkable(u.pos, hall))
                .filter(|u| self.towns.iter().all(|t| !self.walkable(u.pos, t.center)))
                .map(|u| u.id)
                .collect();
            if !stranded.is_empty() && self.mem.mission.is_none() && self.mem.take(Chore::Ashore, self.now, MINUTE) {
                self.set_sail(Purpose::Return, hall.tile(), stranded);
            }
            return;
        };
        if self.now > v.since + 9 * MINUTE {
            self.mem.voyage = None;
            return;
        }
        let ashore = v.squads.iter().any(|s| self.units.iter().any(|u| u.id == *s));
        if !v.sailing {
            let patient = self.now < v.since + 150 * SECOND;
            if ashore && patient {
                if self.mem.take(Chore::Boarding, self.now, 12 * SECOND) {
                    self.board();
                }
                return;
            }
            if laden.is_empty() {
                self.mem.voyage = None;
                return;
            }
            if let Some(v) = &mut self.mem.voyage {
                v.sailing = true;
            }
        } else if laden.is_empty() {
            // All ashore, or all drowned.
            self.mem.voyage = None;
            let there = (v.squads.iter()).filter_map(|s| self.units.iter().find(|u| u.id == *s));
            let landed = there.filter(|u| self.walkable(u.pos, v.at.center())).count();
            match v.purpose {
                Purpose::Settle if landed > 0 => {
                    self.mem.settling = Some((v.squads[0], v.at, self.now));
                }
                Purpose::Siege(on, hall) if landed > 0 => {
                    self.lay_siege(on, hall, v.at);
                }
                _ => {}
            }
            return;
        } else if !laden.iter().any(|l| l.1 == UnitActivity::Idle) || !self.mem.due(Chore::Ashore, self.now) {
            return;
        }
        self.mem.pause(Chore::Ashore, self.now + 10 * SECOND);
        self.out.push(Command::Disembark {
            ships: laden.iter().map(|l| l.0).collect(),
            at: v.at.center(),
            only: None,
        });
        let escort: Vec<UnitId> = (self.warships())
            .filter(|u| u.hp > u.max_hp * 0.6)
            .map(|u| u.id)
            .collect();
        if !escort.is_empty() && matches!(v.purpose, Purpose::Siege(..)) {
            self.out.push(Command::Move {
                units: escort,
                to: v.at.center(),
                attack: true,
            });
        }
    }
}
