//! Training, moving and crowding of units. Fighting is in `combat`.

use crate::folk::Fate;
use crate::land::gap;
use crate::mods::mult;
use crate::naval::Mover;
use crate::*;
use CommandError as Er;
use hm_words::say;

const DT: f32 = 1.0 / TICKS_PER_SECOND as f32;
/// Path searches per tick, and how many tiles each may visit.
const PATHS_PER_TICK: usize = 4;
pub(crate) const PATH_NODES: usize = 14_000;
/// Beyond this many tiles as the crow flies a single search has little hope, so longer walks are planned in legs of
/// this many steps.
const ONE_GO: f32 = 160.0;
const LEG: usize = 80;
/// Elbow room between squads that share a side, in tiles, so that each can be told apart even on the march.
const PERSONAL_SPACE: f32 = 1.35;
/// The same between strangers, who may want to come within arm's reach.
const ARMS_LENGTH: f32 = 0.75;
/// Squads at rest keep this far apart, so that each can be seen and clicked.
const REST_SPACE: f32 = 1.7;
/// Ships need this much more room than squads.
const BERTH: f32 = 1.45;
/// How far a squad looks for a place to rest.
const REST_REACH: f32 = 10.0;
const MAX_QUEUE: usize = 8;
/// Squads of one realm, those in training and on board included.
const MAX_UNITS: usize = 200;
/// Side of a spatial bucket, in tiles.
const CELL: usize = 8;

/// Units bucketed by position, rebuilt every tick. Values are indices into the unit table.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cells {
    w: usize,
    h: usize,
    cells: Vec<Vec<u32>>,
}

impl Cells {
    fn rebuild(&mut self, land: &Land, units: &[Unit]) {
        self.w = usize::from(land.w).div_ceil(CELL);
        self.h = usize::from(land.h).div_ceil(CELL);
        self.cells.resize(self.w * self.h, Vec::new());
        for c in &mut self.cells {
            c.clear();
        }
        for (i, u) in units.iter().enumerate() {
            let c = self.cell(u.pos);
            self.cells[c].push(i as u32);
        }
    }
    fn cell(&self, p: Pos) -> usize {
        let t = p.tile();
        (usize::from(t.y) / CELL).min(self.h - 1) * self.w + (usize::from(t.x) / CELL).min(self.w - 1)
    }
    /// Unit indices in buckets touching a circle, in a fixed order.
    pub fn near(&self, p: Pos, r: f32) -> impl Iterator<Item = usize> + '_ {
        let lo = |v: f32| (v - r).max(0.0) as usize / CELL;
        let hi = |v: f32, n: usize| ((v + r).max(0.0) as usize / CELL + 1).min(n);
        let (x0, x1) = (lo(p.x), hi(p.x, self.w));
        (lo(p.y)..hi(p.y, self.h))
            .flat_map(move |y| (x0..x1).map(move |x| y * self.w + x))
            .flat_map(|c| self.cells[c].iter().map(|i| *i as usize))
    }
}

impl Sim {
    pub(crate) fn units_step(&mut self) {
        self.refresh_war();
        let mut cells = std::mem::take(&mut self.cells);
        cells.rebuild(&self.land, &self.units);
        self.cells = cells;
        let mut hits = Vec::new();
        for i in 0..self.units.len() {
            self.unit_step(i, &mut hits);
        }
        self.towers_step(&mut hits);
        self.separate();
        self.find_paths();
        self.apply_hits(hits);
    }

    /// Time to cross a tile relative to open ground, or `None` if `who` cannot enter it.
    pub(crate) fn step_cost(&self, who: impl Into<Mover>, p: TilePos) -> Option<f32> {
        let Mover { owner, afloat } = who.into();
        if afloat {
            return self.sail_cost(p);
        }
        let t = self.land.get(p)?;
        if let Some(id) = self.land.building_at(p) {
            let b = self.buildings.get(id.0)?;
            let open = b.kind == BuildingKind::Gate
                && b.done
                && owner.is_some_and(|o| o == b.owner || self.relation(o, b.owner) == Relation::Allied);
            if !open {
                return None;
            }
            return Some(if t.road { 1.0 / ROAD_SPEED } else { 1.0 });
        }
        if t.road {
            return Some(1.0 / ROAD_SPEED);
        }
        Some(t.terrain.move_cost()? * t.feature.move_cost())
    }

    /// Like [`Self::step_cost`], but people may also cut through the yards of their own realm's buildings.
    /// Walls stay walls.
    fn squeeze_cost(&self, who: Mover, p: TilePos, toll: f32) -> Option<f32> {
        self.step_cost(who, p).or_else(|| {
            let b = self.buildings.get(self.land.building_at(p)?.0)?;
            (!who.afloat && Some(b.owner) == who.owner && !matches!(b.kind, BuildingKind::Wall | BuildingKind::Gate))
                .then_some(toll)
        })
    }

