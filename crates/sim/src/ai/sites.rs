//! Where to put things: street plans, scoring of building sites, roads and walls.

use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Streets are kept free this far from the town hall.
const PLAN: i32 = 14;
/// Half the side of the square searched around each town hall.
const SEARCH: i32 = 20;

type Spot = (i32, i32);

impl Town {
    /// Position relative to the town hall, in the town's own orientation.
    fn local(&self, x: i32, y: i32) -> (i32, i32) {
        let (dx, dy) = (x - self.x, y - self.y);
        if self.turned { (dy, dx) } else { (dx, dy) }
    }
    /// Whether this tile is meant to be a street. The plan is a ring around the hall, a high street through it and
    /// side streets every five tiles, which leaves strips for two rows of houses.
    pub(super) fn street(&self, x: i32, y: i32) -> bool {
        let (dx, dy) = self.local(x, y);
        let (ax, ay) = (dx.abs(), dy.abs());
        if ax > PLAN || ay > PLAN {
            return false;
        }
        ax.max(ay) == 2 || ay == 2 || ay == 7 || ay == 12 || (ax == 0 && ay > 2) || (ax == 9 && ay < 12)
    }
    /// The strips left and right of the hall, meant for big public buildings.
    fn forum(&self, x: i32, y: i32) -> bool {
        let (dx, dy) = self.local(x, y);
        dy.abs() <= 1 && (3..=8).contains(&dx.abs())
    }
}

