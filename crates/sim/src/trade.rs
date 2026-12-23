//! The world market, caravans on the road and trade ships between docks.

use crate::mods::mult;
use crate::*;
use CommandError as Er;
use hm_words::say;

/// Gold worth of goods that moves a price by a factor of e.
const DEPTH: f32 = 2600.0;
/// Prices stay within e^±LIMIT of their base value.
const LIMIT: f32 = 1.3;
const HISTORY: usize = 30;
/// Gold per tile between the two ends beyond `STOPS`, per leg.
const GOLD_PER_TILE: f32 = 0.16;
/// Tiles taken up by the stops themselves, which no caravan has to walk.
const STOPS: f32 = 6.0;
/// Trade stops closer together than this are not worth a route.
pub(crate) const MIN_ROUTE: f32 = 12.0;
/// Ticks a caravan spends loading at each end.
const LOADING: u64 = 30;

/// Gold for one leg between two stops this far apart, before any bonus. Pays for distance and nothing else, so that a
/// longer route always earns more per minute than a shorter one over the same ground.
pub(crate) fn leg_worth(dist: f32) -> f32 {
    GOLD_PER_TILE * (dist - STOPS).max(0.0)
}

/// The same by sea. Holds are deep, and what comes from far away is dear.
pub(crate) fn sea_leg_worth(dist: f32) -> f32 {
    leg_worth(dist) * (1.0 + (dist / 240.0).min(0.75))
}

impl Market {
    pub fn new() -> Self {
        Self {
            history: Resource::ALL.iter().map(|r| vec![r.base_price(); HISTORY]).collect(),
            ..Self::default()
        }
    }
    pub fn price(&self, r: Resource) -> f32 {
        r.base_price() * self.pressure[r.index()].exp()
    }
    /// Gold changing hands, before fees, when `amount` units are bought (or sold, if negative) and the price moves
    /// along the way. Also returns the new pressure.
    fn quote(&self, r: Resource, amount: f32) -> (f32, f32) {
        let k = r.base_price() / DEPTH;
        let p0 = self.pressure[r.index()];
        let end = p0 + amount * k;
        let p1 = end.clamp(-LIMIT, LIMIT);
        // Integral of the price along the curve, then flat once the limit is reached.
        let curved = (p1.exp() - p0.exp()) * r.base_price() / k;
        let flat = (end - p1) / k * r.base_price() * p1.exp();
        ((curved + flat).abs(), p1)
    }
}

impl Sim {
    pub(crate) fn market_step(&mut self) {
        if self.tick.is_multiple_of(u64::from(TICKS_PER_SECOND)) {
            let m = &mut self.market;
            for (p, t) in m.pressure.iter_mut().zip(&m.trend) {
                *p += (t - *p) * 0.0025;
            }
        }
        if self.tick.is_multiple_of(TICKS_PER_DAY / HISTORY as u64) {
            for r in Resource::ALL {
                let p = self.market.price(*r);
                let h = &mut self.market.history[r.index()];
                h.push(p);
                if h.len() > HISTORY {
                    h.remove(0);
                }
            }
        }
        if self.tick.is_multiple_of(TICKS_PER_DAY / 3) {
            self.drift_trends();
        }
    }

    /// Far-off supply and demand: scarce goods grow dearer, with a pinch of luck and the season's hunger.
    fn drift_trends(&mut self) {
        let living = self.civs.iter().filter(|c| !c.fallen).count().max(1) as f32;
        let winter = self.season() == Season::Winter;
        for r in Resource::ALL.iter().filter(|r| **r != Resource::Gold) {
            let held: f32 = self.civs.iter().filter(|c| !c.fallen).map(|c| c.has(*r)).sum();
            let glut = ((held / living + 30.0) * r.base_price() / 260.0).ln() * -0.12;
            let mut goal = glut.clamp(-0.35, 0.3) + self.rng.range(-0.22, 0.22);
            if winter && *r == Resource::Food {
                goal += 0.25;
            }
            let t = &mut self.market.trend[r.index()];
            *t = (*t * 0.5 + goal * 0.5).clamp(-0.7, 0.7);
        }
    }

    /// The merchants' cut. Ships bring competition.
    fn market_fee(&self, civ: CivId) -> Option<f32> {
        let has = |k| (self.buildings.iter()).any(|b| b.owner == civ && b.kind == k && b.operating());
        let (market, dock) = (has(BuildingKind::Market), has(BuildingKind::Dock));
        (market || dock).then_some(if dock { 0.09 } else { 0.17 })
    }