    fn unit_step(&mut self, i: usize, hits: &mut Vec<combat::Hit>) {
        let u = &mut self.units[i];
        u.cooldown = u.cooldown.saturating_sub(1);
        u.moving = false;
        if self.tick > u.last_fight + 15 {
            u.shown_target = None;
        }
        if (self.tick + u64::from(u.id.0)).is_multiple_of(5) {
            self.pick_target(i);
        }
        if !self.fight(i, hits) {
            self.follow_path(i);
        }
        if !self.units[i].moving {
            self.units[i].run = 0;
        }
        self.rest(i);
        self.make_room(i);
    }

    /// Where a unit is, or will be once it has done what it was told.
    fn place_of(u: &Unit) -> Pos {
        match u.order {
            Order::Move { to, .. } => to,
            Order::Return => u.post,
            Order::Idle | Order::Attack(_) | Order::Board(_) | Order::Land { .. } => u.pos,
        }
    }

    /// An idle squad standing in another's spot, or in the middle of a road, steps aside.
    fn make_room(&mut self, i: usize) {
        let u = &self.units[i];
        let at_ease = u.order == Order::Idle
            && u.target.is_none()
            && u.path.is_empty()
            && u.want.is_none()
            && u.route.is_none()
            && u.trip.is_none()
            && !u.explore
            && self.tick > u.last_fight + 50;
        if !at_ease || !(self.tick + u64::from(u.id.0)).is_multiple_of(10) || self.tick < u.calm_until {
            return;
        }
        // The one that was there first stays.
        let space = Self::rest_space(u.mover()) - 0.05;
        let crowded = (self.units.iter()).any(|o| {
            o.id < u.id
                && o.route.is_none()
                && o.trip.is_none()
                && o.kind.is_ship() == u.kind.is_ship()
                && Self::place_of(o).dist(u.pos) < space
        });
        let on_road = u.stance != Stance::HoldGround && self.tile(u.pos.tile()).road;
        if !crowded && !on_road {
            return;
        }
        let (who, pos, military) = (u.mover(), u.pos, u.kind.is_military());
        match self.resting_place(who, pos, Some(u.id)) {
            Some(to) => {
                let u = &mut self.units[i];
                u.order = Order::Move { to, attack: military };
                self.send(i, to);
            }
            // Nowhere to go; no need to keep asking.
            None => self.units[i].calm_until = self.tick + 200,
        }
    }

    fn rest_space(who: Mover) -> f32 {
        REST_SPACE * if who.afloat { BERTH } else { 1.0 }
    }

    /// The free spot nearest to `near`: open ground off the road, clear of everyone else's.
    pub(crate) fn resting_place(&self, who: Mover, near: Pos, me: Option<UnitId>) -> Option<Pos> {
        let space = Self::rest_space(who);
        let taken: Vec<Pos> = (self.units.iter())
            .filter(|u| Some(u.id) != me && u.route.is_none() && u.kind.is_ship() == who.afloat)
            .map(Self::place_of)
            .filter(|p| p.dist(near) < REST_REACH + space)
            .collect();
        (self.land.disc(near, REST_REACH))
            .filter(|t| !self.tile(*t).road && self.step_cost(who, *t).is_some())
            .map(TilePos::center)
            .filter(|p| taken.iter().all(|o| o.dist(*p) >= space))
            .filter(|p| self.clear_line(who, near, *p))
            .min_by(|a, b| a.dist(near).total_cmp(&b.dist(near)))
    }

    /// Units at peace in their own land recover, faster near a healer.
    fn rest(&mut self, i: usize) {
        let u = &self.units[i];
        if u.hp >= 1.0 || self.tick < u.last_fight + 100 || !(self.tick + u64::from(u.id.0)).is_multiple_of(10) {
            return;
        }
        if u.kind.is_ship() {
            return self.refit(i);
        }
        let owner = u.owner;
        let friendly = match owner {
            None => true,
            Some(o) => (self.land.get(u.pos.tile()).and_then(|t| t.owner))
                .is_some_and(|t| t == o || self.relation(o, t) == Relation::Allied),
        };
        if !friendly {
            return;
        }
        let cared = owner.is_some_and(|o| self.civs[usize::from(o.0)].coverage[Service::Health.index()] > 0.3);
        let u = &mut self.units[i];
        u.hp = (u.hp + if cared { 0.016 } else { 0.008 }).min(1.0);
    }