impl Mind<'_> {
    fn taken(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.taken[(y * self.w + x) as usize]
    }

    /// Whether our people could build on this tile.
    fn ground(&self, x: i32, y: i32) -> bool {
        !self.taken(x, y)
            && self
                .tile(x, y)
                .is_some_and(|t| t.owner == Some(self.me) && t.terrain.buildable() && t.feature.clearable() && !t.road)
    }

    fn fits(&self, kind: BuildingKind, at: TilePos) -> bool {
        square(kind, at).all(|(x, y)| self.ground(x, y))
    }

    pub(super) fn features(&self, c: Pos, r: f32, wanted: &[Feature]) -> usize {
        let ri = r.ceil() as i32;
        let (cx, cy) = (c.x.floor() as i32, c.y.floor() as i32);
        let mut n = 0;
        for y in cy - ri..=cy + ri {
            for x in cx - ri..=cx + ri {
                let (dx, dy) = (x as f32 + 0.5 - c.x, y as f32 + 0.5 - c.y);
                if dx * dx + dy * dy <= r * r && self.tile(x, y).is_some_and(|t| wanted.contains(&t.feature)) {
                    n += 1;
                }
            }
        }
        n
    }

    /// How well a workplace would do here; 1 is nominal, 0 useless.
    pub(super) fn quality(&self, kind: BuildingKind, at: TilePos) -> f32 {
        let def = kind.def();
        match def.site {
            Site::Any => 1.0,
            Site::Near {
                features,
                radius,
                ideal,
            } => {
                let r = radius as f32 + def.size as f32 / 2.0;
                (self.features(center(kind, at), r, features) as f32 / ideal as f32).min(1.0)
            }
            Site::Fertile => {
                let sum: f32 = square(kind, at)
                    .filter_map(|(x, y)| self.tile(x, y))
                    .map(|t| t.fertility())
                    .sum();
                sum / (def.size * def.size) as f32
            }
            Site::Shore => {
                if !border(kind, at).any(|(x, y)| self.tile(x, y).is_some_and(|t| t.terrain.is_water())) {
                    0.0
                } else if kind == BuildingKind::Fishery {
                    (0.5 + 0.2 * self.features(center(kind, at), def.radius, &[Feature::Fish]) as f32).min(1.3)
                } else {
                    // Ships cannot sail on a pond.
                    match (self.sim.land.berth(at, def.size), kind) {
                        (Some(_), _) => 1.0,
                        (None, BuildingKind::Shipyard) => 0.0,
                        _ => 0.6,
                    }
                }
            }
        }
    }

    /// The best place for a building in any of our towns, with its score.
    pub(super) fn find_site(&self, kind: BuildingKind) -> Option<(TilePos, f32)> {
        let scorer = Scorer::new(self, kind);
        // Nobody lays foundations in the middle of a fight.
        let battle = self.mem.alarm.filter(|a| self.now < a.1 + MINUTE).map(|a| a.0.center());
        let mut best: Option<(TilePos, f32)> = None;
        for (n, town) in self.towns.iter().enumerate().filter(|t| t.1.done) {
            let bias = scorer.town_bias(town, n);
            for y in (town.y - SEARCH).max(0)..=town.y + SEARCH {
                for x in (town.x - SEARCH).max(0)..=town.x + SEARCH {
                    let at = TilePos::new(x as u16, y as u16);
                    // The corner tile alone rules out most places.
                    if !self.ground(x, y) || !self.fits(kind, at) {
                        continue;
                    }
                    let c = center(kind, at);
                    if self
                        .towns
                        .iter()
                        .any(|o| o.id != town.id && o.center.dist(c) < town.center.dist(c))
                    {
                        continue;
                    }
                    if self.mem.bad_sites.iter().any(|b| b.0 == kind && b.1 == at)
                        || battle.is_some_and(|p| p.dist(c) < 12.0)
                    {
                        continue;
                    }
                    if let Some(s) = scorer.score(town, at).map(|s| s + bias)
                        && best.is_none_or(|b| s > b.1)
                    {
                        best = Some((at, s));
                    }
                }
            }
        }
        best
    }

    /// Houses that still go without a service.
    pub(super) fn unserved(&self, s: Service) -> usize {
        let sources: Vec<(Pos, f32)> = self.sources(s);
        self.mine
            .iter()
            .filter(|b| b.kind == BuildingKind::House)
            .filter(|b| {
                let c = center(b.kind, b.at);
                !sources.iter().any(|(p, r)| p.dist(c) <= *r)
            })
            .count()
    }

    /// Where a service comes from, sites under construction included.
    fn sources(&self, s: Service) -> Vec<(Pos, f32)> {
        self.mine
            .iter()
            .filter(|b| b.kind.def().services.contains(&s))
            .map(|b| (center(b.kind, b.at), b.kind.def().radius))
            .collect()
    }

    // -- roads and walls --

    /// Joins buildings to the road network, a stretch at a time, streets of the town plan first.
    pub(super) fn roads(&mut self) {
        let spare = self.purse[Resource::Stone.index()];
        let keep = if self.count_done(BuildingKind::Well) == 0 {
            45.0
        } else {
            25.0
        };
        if spare < keep + 12.0 || !self.mem.take(Chore::Roads, self.now, 5 * SECOND) {
            return;
        }
        let linked = self.linked_roads();
        let idx = |x: i32, y: i32| (y * self.w + x) as usize;
        let joined = |b: &BuildingView| {
            border(b.kind, b.at).any(|(x, y)| x >= 0 && y >= 0 && x < self.w && y < self.h && linked[idx(x, y)])
        };
        // Workplaces gain from roads; homes only look better for them.
        let wealthy = spare > 110.0;
        let next = self
            .mine
            .iter()
            .filter(|b| {
                !matches!(
                    b.kind,
                    BuildingKind::TownCenter | BuildingKind::Wall | BuildingKind::Gate
                )
            })
            .filter(|b| b.kind.def().workers > 0 || wealthy)
            .filter(|b| self.mem.due(Chore::Road(b.id), self.now) && !joined(b))
            .min_by_key(|b| {
                let d = self.home_dist(center(b.kind, b.at));
                (b.kind.def().workers == 0, d as i32, b.id)
            })
            .map(|b| (b.id, b.kind, b.at));
        let Some((id, kind, at)) = next else {
            if wealthy && self.towns.len() > 1 {
                self.link_towns(&linked);
            }
            return;
        };
        let from: Vec<(i32, i32)> = border(kind, at).collect();
        match self.route(&from, |x, y| linked[idx(x, y)] || self.beside_hall(x, y), 60.0, 4000) {
            Some(tiles) => self.lay(tiles, spare - keep),
            // Hemmed in, or across water: try again much later.
            None => self.mem.pause(Chore::Road(id), self.now + 10 * MINUTE),
        }
    }

    fn beside_hall(&self, x: i32, y: i32) -> bool {
        let edge = |t: &Town| {
            let (dx, dy) = ((x - t.x).abs(), (y - t.y).abs());
            dx.max(dy) == 2 && dx.min(dy) < 2
        };
        self.towns.iter().any(|t| t.done && edge(t))
    }

    fn lay(&mut self, tiles: Vec<TilePos>, budget: f32) {
        // Paid per tile, bridges in planks too; start from the network so that partial roads are still of use.
        let tiles: Vec<TilePos> = tiles
            .into_iter()
            .rev()
            .filter(|t| !self.tile(i32::from(t.x), i32::from(t.y)).is_some_and(|t| t.road))
            .take(budget.max(0.0) as usize)
            .collect();
        if !tiles.is_empty() {
            self.set_aside(&[(Resource::Stone, tiles.len() as f32)]);
            self.out.push(Command::BuildRoad { tiles });
        }
    }

    /// Road tiles connected to one of our town halls.
    fn linked_roads(&self) -> Vec<bool> {
        let mut linked = vec![false; self.taken.len()];
        let mut open = Vec::new();
        for t in self
            .mine
            .iter()
            .filter(|b| b.kind == BuildingKind::TownCenter && done(b))
        {
            open.extend(border(t.kind, t.at));
        }
        while let Some((x, y)) = open.pop() {
            let Some(t) = self.tile(x, y) else { continue };
            let i = (y * self.w + x) as usize;
            if linked[i] || !t.road || t.owner.is_some_and(|o| o != self.me) {
                continue;
            }
            linked[i] = true;
            open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        linked
    }

    /// The cheapest course for a road from any of `from` to a tile satisfying `goal`.
    fn route(
        &self,
        from: &[(i32, i32)],
        goal: impl Fn(i32, i32) -> bool,
        max_cost: f32,
        max_nodes: usize,
    ) -> Option<Vec<TilePos>> {
        let price = |x: i32, y: i32| -> Option<i32> {
            let t = self.tile(x, y)?;
            if self.taken(x, y) || !t.feature.clearable() || t.owner.is_some_and(|o| o != self.me) {
                return None;
            }
            if t.road {
                return Some(1);
            }
            let planned = self.towns.iter().any(|t| t.street(x, y));
            let ground = match t.terrain {
                Terrain::DeepWater | Terrain::Mountain => return None,
                // Bridges need planks.
                Terrain::Water if self.stock(Resource::Planks) < 60.0 => return None,
                Terrain::Water => 60,
                Terrain::Marsh | Terrain::Hills => 26,
                _ => 20,
            };
            Some(if planned {
                9
            } else {
                ground + if t.feature.is_tree() { 4 } else { 0 }
            })
        };
        let max_cost = (max_cost * 10.0) as i32;
        // Cost so far and the previous tile.
        let mut seen: BTreeMap<Spot, (i32, Option<Spot>)> = BTreeMap::new();
        let mut heap = BinaryHeap::new();
        for &(x, y) in from {
            if let Some(c) = price(x, y) {
                seen.insert((x, y), (c, None));
                heap.push(Reverse((c, x, y)));
            }
        }
        let mut nodes = 0;
        while let Some(Reverse((c, x, y))) = heap.pop() {
            if c > seen[&(x, y)].0 {
                continue;
            }
            nodes += 1;
            if c > max_cost || nodes > max_nodes {
                return None;
            }
            if goal(x, y) {
                let mut path = Vec::new();
                let mut at = Some((x, y));
                while let Some((x, y)) = at {
                    path.push(TilePos::new(x as u16, y as u16));
                    at = seen[&(x, y)].1;
                }
                path.reverse();
                return Some(path);
            }
            for to in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let Some(p) = price(to.0, to.1) else { continue };
                let next = c + p;
                if seen.get(&to).is_none_or(|s| next < s.0) {
                    seen.insert(to, (next, Some((x, y))));
                    heap.push(Reverse((next, to.0, to.1)));
                }
            }
        }
        None
    }

    /// One road between a town that is still on its own and the rest of the realm.
    fn link_towns(&mut self, linked: &[bool]) {
        if self.stock(Resource::Stone) < 160.0 || !self.mem.take(Chore::LinkTowns, self.now, 2 * MINUTE) {
            return;
        }
        let first = self.capital();
        let hall = |t: &Town| TilePos::new(t.x as u16 - 1, t.y as u16 - 1);
        // Islands stay islands: a mile of bridges is no substitute for a ship.
        let mut lonely: Vec<&Town> = (self.towns.iter())
            .filter(|t| t.done && t.center != first && self.walkable(t.center, first))
            .collect();
        lonely.sort_by(|a, b| a.center.dist(first).total_cmp(&b.center.dist(first)));
        let Some(home) = self.towns.iter().find(|t| t.center == first) else {
            return;
        };
        // The capital's own network, found by walking the linked roads from its hall.
        let mut main = vec![false; linked.len()];
        let mut open: Vec<_> = border(BuildingKind::TownCenter, hall(home)).collect();
        while let Some((x, y)) = open.pop() {
            if x < 0 || y < 0 || x >= self.w || y >= self.h {
                continue;
            }
            let i = (y * self.w + x) as usize;
            if linked[i] && !main[i] {
                main[i] = true;
                open.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
        }
        for t in lonely {
            let from: Vec<_> = border(BuildingKind::TownCenter, hall(t)).collect();
            let on = |&(x, y): &(i32, i32)| x >= 0 && y >= 0 && main[(y * self.w + x) as usize];
            if from.iter().any(on) {
                continue;
            }
            if let Some(tiles) = self.route(&from, |x, y| main[(y * self.w + x) as usize], 160.0, 9000) {
                self.lay(tiles, self.purse[Resource::Stone.index()] - 60.0);
                return;
            }
        }
    }

    /// A ring of walls around the capital's core. Openings are left where roads pass, so that friendly caravans can
    /// come and go; in wartime gatehouses close them.
    pub(super) fn walls(&mut self) {
        let keen = self.persona.build + self.persona.war > 2.2 || self.at_war();
        if !keen
            || !self.knows(Tech::Masonry)
            || self.age < Age::Iron
            || self.stock(Resource::Stone) < 260.0
            || self.stock(Resource::Planks) < 40.0
            || !self.mem.take(Chore::Walls, self.now, 20 * SECOND)
        {
            return;
        }
        let first = self.capital();
        let Some(town) = self.towns.iter().find(|t| t.center == first) else {
            return;
        };
        // A fixed shape, so that every visit continues the same wall: an octagon just inside the outer farms.
        let r = 13;
        let on_ring = |dx: i32, dy: i32| {
            let inside = |dx: i32, dy: i32| dx.abs().max(dy.abs()) <= r && dx.abs() + dy.abs() <= r + r / 2;
            // Counting diagonals makes the slanted sides a closed staircase.
            inside(dx, dy) && (-1..=1).any(|ex| (-1..=1).any(|ey| !inside(dx + ex, dy + ey)))
        };
        let mut ring = Vec::new();
        for dy in -r..=r {
            for dx in -r..=r {
                if on_ring(dx, dy) {
                    ring.push((town.x + dx, town.y + dy));
                }
            }
        }
        // Only worth it once the town has grown to need it and most of the ring is ours to build on.
        let ours = |&(x, y): &(i32, i32)| {
            let t = self.tile(x, y);
            t.is_some_and(|t| t.owner == Some(self.me) || !t.terrain.buildable())
        };
        if town.houses < 8 || ring.iter().filter(|p| ours(p)).count() * 10 < ring.len() * 8 {
            return;
        }
        let gate = |x: i32, y: i32| {
            let (dx, dy) = ((x - town.x).abs(), (y - town.y).abs());
            // Always a way out on each side, road or not.
            self.tile(x, y).is_some_and(|t| t.road)
                || (dx == r && dy == 2)
                || (dy == r && dx == 2)
                || (dx == 0 && dy == r)
                || (dy == 0 && dx == r)
        };
        let open: Vec<(i32, i32)> = ring
            .iter()
            .copied()
            .filter(|&(x, y)| !self.taken(x, y))
            .filter(|&(x, y)| {
                self.tile(x, y).is_some_and(|t| {
                    t.owner == Some(self.me)
                        && !t.terrain.is_water()
                        && t.terrain != Terrain::Mountain
                        && t.feature.clearable()
                })
            })
            .collect();
        if self.at_war()
            && let Some(&(x, y)) = open.iter().find(|&&(x, y)| gate(x, y))
        {
            let at = TilePos::new(x as u16, y as u16);
            if !self
                .mem
                .bad_sites
                .iter()
                .any(|b| b.0 == BuildingKind::Gate && b.1 == at)
            {
                self.order(BuildingKind::Gate, at);
                return;
            }
        }
        // Work around the ring from one end, so that it grows as a wall and not as scattered blocks.
        let mut tiles: Vec<(i32, i32)> = open.into_iter().filter(|&(x, y)| !gate(x, y)).collect();
        tiles.sort_by(|a, b| {
            let turn = |p: &(i32, i32)| ((p.1 - town.y) as f32).atan2((p.0 - town.x) as f32);
            turn(a).total_cmp(&turn(b))
        });
        let n = (((self.purse[Resource::Stone.index()] - 200.0) / 8.0) as usize).min(8);
        let tiles: Vec<TilePos> = tiles
            .into_iter()
            .take(n)
            .map(|(x, y)| TilePos::new(x as u16, y as u16))
            .collect();
        if !tiles.is_empty() {
            self.set_aside(&[(Resource::Stone, 8.0 * tiles.len() as f32)]);
            self.out.push(Command::BuildWall { tiles });
        }
    }
}

