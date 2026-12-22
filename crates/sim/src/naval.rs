//! The sea: ships, what they carry and catch, and the pirates who would rather take it.
//!
//! Ships are units like any other and move, fight and trade through the same code. A [`Mover`] tells that code whether
//! somebody walks or floats. Bridges do not hold ships up, but the masts have to come down, which takes time.

use crate::land::gap;
use crate::mods::mult;
use crate::*;
use CommandError as Er;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
/// What it takes to pass a tile, for finding a way: ships keep off the rocks and avoid bridges where they can.
const OPEN_SEA: f32 = 0.75;
const SURF: f32 = 1.1;
const BRIDGE: f32 = 2.6;
/// How far from the spot asked for a ship may drop anchor instead.
const MOORING: f32 = 14.0;
/// How far squads jump between ship and shore.
const GANGWAY: f32 = 2.4;
/// How close to its berth a ship has arrived; another may lie in the very spot.
const ALONGSIDE: f32 = 3.0;
/// How long squads wait for a ship that cannot be reached, and ships for a beach that is not free.
const PATIENCE: u64 = 90 * TICKS_PER_SECOND as u64;
/// Ticks between two steps of loading, landing or fishing.
const EVERY: u64 = 5;

/// How long a boat fishes for one catch, and how much food that is on a fine day.
const NETS_OUT: u64 = 24 * TICKS_PER_SECOND as u64;
const CATCH: f32 = 14.0;
/// How far fishers look for a shoal.
const SHOALS: f32 = 26.0;

/// How far pirates sail for loot.
const PIRATE_RANGE: f32 = 150.0;
const PIRATE_RAID: u64 = 4 * MINUTE;
/// Ships a cove has room for.
const ANCHORAGE: usize = 4;
/// How close a warship must come to burn down an undefended cove.
pub(crate) const BROADSIDE: f32 = 4.0;

/// Who is moving, and whether on water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mover {
    pub owner: Option<CivId>,
    pub afloat: bool,
}

/// On foot unless said otherwise.
impl From<Option<CivId>> for Mover {
    fn from(owner: Option<CivId>) -> Self {
        Self { owner, afloat: false }
    }
}

/// A fishing boat's round.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Trip {
    pub spot: TilePos,
    pub leg: Leg,
    /// When this round began.
    since: u64,
    catch: f32,
    /// Food per minute over the last round.
    pub pace: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Leg {
    Out,
    Nets { until: u64 },
    Home { to: BuildingId },
}

/// Swords do not reach over the water; everything that shoots does.
pub(crate) fn can_strike(by: UnitKind, afloat: bool) -> bool {
    let d = by.def();
    d.attack > 0.0 && (!afloat || d.range > 2.0)
}

/// Kinds that can be told to look around by themselves.
pub(crate) fn explores(kind: UnitKind) -> bool {
    use UnitKind::*;
    matches!(kind, Scout | TransportCog | Galley | Frigate)
}

/// How much longer than on the open sea a tile takes, given its price for finding a way.
pub(crate) fn drag(cost: f32) -> f32 {
    if cost >= BRIDGE { 2.0 } else { 1.0 }
}

/// Where boats bring their catch.
fn harbour(k: BuildingKind) -> bool {
    matches!(k, BuildingKind::Fishery | BuildingKind::Dock | BuildingKind::Shipyard)
}

impl Unit {
    pub fn mover(&self) -> Mover {
        Mover {
            owner: self.owner,
            afloat: self.kind.is_ship(),
        }
    }
    /// Citizens aboard or in the ranks.
    pub fn crew(&self) -> u32 {
        self.def().pop + self.cargo.iter().map(|u| u.def().pop).sum::<u32>()
    }
}

impl Sim {
    /// Whether two places are on the same landmass, bridges included.
    pub fn on_foot(&self, a: TilePos, b: TilePos) -> bool {
        self.land.joined(a, b)
    }

    pub(crate) fn sail_cost(&self, p: TilePos) -> Option<f32> {
        let t = self.land.get(p)?;
        if !t.terrain.is_water() {
            return None;
        }
        Some(match () {
            _ if t.road => BRIDGE,
            _ if self.land.surf(p) => SURF,
            _ => OPEN_SEA,
        })
    }