    pub(crate) fn follow_path(&mut self, i: usize) {
        let Some(&next) = self.units[i].path.first() else {
            self.arrived(i);
            return;
        };
        let u = &self.units[i];
        let (who, pos) = (u.mover(), u.pos);
        let led = self.heroes.speed(u.id);
        let boost = who.owner.map_or(1.0, |o| {
            let civ = &self.civs[usize::from(o.0)];
            mult(civ.mods.speed + led)
                * if who.afloat && civ.knows(Tech::Navigation) {
                    1.2
                } else {
                    1.0
                }
        });
        let speed = u.def().speed * boost * self.weather_speed() * self.going(pos, who.afloat) * DT;
        let Some(cost) = self.squeeze_cost(who, pos.tile(), 1.6) else {
            // Something was built on top of it.
            if let Some(p) = self.open_spot(who, pos) {
                self.units[i].pos = p;
            }
            return;
        };
        let step = speed / if who.afloat { naval::drag(cost) } else { cost };
        let d = pos.dist(next);
        // In a crowd nobody gets to stand on a corner exactly, and all would push for it for ever in a narrow pass.
        if step < d
            && d < PERSONAL_SPACE
            && let Some(&after) = self.units[i].path.get(1)
            && self.clear_line(who, pos, after)
        {
            self.units[i].path.remove(0);
            return self.follow_path(i);
        }
        let to = if d <= step {
            next
        } else {
            Pos::new(pos.x + (next.x - pos.x) / d * step, pos.y + (next.y - pos.y) / d * step)
        };
        let free = |s: &Self, p: Pos| p.tile() == pos.tile() || s.squeeze_cost(who, p.tile(), 1.6).is_some();
        // Slide along obstacles rather than stopping dead.
        let slide = [to, Pos::new(to.x, pos.y), Pos::new(pos.x, to.y)]
            .into_iter()
            .find(|p| free(self, *p));
        let tick = self.tick;
        let u = &mut self.units[i];
        let blocked = slide.is_none_or(|p| p != to && p.dist(pos) < step * 0.2);
        if let Some(p) = slide {
            u.pos = p;
            u.moving = true;
            u.run = u.run.saturating_add(1);
        }
        if d <= step && slide == Some(to) {
            u.path.remove(0);
            u.stuck = 0;
        }
        if blocked {
            u.stuck += 1;
            if u.stuck.is_multiple_of(8) {
                let goal = *u.path.last().unwrap_or(&next);
                u.path.clear();
                if u.stuck < 40 {
                    u.want = Some((goal, tick));
                } else {
                    u.stuck = 0;
                    self.halt(i);
                }
            }
        }
    }

    /// Gives up on a walk that leads nowhere.
    fn halt(&mut self, i: usize) {
        let u = &mut self.units[i];
        if let Order::Move { to, .. } = u.order {
            u.order = Order::Idle;
            u.post = u.pos;
            u.target = None;
            // Stopping just short needs no explanation.
            if let Some(o) = u.owner.filter(|_| u.pos.dist(to) > 8.0) {
                let (at, text) = (u.pos.tile(), say!("Found no way there: {unit}.", unit = u.kind.word()));
                self.nag(o, Nag::NoWay, 10, NoticeKind::Info, text, Some(at));
            }
        } else if u.order == Order::Return {
            u.order = Order::Idle;
            u.post = u.pos;
        }
    }

    /// Out of path: either done, or still waiting for one.
    fn arrived(&mut self, i: usize) {
        let u = &self.units[i];
        if u.want.is_some() {
            return;
        }
        // Halted halfway through somebody's yard: step back outside.
        let (who, pos) = (u.mover(), u.pos);
        if self.step_cost(who, pos.tile()).is_none()
            && let Some(p) = self.open_spot(who, pos)
        {
            self.units[i].pos = p;
        }
        // Only at the end of a leg of a longer walk?
        let goal = match self.units[i].order {
            Order::Move { to, .. } => Some(to),
            Order::Return => Some(self.units[i].post),
            Order::Idle | Order::Attack(_) | Order::Board(_) | Order::Land { .. } => None,
        };
        if let Some(to) = goal
            && self.way_left(who, self.units[i].pos, to).is_some()
        {
            self.send(i, to);
            return;
        }
        let u = &mut self.units[i];
        match u.order {
            Order::Move { .. } => {
                u.order = Order::Idle;
                u.post = u.pos;
                u.target = None;
            }
            Order::Return => u.order = Order::Idle,
            Order::Idle | Order::Attack(_) | Order::Board(_) | Order::Land { .. } => {}
        }
    }