/// Judges sites for one kind of building. Gathers once what every candidate needs.
struct Scorer<'a, 'b> {
    mind: &'a Mind<'b>,
    kind: BuildingKind,
    def: &'static BuildingDef,
    houses: Vec<Pos>,
    /// Houses going without a service that this building offers.
    needy: Vec<Pos>,
    /// (weight, centre, radius) of every service source near houses.
    services: Vec<(f32, Pos, f32)>,
    farms: Vec<Pos>,
    mills: Vec<Pos>,
    same: Vec<Pos>,
    noisy: Vec<Pos>,
    /// Where danger comes from.
    danger: Option<Pos>,
}

impl<'a, 'b> Scorer<'a, 'b> {
    fn new(mind: &'a Mind<'b>, kind: BuildingKind) -> Self {
        let of = |f: &dyn Fn(BuildingKind) -> bool| -> Vec<Pos> {
            mind.mine
                .iter()
                .filter(|b| f(b.kind))
                .map(|b| center(b.kind, b.at))
                .collect()
        };
        let def = kind.def();
        let houses = of(&|k| k == BuildingKind::House);
        let mut needy = houses.clone();
        for s in def.services {
            let sources = mind.sources(*s);
            let lacking: Vec<Pos> = houses
                .iter()
                .copied()
                .filter(|h| !sources.iter().any(|(p, r)| p.dist(*h) <= *r))
                .collect();
            if def.services[0] == *s || lacking.len() > needy.len() {
                needy = lacking;
            }
        }
        let services = [
            (Service::Water, 2.0),
            (Service::Faith, 2.0),
            (Service::Trade, 1.0),
            (Service::Leisure, 1.2),
            (Service::Learning, 0.6),
            (Service::Health, 0.6),
            (Service::Beauty, 0.6),
        ]
        .into_iter()
        .flat_map(|(s, w)| mind.sources(s).into_iter().map(move |(p, r)| (w, p, r)))
        .collect();
        let danger = (mind.mem.alarm.map(|a| a.0.center())).or_else(|| {
            let from = mind.capital();
            let camps = mind.sim.pois_for(mind.me).into_iter();
            camps
                .filter(|p| p.kind == PoiKind::RaiderCamp && !p.spent)
                .map(|p| p.at.center())
                .min_by(|a, b| a.dist(from).total_cmp(&b.dist(from)))
        });
        Self {
            houses,
            needy,
            services,
            farms: of(&|k| k == BuildingKind::Farm),
            mills: of(&|k| k == BuildingKind::Windmill),
            same: of(&|k| k == kind),
            noisy: of(&|k| k.def().category == BuildCategory::Industry),
            danger,
            mind,
            kind,
            def,
        }
    }