    /// Whether `who` could get from one tile to the other if no building stood in the way.
    pub(crate) fn linked(&self, who: Mover, a: TilePos, b: TilePos) -> bool {
        if who.afloat {
            self.land.sea_joined(a, b)
        } else {
            self.land.joined(a, b)
        }
    }

    /// Where a ship coming from `from` drops anchor to be as close to `to` as it can.
    pub(crate) fn mooring(&self, from: Pos, to: Pos) -> Option<Pos> {
        if self.land.sea_joined(from.tile(), to.tile()) {
            return Some(to);
        }
        (self.land.disc(to, MOORING))
            .filter(|t| self.land.sea_joined(from.tile(), *t))
            .map(TilePos::center)
            .min_by(|a, b| a.dist(to).total_cmp(&b.dist(to)))
    }

    /// Every place where a ship could lie beside dry ground that `who` can stand on: the water, and the land beside it.
    /// Only on the landmass of `ashore`, if given. Looks at the whole map, so ask once for each order.
    fn beaches(&self, who: Option<CivId>, ashore: Option<TilePos>) -> Vec<(Pos, Pos)> {
        let mut out = Vec::new();
        for i in 0..self.land.tiles.len() {
            let w = self.land.pos_of(i);
            if !self.land.surf(w) || self.land.tiles[i].road {
                continue;
            }
            let dry = (self.land.edge(w, 1))
                .filter(|l| ashore.is_none_or(|a| self.land.joined(a, *l)))
                .filter(|l| !self.tile(*l).terrain.is_water() && self.step_cost(who, *l).is_some());
            out.extend(dry.map(|l| (w.center(), l.center())));
        }
        out
    }