    pub(crate) fn send(&mut self, i: usize, to: Pos) {
        let tick = self.tick;
        let u = &mut self.units[i];
        // Changing its mind does not cost a unit its place in the queue.
        u.want = Some((to, u.want.map_or(tick, |w| w.1)));
        u.heading = to;
        u.stuck = 0;
    }

    /// Serves path requests, a few per tick: every realm's oldest first, then every realm's second, and so on, so that
    /// nobody's army keeps the others waiting.
    fn find_paths(&mut self) {
        let mut waiting: Vec<(usize, u64, usize)> = (self.units.iter().enumerate())
            .filter_map(|(i, u)| u.want.map(|(_, t)| (0, t, i)))
            .collect();
        waiting.sort_unstable();
        // One place for each realm and one for all raiders.
        let mut asked = vec![0; self.civs.len() + 1];
        for (rank, _, i) in &mut waiting {
            let n = &mut asked[self.units[*i].owner.map_or(self.civs.len(), |o| usize::from(o.0))];
            *rank = *n;
            *n += 1;
        }
        waiting.sort_unstable();
        let mut searches = 0;
        for (_, _, i) in waiting {
            if searches >= PATHS_PER_TICK {
                break;
            }
            searches += self.serve_path(i);
        }
    }

    /// Finds the way a unit asked for, or decides what to do if there is none. Returns the number of searches it took.
    fn serve_path(&mut self, i: usize) -> usize {
        let u = &mut self.units[i];
        let Some((to, _)) = u.want.take() else { return 0 };
        let u = &self.units[i];
        let (who, pos) = (u.mover(), u.pos);
        // Casual chases give up sooner than deliberate orders.
        let casual = u.explore || u.target.is_some() && !matches!(u.order, Order::Attack(_));
        let short = |s: &Self, p: Option<&Vec<Pos>>| {
            let end = p.and_then(|p| p.last().copied()).unwrap_or(pos);
            s.way_left(who, end, to)
        };
        let goal = self.foothold(who, pos, to);
        let joined = goal.is_some_and(|g| self.linked(who, pos.tile(), g.tile()));
        // A harbour may have a pond at its back door.
        let to = goal.filter(|_| who.afloat && joined).unwrap_or(to);
        let nodes = match (joined, casual) {
            // Across the water: just walk to the near shore.
            (false, _) => 1200,
            (true, true) => 3500,
            (true, false) => PATH_NODES,
        };
        let in_legs = joined && !casual;
        let mut searches = 1;
        let mut leg = false;
        let mut path = if in_legs && pos.dist(to) > ONE_GO {
            None
        } else {
            self.path_for(who, pos, to, nodes)
        };
        if in_legs && let Some(goal) = short(self, path.as_ref()) {
            // Too far or too winding for one search.
            searches += 1;
            path = self.next_leg(who, pos, goal, path);
            leg = path.is_some();
        }
        let end = path.as_ref().and_then(|p| p.last().copied()).unwrap_or(pos);
        let no_closer =
            !leg && end.dist(pos) <= 1.0 && end.dist(to) > 1.5 && (!joined || short(self, path.as_ref()).is_some());
        let lost = path.is_none();
        let u = &mut self.units[i];
        u.path = path.unwrap_or_default();
        if u.explore {
            if lost {
                // A scout with nowhere to go catches its breath before trying elsewhere.
                u.calm_until = self.tick + 50;
            }
        } else if let Some(r) = u.route {
            // Progress on a long road is no failure.
            if leg && let Some(r) = self.routes.get_mut(r.0) {
                r.failures = 0;
            }
        } else if no_closer {
            u.path.clear();
            if u.target.is_some() {
                self.break_through(i);
            } else {
                self.halt(i);
            }
        }
        searches
    }

    /// Where to stand to be at `to`: right there, or on the nearest open ground.
    fn foothold(&self, who: Mover, from: Pos, to: Pos) -> Option<Pos> {
        if who.afloat {
            return self.mooring(from, to);
        }
        match self.step_cost(who, to.tile()) {
            Some(_) => Some(to),
            None => self.open_spot(who, to),
        }
    }

    /// The spot still to be reached if someone at `from` is on the same landmass as `to` but not there yet.
    fn way_left(&self, who: Mover, from: Pos, to: Pos) -> Option<Pos> {
        if from.dist(to) <= 2.0 {
            return None;
        }
        self.foothold(who, from, to)
            .filter(|g| from.dist(to) > g.dist(to) + 2.0 && self.linked(who, from.tile(), g.tile()))
    }