    /// Preference between towns, beyond what the sites themselves say.
    fn town_bias(&self, town: &Town, index: usize) -> f32 {
        match self.kind {
            // New towns first become villages; later the smaller towns catch up.
            BuildingKind::House if town.houses < 6 => 5.0,
            BuildingKind::House => 3.0 - town.houses as f32 * 0.1,
            _ if index == 0 => 1.0,
            _ => 0.0,
        }
    }

    fn score(&self, town: &Town, at: TilePos) -> Option<f32> {
        use BuildingKind as B;
        let c = center(self.kind, at);
        let d = town.center.dist(c);
        let remote = !matches!(self.def.site, Site::Any);
        // Towns end somewhere: beyond the last houses there should be countryside, not the next town.
        if d > if remote { 17.0 } else { 14.0 } {
            return None;
        }
        let (x, y) = (i32::from(at.x), i32::from(at.y));

        // Keep the planned streets open. Things that must go where nature put it may cross them at a price.
        let on_street = square(self.kind, at).filter(|&(x, y)| town.street(x, y)).count();
        if on_street > 0 && (!remote || d < 8.0) {
            return None;
        }
        let mut s = 20.0 - on_street as f32 * 0.8;

        // What the ground is worth to others.
        let mut trees = 0;
        let mut rich = 0.0;
        for (x, y) in square(self.kind, at) {
            if let Some(t) = self.mind.tile(x, y) {
                trees += usize::from(t.feature.is_tree() || t.feature == Feature::Berries);
                rich += (t.terrain.fertility() - 1.0).max(0.0);
            }
        }
        s -= trees as f32 * 0.15;

        // Snug against streets and neighbours, without gaps nobody can use.
        let mut street = 0;
        let mut snug = 0;
        for (x, y) in border(self.kind, at) {
            if town.street(x, y) || self.mind.tile(x, y).is_some_and(|t| t.road) {
                street += 1;
            } else if self.mind.taken(x, y) {
                snug += 1;
            }
        }
        let per = 4.0 * self.def.size as f32;
        let tidy = (street.min(1) as f32) * 2.0 + (street + snug) as f32 / per * 2.0;
        let forum = town.forum(x + self.def.size as i32 / 2, y + self.def.size as i32 / 2);
        let near = |list: &[Pos], r: f32| list.iter().filter(|p| p.dist(c) < r).count() as f32;

        match self.kind {
            B::House => {
                let served: f32 = (self.services.iter())
                    .filter(|(_, p, r)| p.dist(c) <= *r)
                    .map(|v| v.0)
                    .fold(0.0, |a, b| (a + b).min(9.0));
                s += served * 0.8 + tidy - d * 0.45 - rich * 0.4 - near(&self.noisy, 3.6) * 1.2;
                if forum {
                    s -= 6.0;
                }
            }
            _ if !self.def.services.is_empty() && !self.def.category_is_wonder() => {
                let r = self.def.radius;
                let gain = near(&self.needy, r);
                let all = near(&self.houses, r);
                if self.def.size == 1 {
                    // Wells and gardens fill leftover corners.
                    s += (snug as f32) * 0.6 - if snug + street == 0 { 3.0 } else { 0.0 };
                } else {
                    s += tidy;
                }
                s += gain * 1.0 + all * 0.15 - d * 0.25 - near(&self.same, r * 0.6) * 1.5;
                if forum {
                    s += if self.def.size == 3 { 4.0 } else { -3.0 };
                }
            }
            B::Farm | B::Pasture => {
                let q = self.mind.quality(self.kind, at);
                if q < 0.4 {
                    return None;
                }
                s += q * 11.0 - d * 0.3 - (7.5 - d).max(0.0) * 1.6 - trees as f32 * 0.15;
                s += near(&self.same, 4.6) * 0.5;
                if self.kind == B::Farm {
                    s += near(&self.mills, B::Windmill.def().radius).min(1.0) * 3.0;
                }
                if forum {
                    s -= 6.0;
                }
            }
            B::Windmill => {
                let fields = near(&self.farms, self.def.radius);
                if fields < 2.0 {
                    return None;
                }
                s += fields * 3.0 - d * 0.1 + tidy;
            }
            _ if remote => {
                let q = self.mind.quality(self.kind, at);
                let least = if matches!(self.kind, B::Fishery) { 0.7 } else { 0.34 };
                if q < least {
                    return None;
                }
                s += q * 14.0 - d * 0.3 - (5.0 - d).max(0.0) * 1.5 - near(&self.same, 3.5) * 2.0;
                if self.kind == B::Mine {
                    s += self.mind.features(c, 4.0, &[Feature::GoldDeposit]).min(3) as f32 * 1.5;
                } else if self.kind == B::Forager {
                    s += self.mind.features(c, 6.0, &[Feature::Reeds]).min(5) as f32 * 0.4;
                }
                if forum {
                    s -= 6.0;
                }
            }
            B::Watchtower => {
                // On the rim, towards trouble, spread out.
                s += 6.0 - (d - 9.0).abs() - near(&self.same, 8.0) * 6.0;
                if let Some(p) = self.danger {
                    s += (town.center.dist(p) - c.dist(p)) * 0.5;
                }
            }
            B::FireWatch => {
                // Between the roofs and the woods, and not all of them in the same street.
                let woods = self
                    .mind
                    .features(c, 7.0, &[Feature::Forest, Feature::Pine, Feature::Palm]);
                s += near(&self.houses, 8.0) * 0.25 + woods.min(30) as f32 * 0.12 + tidy;
                s -= near(&self.same, B::FireWatch.def().radius * 1.6) * 14.0;
            }
            B::ForesterLodge => {
                // Beside the woods that suffer.
                let camps: Vec<Pos> = (self.mind.mine.iter())
                    .filter(|b| b.kind == B::LumberCamp)
                    .map(|b| center(b.kind, b.at))
                    .collect();
                s += near(&camps, 7.0) * 4.0 - near(&self.same, 9.0) * 12.0 - rich * 0.6 - trees as f32 * 0.3;
                if near(&camps, 9.0) == 0.0 || forum {
                    return None;
                }
            }
            _ if self.def.category == BuildCategory::Military => {
                s += tidy - (d - 9.0).abs() * 0.4 - rich * 0.5;
                if let Some(p) = self.danger {
                    s += (town.center.dist(p) - c.dist(p)) * 0.12;
                }
                if forum {
                    s -= 6.0;
                }
            }
            _ if self.def.category_is_wonder() => {
                s += 4.0 - (d - 8.0).abs() * 0.3 - rich * 0.2;
            }
            _ => {
                // Workshops and stores: along the streets, a few steps from the homes.
                s += tidy * 1.2 - (d - 8.0).abs() * 0.35 - rich * 0.6 - near(&self.houses, 3.2) * 0.5;
                s += near(&self.noisy, 5.0).min(3.0) * 0.4;
                if forum {
                    s -= 5.0;
                }
            }
        }
        // A little character, the same every time.
        Some(s + chance(self.mind.me, u64::from(at.x) * 4096 + u64::from(at.y)) * 0.6)
    }
}

trait IsWonder {
    fn category_is_wonder(&self) -> bool;
}
impl IsWonder for BuildingDef {
    fn category_is_wonder(&self) -> bool {
        self.category == BuildCategory::Wonder
    }
}