    /// The best of `beaches` near `near` for a ship, clear of the berths in `busy`.
    fn beach(&self, beaches: &[(Pos, Pos)], ship: Pos, near: Pos, busy: &[Pos]) -> Option<(Pos, Pos)> {
        let score = |&(sea, land): &(Pos, Pos)| {
            let crowd = busy.iter().filter(|b| b.dist(sea) < 2.5).count() as f32 * 6.0;
            land.dist(near) + sea.dist(ship) * 0.3 + crowd
        };
        (beaches.iter())
            .filter(|b| self.land.sea_joined(ship.tile(), b.0.tile()))
            .map(|b| (score(b), *b))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|b| b.1)
    }

    /// Ships at rest beside a friendly dock or shipyard are mended, pirates in their cove.
    pub(crate) fn refit(&mut self, i: usize) {
        let u = &self.units[i];
        let pos = u.pos;
        let rate = match (u.owner, u.raider) {
            (Some(o), _) => (self.buildings.iter())
                .filter(|b| matches!(b.kind, BuildingKind::Dock | BuildingKind::Shipyard) && b.active())
                .filter(|b| gap(pos, b.at, b.size()) <= 4.0)
                .filter(|b| b.owner == o || self.relation(o, b.owner) == Relation::Allied)
                .map(|b| if b.kind == BuildingKind::Shipyard { 0.03 } else { 0.02 })
                .fold(0.0, f32::max),
            (None, Some(r)) => (self.pois.get(r.camp.0))
                .filter(|p| p.spent.is_none() && p.at.center().dist(pos) < 7.0)
                .map_or(0.0, |_| 0.02),
            _ => 0.0,
        };
        let u = &mut self.units[i];
        u.hp = (u.hp + rate).min(1.0);
    }

    /// Whether a realm holds any shore on the open sea.
    pub(crate) fn has_coast(&self, civ: CivId) -> bool {
        (self.land.tiles.iter().enumerate())
            .any(|(i, t)| t.owner == Some(civ) && t.terrain.is_water() && self.land.open_water(self.land.pos_of(i)))
    }

    /// Finished towns that nobody could walk to from the capital.
    pub(crate) fn island_towns(&self, civ: CivId) -> u32 {
        let Some(home) = self.capital(civ) else { return 0 };
        (self.buildings.iter())
            .filter(|b| b.owner == civ && b.is_town() && b.done && !self.land.joined(home, b.center().tile()))
            .count() as u32
    }

    /// How many boats or trade ships a realm's harbours support.
    pub(crate) fn fleet_limit(&self, civ: CivId, kind: UnitKind) -> usize {
        let mine = self.buildings.iter().filter(|b| b.owner == civ && b.done);
        match kind {
            UnitKind::FishingBoat => mine.filter(|b| harbour(b.kind)).count() * 3,
            UnitKind::TradeShip => match mine.filter(|b| b.kind == BuildingKind::Dock).count() {
                0 => 0,
                docks => docks + 1,
            },
            _ => usize::MAX,
        }
    }

    /// Everything that ships do besides sailing and fighting.
    pub(crate) fn naval_step(&mut self) {
        let busy: Vec<UnitId> = (self.units.iter())
            .filter(|u| (self.tick + u64::from(u.id.0)).is_multiple_of(EVERY))
            .filter(|u| matches!(u.order, Order::Board(_) | Order::Land { .. }) || u.kind == UnitKind::FishingBoat)
            .map(|u| u.id)
            .collect();
        for id in busy {
            let Some(i) = self.units.index(id.0) else { continue };
            match self.units[i].order {
                Order::Board(ship) => self.board_step(i, ship),
                Order::Land { at, only } => self.land_step(i, at, only),
                Order::Idle if self.units[i].kind == UnitKind::FishingBoat => self.fish_step(i),
                _ => {}
            }
        }
    }

    // Passengers

    pub(crate) fn embark(&mut self, civ: CivId, ids: &[UnitId], ship: UnitId) -> Result<(), CommandError> {
        let s = self.units.get(ship.0).ok_or(Er::Gone)?;
        if s.owner != Some(civ) {
            return Err(Er::NotYours);
        }
        let mut units = self.own_units(civ, ids)?;
        units.retain(|&i| !self.units[i].kind.is_ship());
        if units.is_empty() || s.kind.hold() == 0 {
            return Err(Er::Invalid);
        }
        let coming = (self.units.iter().enumerate())
            .filter(|(i, u)| u.order == Order::Board(ship) && !units.contains(i))
            .count();
        let room = s.kind.hold().saturating_sub(s.cargo.len() + coming);
        if room == 0 {
            return Err(Er::ShipFull);
        }
        let at = s.pos;
        let resting = s.order == Order::Idle && s.path.is_empty() && s.want.is_none();
        units.sort_by(|a, b| {
            let d = |i: usize| self.units[i].pos.dist(at);
            d(*a).total_cmp(&d(*b))
        });
        units.truncate(room);
        let first = self.units[units[0]].pos;
        // The ship comes to meet them.
        let beaches = self.beaches(Some(civ), Some(first.tile()));
        let (berth, land) = self.beach(&beaches, at, first, &[]).ok_or(Er::NoSeaWay)?;
        let here = self.gangway(at, Some(civ), Some(first.tile()));
        let goal = match here {
            Some(l) if !resting || l.dist(first) < land.dist(first) + 4.0 => l,
            _ if !resting => return Err(Er::NotNow),
            _ => land,
        };
        if let Some(s) = self.units.get_mut(ship.0) {
            // No wandering off with half of them aboard.
            s.explore = false;
        }
        for i in units {
            self.free_unit(i);
            let u = &mut self.units[i];
            u.order = Order::Board(ship);
            u.balked_until = self.tick + PATIENCE;
            self.send(i, goal);
        }
        if goal == land
            && here != Some(land)
            && let Some(i) = self.units.index(ship.0)
        {
            self.free_unit(i);
            self.units[i].order = Order::Move {
                to: berth,
                attack: false,
            };
            self.send(i, berth);
        }
        Ok(())
    }

    /// The dry tile closest to a ship that squads could step onto, or off from.
    fn gangway(&self, ship: Pos, who: Option<CivId>, ashore: Option<TilePos>) -> Option<Pos> {
        (self.land.disc(ship, GANGWAY))
            .filter(|t| !self.tile(*t).terrain.is_water() && self.step_cost(who, *t).is_some())
            .filter(|t| ashore.is_none_or(|a| self.land.joined(a, *t)))
            .map(TilePos::center)
            .min_by(|a, b| a.dist(ship).total_cmp(&b.dist(ship)))
    }

    fn board_step(&mut self, i: usize, ship: UnitId) {
        let u = &self.units[i];
        let (id, pos, owner) = (u.id, u.pos, u.owner);
        let at_rest = u.path.is_empty() && u.want.is_none();
        // Nobody loses patience while the ship, or the squad itself, is still on its way.
        let coming = u.moving || self.units.get(ship.0).is_some_and(|s| s.moving);
        let late = !coming && self.tick > u.balked_until;
        let open = (self.units.get(ship.0)).filter(|s| s.owner == owner && s.cargo.len() < s.kind.hold());
        let Some(s) = open.filter(|_| !late) else {
            let u = &mut self.units[i];
            u.order = Order::Idle;
            u.path.clear();
            u.want = None;
            u.post = pos;
            if let Some(o) = owner.filter(|_| late) {
                let text = format!("Your {} could not get aboard.", self.units[i].kind.name());
                self.nag(o, Nag::NoWay, 10, NoticeKind::Info, text, Some(pos.tile()));
            }
            return;
        };
        let (at, waiting) = (s.pos, s.path.is_empty() && s.want.is_none());
        if coming {
            self.units[i].balked_until = self.tick + PATIENCE;
        }
        if waiting && pos.dist(at) <= GANGWAY {
            let Some(mut u) = self.units.remove(id.0) else { return };
            u.order = Order::Idle;
            u.path.clear();
            u.want = None;
            u.target = None;
            u.shown_target = None;
            u.moving = false;
            if let Some(s) = self.units.get_mut(ship.0) {
                s.cargo.push(u);
            }
        } else if waiting
            && at_rest
            && let Some(to) = self.gangway(at, owner, Some(pos.tile()))
        {
            self.send(i, to);
        }
    }

    pub(crate) fn disembark(
        &mut self,
        civ: CivId,
        ids: &[UnitId],
        at: Pos,
        only: Option<UnitId>,
    ) -> Result<(), CommandError> {
        let at = self.on_map(at).ok_or(Er::Invalid)?;
        let mut ships = self.own_units(civ, ids)?;
        ships.retain(|&i| {
            let cargo = &self.units[i].cargo;
            !cargo.is_empty() && only.is_none_or(|o| cargo.iter().any(|c| c.id == o))
        });
        if ships.is_empty() {
            return Err(Er::Invalid);
        }
        let ashore = match self.step_cost(Some(civ), at.tile()) {
            Some(_) => Some(at),
            None => self.open_spot(Some(civ), at),
        }
        .map(Pos::tile);
        let beaches = self.beaches(Some(civ), ashore);
        let mut busy = Vec::new();
        for i in ships {
            let ship = self.units[i].pos;
            let Some((berth, _)) = self.beach(&beaches, ship, at, &busy) else {
                continue;
            };
            busy.push(berth);
            self.free_unit(i);
            let u = &mut self.units[i];
            u.order = Order::Land { at, only };
            u.post = berth;
            u.balked_until = self.tick + PATIENCE;
            if ship.dist(berth) > 0.6 {
                self.send(i, berth);
            }
        }
        if busy.is_empty() { Err(Er::NoSeaWay) } else { Ok(()) }
    }

    /// At the beach, one squad after another goes ashore.
    fn land_step(&mut self, i: usize, at: Pos, only: Option<UnitId>) {
        let u = &self.units[i];
        let (owner, pos, berth) = (u.owner, u.pos, u.post);
        let late = self.tick > u.balked_until;
        let next = (u.cargo.iter()).position(|c| only.is_none_or(|o| c.id == o));
        // Long voyages are planned in legs. Only real headway counts, so a ship that cannot get there gives up in time.
        if u.moving {
            self.units[i].balked_until = self.tick + PATIENCE;
        }
        let u = &self.units[i];
        if !u.path.is_empty() || u.want.is_some() {
            return;
        }
        if pos.dist(berth) > ALONGSIDE && !late && next.is_some() {
            if (self.tick / EVERY).is_multiple_of(4) {
                self.send(i, berth);
            }
            return;
        }
        // Never onto some other shore that happens to be within reach.
        let shore = self.gangway(berth, owner, None).map(Pos::tile);
        let taken = |p: Pos| (self.units.iter()).any(|o| !o.kind.is_ship() && o.pos.dist(p) < 0.7);
        let spot = (self.land.disc(pos, GANGWAY))
            .filter(|_| pos.dist(berth) <= ALONGSIDE)
            .filter(|t| !self.tile(*t).terrain.is_water() && self.step_cost(owner, *t).is_some())
            .filter(|t| shore.is_some_and(|s| self.land.joined(s, *t)))
            .map(TilePos::center)
            .filter(|p| !taken(*p))
            .min_by(|a, b| a.dist(pos).total_cmp(&b.dist(pos)));
        let (Some(k), Some(spot)) = (next, spot) else {
            if next.is_none() || late {
                let u = &mut self.units[i];
                u.order = Order::Idle;
                u.post = pos;
            }
            if let Some(o) = owner.filter(|_| next.is_some() && late) {
                self.nag(
                    o,
                    Nag::NoWay,
                    10,
                    NoticeKind::Info,
                    "Your ship found no beach to land on.".into(),
                    Some(pos.tile()),
                );
            }
            return;
        };
        let mut squad = self.units[i].cargo.remove(k);
        let id = squad.id;
        squad.pos = spot;
        squad.post = spot;
        let military = squad.kind.is_military();
        self.units.restore(squad);
        // From the beach they go where they were sent, or make room for the others.
        let goal = if self.step_cost(owner, at.tile()).is_some() && self.land.joined(spot.tile(), at.tile()) {
            at
        } else {
            spot
        };
        let to = self.resting_place(owner.into(), goal, Some(id)).unwrap_or(goal);
        if let Some(n) = self.units.index(id.0) {
            self.units[n].order = Order::Move { to, attack: military };
            self.send(n, to);
        }
    }

    // Fishing

    fn fish_step(&mut self, i: usize) {
        let u = &self.units[i];
        let (pos, Some(civ)) = (u.pos, u.owner) else { return };
        if self.tick < u.calm_until {
            return;
        }
        let idle = u.path.is_empty() && u.want.is_none();
        let scared = u.last_fight > 0 && self.tick < u.last_fight + 100;
        let Some(mut trip) = u.trip else {
            match self.shoal_near(i, civ) {
                Some(spot) => {
                    self.units[i].trip = Some(Trip {
                        spot,
                        leg: Leg::Out,
                        since: self.tick,
                        catch: 0.0,
                        pace: 18.0,
                    });
                    self.send(i, spot.center());
                }
                None => self.units[i].calm_until = self.tick + 100,
            }
            return;
        };
        match trip.leg {
            // Nets are not worth a life.
            Leg::Out | Leg::Nets { .. } if scared => {
                trip.catch = 0.0;
                self.head_home(i, civ, trip);
            }
            Leg::Out if pos.dist(trip.spot.center()) <= 1.4 => {
                let u = &mut self.units[i];
                u.path.clear();
                u.want = None;
                trip.leg = Leg::Nets {
                    until: self.tick + NETS_OUT,
                };
                u.trip = Some(trip);
            }
            Leg::Out if idle => self.give_up_trip(i),
            Leg::Nets { until } if self.tick >= until => {
                let food = mult(self.civs[usize::from(civ.0)].mods.food);
                trip.catch = CATCH * food * self.weather_output(BuildingKind::Fishery);
                self.head_home(i, civ, trip);
            }
            Leg::Home { to } => {
                let Some(b) = self.buildings.get(to.0).filter(|b| b.owner == civ && b.done) else {
                    return self.head_home(i, civ, trip);
                };
                if !self.beside(pos, b) {
                    if idle {
                        self.give_up_trip(i);
                    }
                    return;
                }
                self.civs[usize::from(civ.0)].gain(Resource::Food, trip.catch);
                let mins = (self.tick - trip.since).max(1) as f32 / MINUTE as f32;
                trip.pace += (trip.catch / mins - trip.pace) * 0.5;
                trip.catch = 0.0;
                trip.since = self.tick;
                trip.leg = Leg::Out;
                let u = &mut self.units[i];
                if scared {
                    // Wait in the harbour until the coast is clear.
                    u.trip = None;
                    u.path.clear();
                    u.want = None;
                    u.calm_until = self.tick + 300;
                    return;
                }
                u.trip = Some(trip);
                self.send(i, trip.spot.center());
            }
            _ => {}
        }
    }

    fn give_up_trip(&mut self, i: usize) {
        let u = &mut self.units[i];
        u.trip = None;
        u.calm_until = self.tick + 100;
    }

    fn head_home(&mut self, i: usize, civ: CivId, mut trip: Trip) {
        match self.home_port(civ, self.units[i].pos) {
            Some((to, berth)) => {
                trip.leg = Leg::Home { to };
                self.units[i].trip = Some(trip);
                self.send(i, berth);
            }
            None => self.give_up_trip(i),
        }
    }

    /// The nearest place to unload a catch, and where to moor there.
    fn home_port(&self, civ: CivId, from: Pos) -> Option<(BuildingId, Pos)> {
        (self.buildings.iter())
            .filter(|b| b.owner == civ && b.done && harbour(b.kind))
            .filter_map(|b| {
                let berth = (self.land.edge(b.at, b.size()))
                    .filter(|p| self.land.sea_joined(from.tile(), *p))
                    .map(TilePos::center)
                    .min_by(|a, b| a.dist(from).total_cmp(&b.dist(from)))?;
                Some((b.id, berth))
            })
            .min_by(|a, b| a.1.dist(from).total_cmp(&b.1.dist(from)))
    }

    /// The best shoal that no other boat works, close to both the boat and a harbour.
    fn shoal_near(&self, i: usize, civ: CivId) -> Option<TilePos> {
        let (me, pos) = (self.units[i].id, self.units[i].pos);
        let (_, port) = self.home_port(civ, pos)?;
        let taken: Vec<Pos> = (self.units.iter())
            .filter(|u| u.id != me)
            .filter_map(|u| u.trip.map(|t| t.spot.center()))
            .collect();
        (self.land.disc(pos, SHOALS))
            .filter(|p| self.land.tiles[self.land.idx(*p)].feature == Feature::Fish)
            .filter(|p| self.land.sea_joined(pos.tile(), *p))
            .filter(|p| taken.iter().all(|t| t.dist(p.center()) > 1.2))
            .min_by(|a, b| {
                let far = |p: &TilePos| p.center().dist(pos) + p.center().dist(port);
                far(a).total_cmp(&far(b))
            })
    }

    /// What a realm's boats bring in per minute.
    pub(crate) fn fishing_income(&self, civ: CivId) -> f32 {
        (self.units.iter())
            .filter(|u| u.owner == Some(civ))
            .filter_map(|u| u.trip.map(|t| t.pace))
            .sum()
    }

    // Pirates

    /// Where a cove's ships lie.
    fn cove_water(&self, camp: PoiId) -> Option<Pos> {
        let at = self.pois.get(camp.0)?.at;
        (self.land.disc(at.center(), 3.0))
            .filter(|p| self.land.open_water(*p))
            .map(TilePos::center)
            .min_by(|a, b| a.dist(at.center()).total_cmp(&b.dist(at.center())))
    }

    fn add_pirate(&mut self, camp: PoiId, phase: RaidPhase) {
        let Some(water) = self.cove_water(camp) else { return };
        let who = Mover {
            owner: None,
            afloat: true,
        };
        let at = self.resting_place(who, water, None).unwrap_or(water);
        let id = self.add_unit(UnitKind::PirateShip, None, at);
        if let Some(u) = self.units.get_mut(id.0) {
            u.raider = Some(Raider { camp, phase });
        }
    }

    /// The first inhabitants of a cove: a ship, and somebody to mind the fire.
    pub(crate) fn man_cove(&mut self, camp: PoiId) {
        self.add_pirate(camp, RaidPhase::Guard);
        self.garrison(camp, 1);
    }

    /// Recruiting and raiding, slower than on land.
    pub(crate) fn cove_step(&mut self, id: PoiId, mut camp: Camp) {
        let now = self.tick;
        if now >= camp.next_recruit {
            let moored = (self.units.iter())
                .filter(|u| u.kind == UnitKind::PirateShip)
                .filter(|u| {
                    u.raider
                        .is_some_and(|r| r.camp == id && !matches!(r.phase, RaidPhase::Raid { .. }))
                })
                .count();
            let years = ((now - camp.born) / TICKS_PER_YEAR) as usize;
            if moored < (1 + years / 3 + self.world_age() / 2).min(ANCHORAGE) {
                self.add_pirate(id, RaidPhase::Guard);
            }
            camp.next_recruit = now + (self.rng.range(3.0, 5.0) * MINUTE as f32) as u64;
        }
        if now >= camp.next_raid {
            camp.next_raid = now + (self.rng.range(7.0, 12.0) * MINUTE as f32) as u64;
            self.launch_pirates(id);
        }
        if let Some(p) = self.pois.get_mut(id.0) {
            p.camp = Some(camp);
        }
    }

    /// Everything of a realm's that pirates at `from` could sail to: ships first, then harbours.
    fn prey(&self, civ: CivId, from: Pos) -> impl Iterator<Item = (bool, Pos)> + '_ {
        let ships = (self.units.iter())
            .filter(move |u| u.owner == Some(civ) && u.kind.is_ship())
            .filter(move |u| self.land.sea_joined(from.tile(), u.pos.tile()))
            .map(|u| (true, u.pos));
        let ports = (self.buildings.iter())
            .filter(move |b| b.owner == civ && harbour(b.kind))
            .filter_map(move |b| {
                let berth = self.land.berth(b.at, b.size())?;
                (self.land.sea_joined(from.tile(), berth)).then_some((false, berth.center()))
            });
        ships.chain(ports)
    }

    /// Picks on whoever has something afloat to steal. Shares its pace with raids on land, so that realms by the sea
    /// are not raided more often than others.
    fn launch_pirates(&mut self, camp: PoiId) {
        let Some(home) = self.cove_water(camp) else { return };
        let mut best: Option<(f32, usize, f32)> = None;
        for c in 0..self.civs.len() {
            let civ = &self.civs[c];
            let id = CivId(c as u16);
            if civ.fallen || civ.protected_until > self.tick || self.tick < civ.next_raid || civ.pop < 25 {
                continue;
            }
            // Those who only fish from the shore are not worth the trip.
            let seafaring = (self.buildings.iter())
                .any(|b| b.owner == id && b.done && matches!(b.kind, BuildingKind::Dock | BuildingKind::Shipyard));
            let near = (self.prey(id, home))
                .map(|(_, p)| p.dist(home))
                .fold(f32::MAX, f32::min);
            if !seafaring || near > PIRATE_RANGE {
                continue;
            }
            let want = self.temptation(c);
            let score = want - near / 14.0;
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, c, want));
            }
        }
        let Some((_, c, want)) = best else { return };
        let civ = CivId(c as u16);
        let raided = (self.units.iter()).any(|u| {
            u.raider
                .is_some_and(|r| matches!(r.phase, RaidPhase::Raid { on, .. } if on == civ))
        });
        if raided {
            return;
        }
        let steward = self.civs[c].controller == Controller::Steward;
        let cap = if steward {
            1
        } else {
            (1 + self.civs[c].pop as usize / 90).min(4)
        };
        let bold = want * 0.4 * self.rng.range(0.75, 1.15);
        let n = (bold.round().max(1.0) as usize)
            .min(1 + self.civs[c].raids as usize)
            .min(cap);
        let rest = self.rng.range(6.0, 10.0) * if steward { 2.0 } else { 1.0 };
        self.civs[c].raids += 1;
        self.civs[c].next_raid = self.tick + (rest * MINUTE as f32) as u64;
        let phase = RaidPhase::Raid {
            on: civ,
            until: self.tick + PIRATE_RAID,
        };
        for _ in 0..n {
            self.add_pirate(camp, phase);
        }
        let text = match n {
            1 => "A pirate ship has been sighted, heading for your waters. Archers on the shore or a Galley will see \
                  it off."
                .to_string(),
            _ => format!("Pirates have been sighted: {n} ships are heading for your waters!"),
        };
        self.nag(civ, Nag::RaidSighted, 30, NoticeKind::Danger, text, Some(home.tile()));
    }

    pub(crate) fn pirate_orders(&mut self, i: usize, r: Raider) {
        let u = &self.units[i];
        let pos = u.pos;
        let idle = matches!(u.order, Order::Idle) && u.target.is_none() && u.want.is_none();
        match r.phase {
            RaidPhase::Guard => {
                if idle && !self.camp_alive(r.camp) {
                    self.set_phase(i, RaidPhase::Home);
                }
            }
            RaidPhase::Raid { on, until } => {
                let c = &self.civs[usize::from(on.0)];
                if self.tick > until || c.fallen || c.protected_until > self.tick || u.hp < 0.3 {
                    self.set_phase(i, RaidPhase::Home);
                    let u = &mut self.units[i];
                    u.target = None;
                    u.order = Order::Idle;
                    u.path.clear();
                    return;
                }
                if u.target.is_some() {
                    return;
                }
                // Traders on the move are the sweetest prize, but only while they can be caught.
                let near = (self.prey(on, pos))
                    .map(|(ship, p)| (p.dist(pos) * if ship && p.dist(pos) < 35.0 { 0.5 } else { 1.0 }, p))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, to)) = near
                    && (idle || u.heading.dist(to) > 5.0)
                {
                    let u = &mut self.units[i];
                    u.stance = Stance::Aggressive;
                    u.order = Order::Move { to, attack: true };
                    self.send(i, to);
                }
            }
            RaidPhase::Home => {
                let Some(home) = self.cove_water(r.camp).filter(|_| idle && self.camp_alive(r.camp)) else {
                    return;
                };
                if pos.dist(home) >= 5.0 {
                    let u = &mut self.units[i];
                    u.stance = Stance::HoldGround;
                    u.order = Order::Move {
                        to: home,
                        attack: false,
                    };
                    self.send(i, home);
                    return;
                }
                self.set_phase(i, RaidPhase::Guard);
                self.units[i].stance = Stance::Defensive;
                let moored = (self.units.iter())
                    .filter(|u| u.kind == UnitKind::PirateShip)
                    .filter(|u| {
                        u.raider
                            == Some(Raider {
                                phase: RaidPhase::Guard,
                                ..r
                            })
                    })
                    .count();
                if moored > ANCHORAGE {
                    let id = self.units[i].id;
                    self.retire(id);
                }
            }
        }
    }

    /// New pirates find a lonely stretch of coast as old coves are burnt out.
    pub(crate) fn settle_cove(&mut self) {
        let area = self.land.tiles.len();
        let coves = (self.pois.iter())
            .filter(|p| p.kind == PoiKind::PirateCove && p.spent.is_none())
            .count();
        if coves >= (area / 24_000).max(1) {
            return;
        }
        for _ in 0..400 {
            let i = self.rng.below(area);
            let at = self.land.pos_of(i);
            let t = self.land.tiles[i];
            let p = at.center();
            let lonely = t.owner.is_none()
                && t.terrain.buildable()
                && t.feature.clearable()
                && !t.road
                && self.land.building_at(at).is_none()
                && self.land.berth(at, 1).is_some()
                && !(self.buildings.iter()).any(|b| b.is_town() && b.center().dist(p) < 30.0)
                && !self.pois.iter().any(|o| o.at.center().dist(p) < 12.0)
                && !(self.civs.iter()).any(|c| !c.fallen && c.sight[i] == Sight::Visible);
            if lonely {
                self.land.set_feature(at, Feature::None);
                self.add_poi(PoiKind::PirateCove, at);
                return;
            }
        }
    }
}