    /// The next stretch of a walk that no single search can cover. `direct` is as far as a search for `goal` itself
    /// came. Every leg ends closer to the goal as the land lies, so a walk in legs always comes to an end.
    fn next_leg(&self, who: Mover, from: Pos, goal: Pos, direct: Option<Vec<Pos>>) -> Option<Vec<Pos>> {
        let steps = self.land.steps_to(goal.tile(), from.tile(), who.afloat);
        let here = steps[self.land.idx(from.tile())];
        let closer =
            |p: &Vec<Pos>| (p.last()).is_some_and(|l| steps[self.land.idx(l.tile())].saturating_add(2) <= here);
        let via = self.land.downhill(&steps, from.tile(), goal.tile(), LEG);
        (self.path_for(who, from, via.center(), PATH_NODES).filter(closer)).or_else(|| direct.filter(closer))
    }

    /// How many more squads a realm may have.
    pub(crate) fn room_for_squads(&self, civ: CivId) -> usize {
        let queues = self.buildings.iter().filter(|b| b.owner == civ).map(|b| b.queue.len());
        let army = self
            .units
            .iter()
            .filter(|u| u.owner == Some(civ))
            .map(|u| 1 + u.cargo.len());
        MAX_UNITS.saturating_sub(queues.chain(army).sum())
    }

    /// The way between two places, as far as it can be found within so many steps of the search.
    pub(crate) fn path_for(&self, who: impl Into<Mover>, from: Pos, to: Pos, nodes: usize) -> Option<Vec<Pos>> {
        let who = who.into();
        let (w, h) = (self.land.w, self.land.h);
        let cost = |p: TilePos| self.step_cost(who, p);
        let path = pathfind::find_path(w, h, &cost, from, to, nodes);
        let end = path.as_ref().and_then(|p| p.last().copied()).unwrap_or(from);
        // Hemmed in by our own houses? Nobody starves behind a neighbour's fence.
        if who.afloat || who.owner.is_none() || end.dist(to) < 3.6 || end.dist(from) > 12.0 {
            return path;
        }
        let goal = match self.step_cost(who, to.tile()) {
            Some(_) => to,
            None => self.open_spot(who, to)?,
        };
        let cost = |p: TilePos| self.squeeze_cost(who, p, 7.0);
        let round = pathfind::find_path(w, h, &cost, from, goal, nodes);
        let closer = |p: &Vec<Pos>| p.last().is_some_and(|l| l.dist(to) + 2.0 < end.dist(to));
        round.filter(closer).or(path)
    }

    /// Whether a straight walk between two nearby points stays on open ground.
    pub(crate) fn clear_line(&self, who: impl Into<Mover>, a: Pos, b: Pos) -> bool {
        let who = who.into();
        let n = (a.dist(b) / 0.35).ceil().clamp(1.0, 60.0) as u32;
        (1..=n).all(|k| {
            let t = k as f32 / n as f32;
            let p = Pos::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
            self.step_cost(who, p.tile()).is_some()
        })
    }

    /// Nudges apart units that stand on top of each other.
    fn separate(&mut self) {
        for i in 0..self.units.len() {
            let a = &self.units[i];
            if a.route.is_some() || (self.tick + u64::from(a.id.0)) & 1 == 0 {
                continue;
            }
            let (mut px, mut py) = (0.0, 0.0);
            let afloat = a.kind.is_ship();
            for j in self.cells.near(a.pos, PERSONAL_SPACE * BERTH) {
                let b = &self.units[j];
                if i == j || b.route.is_some() || b.kind.is_ship() != afloat {
                    continue;
                }
                let d = a.pos.dist(b.pos);
                let room = if a.owner == b.owner {
                    PERSONAL_SPACE
                } else {
                    ARMS_LENGTH
                } * if afloat { BERTH } else { 1.0 };
                if d >= room {
                    continue;
                }
                let push = (room - d) * 0.4;
                if d > 0.01 {
                    px += (a.pos.x - b.pos.x) / d * push;
                    py += (a.pos.y - b.pos.y) / d * push;
                } else {
                    // Exactly on top of each other: part ways by id.
                    let angle = a.id.0 as f32 * 2.4;
                    px += angle.cos() * push;
                    py += angle.sin() * push;
                }
            }
            if px == 0.0 && py == 0.0 {
                continue;
            }
            let len = px.hypot(py).max(0.001);
            let k = len.min(0.2) / len;
            let p = Pos::new(a.pos.x + px * k, a.pos.y + py * k);
            if p.x > 0.0 && p.y > 0.0 && self.step_cost(a.mover(), p.tile()).is_some() {
                self.units[i].pos = p;
            }
        }
    }

    // Training