    pub(crate) fn market_trade(&mut self, civ: CivId, r: Resource, amount: i32) -> Result<(), CommandError> {
        if amount == 0 || r == Resource::Gold || amount.unsigned_abs() > 10_000 {
            return Err(Er::Invalid);
        }
        let fee = self.market_fee(civ).ok_or(Er::NotNow)?;
        let c = usize::from(civ.0);
        if amount > 0 {
            // Buy no more than fits in the stores.
            let n = (amount as f32).min(self.civs[c].room(r).floor());
            if n < 1.0 {
                return Err(Er::NoRoom);
            }
            let (gold, after) = self.market.quote(r, n);
            self.civs[c].pay(&[(Resource::Gold, gold * (1.0 + fee))])?;
            self.civs[c].gain(r, n);
            self.market.pressure[r.index()] = after;
        } else {
            let n = amount.unsigned_abs() as f32;
            let (gold, after) = self.market.quote(r, -n);
            self.civs[c].pay(&[(r, n)])?;
            self.civs[c].gain(Resource::Gold, gold * (1.0 - fee));
            self.market.pressure[r.index()] = after;
        }
        self.civs[c].trades += 1;
        Ok(())
    }

    fn trade_stop(&self, b: &Building, by_sea: bool) -> bool {
        use BuildingKind::*;
        let stop = match b.kind {
            Dock => !by_sea || self.land.berth(b.at, b.size()).is_some(),
            TownCenter | Market | TradingPost => !by_sea,
            _ => false,
        };
        b.done && stop
    }

    pub(crate) fn create_route(
        &mut self,
        civ: CivId,
        caravan: UnitId,
        from: BuildingId,
        to: BuildingId,
    ) -> Result<(), CommandError> {
        let u = self.units.get(caravan.0).ok_or(Er::Gone)?;
        if u.owner != Some(civ) {
            return Err(Er::NotYours);
        }
        let by_sea = u.kind.is_ship();
        if !u.kind.trades() || from == to {
            return Err(Er::Invalid);
        }
        let a = self.own_building(civ, from)?;
        let b = self.buildings.get(to.0).ok_or(Er::Gone)?;
        if !self.trade_stop(a, by_sea) || !self.trade_stop(b, by_sea) {
            return Err(Er::Invalid);
        }
        if b.owner != civ {
            self.neighbour_trade(civ, b.owner)?;
        }
        if a.center().dist(b.center()) < MIN_ROUTE {
            return Err(Er::TooClose);
        }
        // Searching for a way is far too much work for an order. If walls are in it, the route closes by itself.
        if by_sea {
            let berths = (self.land.berth(a.at, a.size()), self.land.berth(b.at, b.size()));
            let (Some(start), Some(end)) = berths else {
                return Err(Er::NoSeaWay);
            };
            if !self.land.sea_joined(u.pos.tile(), start) || !self.land.sea_joined(start, end) {
                return Err(Er::NoSeaWay);
            }
        } else {
            let start = a.center().tile();
            if !self.land.joined(u.pos.tile(), start) || !self.land.joined(start, b.center().tile()) {
                return Err(Er::Blocked);
            }
        }
        let old = u.route;
        let income = self.leg_income(civ, from, to, by_sea) * 60.0 / (a.center().dist(b.center()) / 2.0 + 3.0);
        if let Some(r) = old {
            self.routes.remove(r.0);
        }
        let id = RouteId(self.new_id());
        self.routes.push(Route {
            id,
            civ,
            caravan,
            from,
            to,
            outbound: false,
            wait_until: 0,
            leg_start: 0,
            failures: 0,
            income,
        });
        if let Some(u) = self.units.get_mut(caravan.0) {
            u.route = Some(id);
            u.path.clear();
            u.want = None;
            u.order = Order::Idle;
        }
        Ok(())
    }

    fn neighbour_trade(&self, civ: CivId, other: CivId) -> Result<(), CommandError> {
        if !self.civs[usize::from(civ.0)].met.contains(&other.0) || self.relation(civ, other) == Relation::War {
            return Err(Er::NotNow);
        }
        Ok(())
    }

    pub(crate) fn cancel_route(&mut self, civ: CivId, id: RouteId) -> Result<(), CommandError> {
        if self.routes.get(id.0).ok_or(Er::Gone)?.civ != civ {
            return Err(Er::NotYours);
        }
        self.end_route(id);
        Ok(())
    }

    pub(crate) fn end_route(&mut self, id: RouteId) {
        let Some(r) = self.routes.remove(id.0) else { return };
        if let Some(u) = self.units.get_mut(r.caravan.0) {
            u.route = None;
            u.path.clear();
            u.want = None;
            u.post = u.pos;
        }
    }