    pub(crate) fn train(&mut self, civ: CivId, id: BuildingId, kind: UnitKind) -> Result<(), CommandError> {
        let c = usize::from(civ.0);
        let b = self.own_building(civ, id)?;
        let def = kind.def();
        if !b.def().trains.contains(&kind) || !def.trainable || !kind.exists() {
            return Err(Er::Invalid);
        }
        if !b.done {
            return Err(Er::NotNow);
        }
        if let Some(t) = def.tech
            && !self.civs[c].knows(t)
        {
            return Err(Er::NeedsTech(t));
        }
        if b.queue.len() >= MAX_QUEUE || self.room_for_squads(civ) == 0 {
            return Err(Er::LimitReached);
        }
        let few = match kind {
            UnitKind::Caravan => self.caravan_limit(civ),
            UnitKind::Pilgrim => self.pilgrim_limit(civ),
            UnitKind::TradeShip | UnitKind::FishingBoat => self.fleet_limit(civ, kind),
            _ => usize::MAX,
        };
        if few < usize::MAX && self.count_kind(civ, kind) >= few {
            return Err(Er::LimitReached);
        }
        let me = &mut self.civs[c];
        if me.pop < def.pop + 4 {
            return Err(Er::NotEnoughPeople);
        }
        me.pay(def.cost)?;
        me.pop -= def.pop;
        if let Some(b) = self.buildings.get_mut(id.0) {
            b.queue.push(kind);
        }
        Ok(())
    }

    /// Squads of a kind, those in training and aboard ships included.
    fn count_kind(&self, civ: CivId, kind: UnitKind) -> usize {
        let is = |k: &UnitKind| *k == kind;
        (self.units.iter())
            .filter(|u| u.owner == Some(civ))
            .flat_map(|u| std::iter::once(u).chain(&u.cargo))
            .filter(|u| is(&u.kind))
            .count()
            + (self.buildings.iter())
                .filter(|b| b.owner == civ)
                .map(|b| b.queue.iter().filter(|k| is(k)).count())
                .sum::<usize>()
    }
    /// Every town supports one caravan, every place of trade two more.
    fn caravan_limit(&self, civ: CivId) -> usize {
        (self.buildings.iter())
            .filter(|b| b.owner == civ && b.done)
            .map(|b| match b.kind {
                BuildingKind::TownCenter => 1,
                BuildingKind::Market | BuildingKind::Dock | BuildingKind::TradingPost => 2,
                _ => 0,
            })
            .sum()
    }

    pub(crate) fn cancel_train(&mut self, civ: CivId, id: BuildingId, index: u8) -> Result<(), CommandError> {
        self.own_building(civ, id)?;
        let b = self.buildings.get_mut(id.0).ok_or(Er::Gone)?;
        let index = usize::from(index);
        if index >= b.queue.len() {
            return Err(Er::Gone);
        }
        let kind = b.queue.remove(index);
        if index == 0 {
            b.train = 0.0;
        }
        let c = &mut self.civs[usize::from(civ.0)];
        c.pop += kind.def().pop;
        c.refund(kind.def().cost, 1.0);
        Ok(())
    }

    /// One second of drill in every barracks of a realm.
    pub(crate) fn train_step(&mut self, mine: &[usize]) {
        for &i in mine {
            let b = &mut self.buildings[i];
            let Some(&kind) = b.queue.first() else { continue };
            if !b.active() {
                continue;
            }
            let civ = b.owner;
            b.train += mult(self.civs[usize::from(civ.0)].mods.train) / kind.def().train_secs.max(1.0);
            if b.train < 1.0 {
                continue;
            }
            b.train = 0.0;
            b.queue.remove(0);
            let (door, rally) = (
                Pos::new(b.center().x, f32::from(b.at.y) + b.size() as f32 + 0.5),
                b.rally,
            );
            let who = Mover {
                owner: Some(civ),
                afloat: kind.is_ship(),
            };
            let slip = (self.land.berth(b.at, b.size())).filter(|_| who.afloat);
            let at = match slip {
                Some(p) => p.center(),
                None => self.open_spot(who, door).unwrap_or(door),
            };
            let id = self.add_unit(kind, Some(civ), at);
            // Without a rally point, new squads line up around their building.
            let rally = rally.and_then(|p| if who.afloat { self.mooring(at, p) } else { Some(p) });
            let to = rally.or_else(|| self.resting_place(who, at, Some(id)));
            if let (Some(to), Some(n)) = (to, self.units.index(id.0)) {
                self.units[n].order = Order::Move { to, attack: false };
                self.send(n, to);
            }
        }
    }

    pub(crate) fn add_unit(&mut self, kind: UnitKind, owner: Option<CivId>, at: Pos) -> UnitId {
        let id = UnitId(self.new_id());
        self.units.push(Unit {
            id,
            kind,
            owner,
            pos: at,
            hp: 1.0,
            xp: 0.0,
            stance: Stance::Defensive,
            order: Order::Idle,
            post: at,
            target: None,
            path: Vec::new(),
            want: None,
            heading: at,
            stuck: 0,
            cooldown: 0,
            run: 0,
            last_fight: 0,
            calm_until: 0,
            balked_until: 0,
            explore: false,
            route: None,
            raider: None,
            shown_target: None,
            moving: false,
            cargo: Vec::new(),
            trip: None,
        });
        id
    }

    // Orders

    /// The indices of those units in the list that belong to `civ`, without duplicates.
    pub(crate) fn own_units(&self, civ: CivId, ids: &[UnitId]) -> Result<Vec<usize>, CommandError> {
        let mut found: Vec<usize> = (ids.iter().take(2048))
            .filter_map(|id| self.units.index(id.0))
            .collect();
        found.sort_unstable();
        found.dedup();
        if found.is_empty() {
            return Err(Er::Gone);
        }
        found.retain(|&i| self.units[i].owner == Some(civ));
        if found.is_empty() { Err(Er::NotYours) } else { Ok(found) }
    }

    /// Drops whatever a unit was doing. Caravans leave their route.
    pub(crate) fn free_unit(&mut self, i: usize) {
        let u = &mut self.units[i];
        u.target = None;
        u.path.clear();
        u.want = None;
        u.explore = false;
        u.calm_until = 0;
        u.balked_until = 0;
        u.order = Order::Idle;
        u.post = u.pos;
        u.trip = None;
        if let Some(r) = u.route.take() {
            self.routes.remove(r.0);
        }
    }

    pub(crate) fn order_move(&mut self, civ: CivId, ids: &[UnitId], to: Pos, attack: bool) -> Result<(), CommandError> {
        let units = self.own_units(civ, ids)?;
        let to = self.on_map(to).ok_or(Er::Invalid)?;
        // Ships and squads ordered to the same place each go as far as they can.
        let (ships, squads): (Vec<usize>, Vec<usize>) = units.into_iter().partition(|i| self.units[*i].kind.is_ship());
        let mut places = Vec::new();
        if !squads.is_empty() {
            places.extend(self.formation(Some(civ).into(), squads, to));
        }
        if let Some(first) = ships.first() {
            match self.mooring(self.units[*first].pos, to) {
                Some(to) => places.extend(self.formation(self.units[*first].mover(), ships, to)),
                None if places.is_empty() => return Err(Er::NoSeaWay),
                None => {}
            }
        }
        for (i, spot) in places {
            let waiting = self.units[i].want;
            self.free_unit(i);
            self.units[i].want = waiting;
            self.units[i].order = Order::Move { to: spot, attack };
            self.send(i, spot);
        }
        Ok(())
    }

    /// Gives every unit its own slot around the destination: fighters in front, archers behind them, engines and
    /// civilians at the back. A single unit goes exactly where it is told.
    pub(crate) fn formation(&self, who: Mover, mut units: Vec<usize>, to: Pos) -> Vec<(usize, Pos)> {
        if units.len() == 1 {
            return vec![(units[0], to)];
        }
        let anchor = match self.step_cost(who, to.tile()) {
            Some(_) => to,
            None => self.open_spot(who, to).unwrap_or(to),
        };
        // A sunflower spiral packs evenly; slots on roads are kept for when nothing else is left.
        let (mut slots, mut roads) = (Vec::new(), Vec::new());
        for k in 0..units.len() * 3 + 12 {
            if slots.len() == units.len() {
                break;
            }
            let (r, a) = (Self::rest_space(who) * (k as f32).sqrt(), k as f32 * 2.399_963);
            let Some(p) = self.on_map(Pos::new(anchor.x + r * a.cos(), anchor.y + r * a.sin())) else {
                continue;
            };
            if self.clear_line(who, anchor, p) {
                if self.tile(p.tile()).road {
                    roads.push(p)
                } else {
                    slots.push(p)
                }
            }
        }
        slots.extend(roads);
        slots.truncate(units.len());
        // No room for everyone: the rest crowd in and sort themselves out on arrival.
        slots.resize(units.len(), anchor);
        let n = units.len() as f32;
        let from = units.iter().fold(Pos::default(), |s, i| {
            Pos::new(s.x + self.units[*i].pos.x / n, s.y + self.units[*i].pos.y / n)
        });
        let (dx, dy) = (anchor.x - from.x, anchor.y - from.y);
        slots.sort_by(|a, b| (b.x * dx + b.y * dy).total_cmp(&(a.x * dx + a.y * dy)));
        units.sort_by_key(|i| {
            let class = self.units[*i].def().class;
            let row = match class {
                UnitClass::Infantry | UnitClass::Spear | UnitClass::Cavalry | UnitClass::Ship => 0,
                UnitClass::Ranged => 1,
                UnitClass::Siege | UnitClass::Civilian => 2,
            };
            (row, self.units[*i].id)
        });
        units.into_iter().zip(slots).collect()
    }