    /// Gold earned by the owner for one trip between the ends of a route.
    fn leg_income(&self, civ: CivId, from: BuildingId, to: BuildingId, by_sea: bool) -> f32 {
        let (Some(a), Some(b)) = (self.buildings.get(from.0), self.buildings.get(to.0)) else {
            return 0.0;
        };
        let mods = &self.civs[usize::from(civ.0)].mods;
        let dist = a.center().dist(b.center());
        let mut gold = if by_sea { sea_leg_worth(dist) } else { leg_worth(dist) };
        if a.owner != b.owner {
            // Foreign goods are worth more, and more still among friends.
            gold *= if self.pact(a.owner, b.owner).trade {
                1.35 * 1.5
            } else {
                1.35
            };
        }
        for end in [a, b] {
            if end.kind == BuildingKind::TradingPost && end.operating() {
                gold *= 1.25;
            }
        }
        gold * mult(mods.trade) * mult(mods.gold)
    }

    pub(crate) fn trade_step(&mut self) {
        let ids: Vec<RouteId> = (self.routes.iter())
            .filter(|r| (self.tick + u64::from(r.id.0)).is_multiple_of(5))
            .map(|r| r.id)
            .collect();
        for id in ids {
            self.route_step(id);
        }
    }

    fn route_step(&mut self, id: RouteId) {
        let Some(r) = self.routes.get(id.0).cloned() else {
            return;
        };
        let ends = (self.buildings.get(r.from.0), self.buildings.get(r.to.0));
        let open = match ends {
            (Some(a), Some(b)) => {
                a.owner == r.civ && (b.owner == r.civ || self.relation(r.civ, b.owner) != Relation::War)
            }
            _ => false,
        };
        let Some(u) = self.units.index(r.caravan.0).filter(|_| open) else {
            let at = self.units.get(r.caravan.0).map(|u| u.pos.tile());
            let ship = (self.units.get(r.caravan.0)).is_some_and(|u| u.kind.is_ship());
            self.end_route(id);
            let text = if ship {
                say!("A trade route has closed. Its ship is idle.")
            } else {
                say!("A trade route has closed. Its caravan is idle.")
            };
            self.tell(r.civ, NoticeKind::Warning, text, at);
            return;
        };
        if self.tick < r.wait_until {
            return;
        }
        let stop = if r.outbound { r.to } else { r.from };
        let Some(b) = self.buildings.get(stop.0) else { return };
        let by_sea = self.units[u].kind.is_ship();
        let berth = (self.land.berth(b.at, b.size())).filter(|_| by_sea);
        let goal = berth.map_or(b.center(), TilePos::center);
        let there = self.beside(self.units[u].pos, b);
        let host = b.owner;
        if !there {
            if self.units[u].path.is_empty() && self.units[u].want.is_none() {
                let failures = r.failures + 1;
                if failures > 4 {
                    let at = Some(self.units[u].pos.tile());
                    self.end_route(id);
                    let text = if by_sea {
                        say!("A trade ship can no longer find the way to its destination.")
                    } else {
                        say!("A caravan can no longer find the way to its destination.")
                    };
                    self.tell(r.civ, NoticeKind::Warning, text, at);
                    return;
                }
                if let Some(r) = self.routes.get_mut(id.0) {
                    r.failures = failures;
                }
                self.send(u, goal);
            }
            return;
        }
        // Arrived: unload, get paid, turn around. The first arrival is only to load up.
        let tick = self.tick;
        let pay = if r.leg_start > 0 {
            self.leg_income(r.civ, r.from, r.to, by_sea)
        } else {
            0.0
        };
        self.units[u].path.clear();
        self.units[u].want = None;
        if let Some(r) = self.routes.get_mut(id.0) {
            if pay > 0.0 {
                let mins = (tick - r.leg_start) as f32 / 600.0;
                r.income += (pay / mins.max(0.02) - r.income) * 0.4;
            }
            r.outbound = !r.outbound;
            r.wait_until = tick + LOADING;
            r.leg_start = tick;
            r.failures = 0;
        }
        if pay > 0.0 {
            self.civs[usize::from(r.civ.0)].gain(Resource::Gold, pay);
            if host != r.civ {
                self.civs[usize::from(r.civ.0)].life.foreign_gold += pay;
                self.civs[usize::from(host.0)].gain(Resource::Gold, pay * 0.4);
            }
            let at = self.units[u].pos;
            self.fx(
                at,
                Fx::Coins {
                    at,
                    amount: pay.round() as u32,
                },
            );
        }
    }

    pub fn market(&self) -> (Vec<f32>, Vec<Vec<f32>>) {
        let prices = Resource::ALL.iter().map(|r| self.market.price(*r)).collect();
        (prices, self.market.history.clone())
    }
}