    pub(crate) fn order_attack(&mut self, civ: CivId, ids: &[UnitId], target: Target) -> Result<(), CommandError> {
        let mut units = self.own_units(civ, ids)?;
        let (owner, pos) = match target {
            Target::Unit(t) => {
                let u = self.units.get(t.0).ok_or(Er::Gone)?;
                (u.owner, u.pos)
            }
            Target::Building(t) => {
                let b = self.buildings.get(t.0).ok_or(Er::Gone)?;
                (Some(b.owner), b.center())
            }
        };
        let visible = match target {
            Target::Unit(_) => self.can_see(civ, pos.tile()),
            Target::Building(_) => self.explored(usize::from(civ.0), pos.tile()),
        };
        if !visible {
            return Err(Er::Gone);
        }
        if let Some(o) = owner {
            if o == civ {
                return Err(Er::Invalid);
            }
            match self.relation(civ, o) {
                Relation::War => {}
                _ if self.civs[usize::from(o.0)].protected_until > self.tick => return Err(Er::Protected),
                Relation::Neutral => return Err(Er::NotNow),
                _ => return Err(Er::PactInForce),
            }
        }
        let afloat = matches!(target, Target::Unit(t) if self.units.get(t.0).is_some_and(|u| u.kind.is_ship()));
        units.retain(|&i| naval::can_strike(self.units[i].kind, afloat));
        if units.is_empty() {
            return Err(Er::Invalid);
        }
        for i in units {
            self.free_unit(i);
            self.units[i].order = Order::Attack(target);
            self.units[i].target = Some(target);
        }
        Ok(())
    }

    pub(crate) fn order_stop(&mut self, civ: CivId, ids: &[UnitId]) -> Result<(), CommandError> {
        for i in self.own_units(civ, ids)? {
            self.free_unit(i);
            if self.units[i].kind == UnitKind::FishingBoat {
                // A rest from the nets, or it would be off again at once.
                self.units[i].calm_until = self.tick + 1200;
            }
        }
        Ok(())
    }

    pub(crate) fn set_stance(&mut self, civ: CivId, ids: &[UnitId], stance: Stance) -> Result<(), CommandError> {
        for i in self.own_units(civ, ids)? {
            self.units[i].stance = stance;
        }
        Ok(())
    }

    pub(crate) fn auto_explore(&mut self, civ: CivId, ids: &[UnitId], on: bool) -> Result<(), CommandError> {
        let mut units = self.own_units(civ, ids)?;
        units.retain(|&i| naval::explores(self.units[i].kind));
        if units.is_empty() {
            return Err(Er::Invalid);
        }
        for i in units {
            if self.units[i].explore != on {
                self.free_unit(i);
                self.units[i].explore = on;
            }
        }
        Ok(())
    }

    pub(crate) fn disband(&mut self, civ: CivId, ids: &[UnitId]) -> Result<(), CommandError> {
        let units = self.own_units(civ, ids)?;
        let gone: Vec<UnitId> = units.iter().map(|&i| self.units[i].id).collect();
        for id in gone {
            if let Some(i) = self.units.index(id.0) {
                self.free_unit(i);
            }
            if let Some(u) = self.units.remove(id.0) {
                // At home they rejoin the townsfolk; abroad they scatter.
                let home = self.land.get(u.pos.tile()).and_then(|t| t.owner) == Some(civ);
                let back = if home { u.crew() } else { 0 };
                self.civs[usize::from(civ.0)].pop += back;
                self.folk.end(&u, Fate::Dismissed, back);
            }
        }
        Ok(())
    }

    /// Clamps a position to the map. `None` for NaN and infinities.
    pub(crate) fn on_map(&self, p: Pos) -> Option<Pos> {
        (p.x.is_finite() && p.y.is_finite()).then(|| {
            Pos::new(
                p.x.clamp(0.1, f32::from(self.land.w) - 0.1),
                p.y.clamp(0.1, f32::from(self.land.h) - 0.1),
            )
        })
    }

    pub(crate) fn beside(&self, p: Pos, b: &Building) -> bool {
        gap(p, b.at, b.size()) <= 1.7
    }
}
