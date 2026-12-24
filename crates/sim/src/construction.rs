//! Placing, finishing, repairing and losing buildings, and laying roads.

use crate::folk::Fate;
use crate::land::gap;
use crate::mods::wonder_effects;
use crate::*;
use CommandError as Er;
use hm_words::say;

/// Town halls must be this far apart.
pub(crate) const TOWN_SPACING: f32 = 26.0;
/// Buildings a single realm may own, walls included.
const MAX_BUILDINGS: usize = 1200;

fn road_cost(t: Terrain) -> Cost {
    if t.is_water() { BRIDGE_COST } else { ROAD_COST }
}

impl Sim {
    /// Whether `civ` could place this building here right now, and if not, why.
    pub fn check_build(&self, civ: CivId, kind: BuildingKind, at: TilePos) -> Result<(), CommandError> {
        let c = self.living(civ).ok_or(Er::NotYours)?;
        let me = &self.civs[c];
        let def = kind.def();
        if kind == BuildingKind::TownCenter {
            // Towns are founded by settlers.
            return Err(Er::Invalid);
        }
        if let Some(t) = def.tech
            && !me.knows(t)
        {
            return Err(Er::NeedsTech(t));
        }
        if self.sworn_off(civ, kind) {
            return Err(Er::Sworn);
        }
        if !kind.exists() {
            return Err(Er::Invalid);
        }
        if kind.is_wild() && self.wildness().is_none() {
            return Err(Er::NotNow);
        }
        let mine = self.buildings.iter().filter(|b| b.owner == civ);
        if def.limit > 0 && mine.clone().filter(|b| b.kind == kind).count() >= def.limit as usize
            || mine.count() >= MAX_BUILDINGS
        {
            return Err(Er::LimitReached);
        }
        if kind.is_wonder() && self.buildings.iter().any(|b| b.kind == kind && b.done) {
            return Err(Er::WonderTaken);
        }
        self.check_ground(kind, at, |owner| owner == Some(civ), Some(civ))?;
        me.lacks(def.cost).map_or(Ok(()), |r| Err(Er::NotEnough(r)))
    }

    /// The part of placement that depends only on the land.
    pub(crate) fn check_ground(
        &self,
        kind: BuildingKind,
        at: TilePos,
        claim: impl Fn(Option<CivId>) -> bool,
        civ: Option<CivId>,
    ) -> Result<(), CommandError> {
        let def = kind.def();
        let (x, y, s) = (u32::from(at.x), u32::from(at.y), def.size);
        if x + s > u32::from(self.land.w) || y + s > u32::from(self.land.h) {
            return Err(Er::BadSite);
        }
        let anywhere = matches!(kind, BuildingKind::Wall | BuildingKind::Watchtower | BuildingKind::Gate);
        for p in self.land.square(at, s) {
            let t = self.land.tiles[self.land.idx(p)];
            if !claim(t.owner) {
                return Err(Er::OutsideTerritory);
            }
            if t.terrain.is_water() || !(anywhere || t.terrain.buildable()) {
                return Err(Er::BadSite);
            }
            // A gatehouse may replace one of your own walls, and stand on a road.
            let over_wall = kind == BuildingKind::Gate
                && self.land.building_at(p).is_some_and(|b| {
                    (self.buildings.get(b.0)).is_some_and(|b| b.kind == BuildingKind::Wall && Some(b.owner) == civ)
                });
            if self.land.building_at(p).is_some() && !over_wall
                || !t.feature.clearable()
                || t.road && kind != BuildingKind::Gate
            {
                return Err(Er::Blocked);
            }
        }
        if self.land.site_quality(kind, at).is_none() {
            return Err(Er::BadSite);
        }
        Ok(())
    }

    pub(crate) fn build(&mut self, civ: CivId, kind: BuildingKind, at: TilePos) -> Result<(), CommandError> {
        self.check_build(civ, kind, at)?;
        self.civs[usize::from(civ.0)].pay(kind.def().cost)?;
        if let Some(wall) = self.land.building_at(at).filter(|_| kind == BuildingKind::Gate) {
            self.remove_building(wall);
        }
        self.place(civ, kind, at);
        if kind.is_wonder() {
            let text = say!(
                "{name} has begun work on a wonder: {wonder}.",
                name = self.civs[usize::from(civ.0)].name,
                wonder = kind.word()
            );
            self.notice(Audience::All, NoticeKind::Info, text, None);
        }
        Ok(())
    }

    /// Puts down a construction site without asking questions.
    pub(crate) fn place(&mut self, civ: CivId, kind: BuildingKind, at: TilePos) -> BuildingId {
        let id = BuildingId(self.new_id());
        let mut b = Building::new(id, kind, civ, at);
        b.side = self.land.side_quality(kind, at);
        self.land.occupy(at, b.size(), Some(id));
        for p in self.land.square(at, b.size()) {
            self.land.set_feature(p, Feature::None);
            // Silt and ash are only of use to what grows in them.
            if !matches!(b.def().site, Site::Fertile) && self.tile(p).cover != Cover::Flood {
                self.land.set_cover(p, Cover::None);
            }
        }
        b.site = self.land.site_quality(kind, at).unwrap_or(0.1);
        if !b.is_town() {
            b.town = self.nearest_town(civ, b.center()).unwrap_or(id);
        }
        let (at, size) = (b.at, b.size());
        self.buildings.push(b);
        self.refresh_sites(crate::land::center(at, size));
        self.eject_units(at, size);
        self.roads_dirty = true;
        id
    }

    /// Clearing trees changes what nearby gatherers find.
    pub(crate) fn refresh_sites(&mut self, around: Pos) {
        for b in self.buildings.iter_mut() {
            if matches!(b.def().site, Site::Near { .. }) && b.center().dist(around) < 12.0 {
                b.site = self.land.site_quality(b.kind, b.at).unwrap_or(0.05);
                b.side = self.land.side_quality(b.kind, b.at);
            }
        }
    }

    pub(crate) fn nearest_town(&self, civ: CivId, at: Pos) -> Option<BuildingId> {
        (self.buildings.iter())
            .filter(|b| b.is_town() && b.owner == civ && b.done)
            .min_by(|a, b| a.center().dist(at).total_cmp(&b.center().dist(at)))
            .map(|b| b.id)
    }

    /// Marks a site as finished and applies what that means.
    pub(crate) fn finish(&mut self, id: BuildingId, quiet: bool) {
        let Some(b) = self.buildings.get_mut(id.0) else { return };
        b.done = true;
        b.built = 1.0;
        b.hp = b.hp.max(1.0);
        b.builders = 0;
        let (kind, civ, at, center) = (b.kind, b.owner, b.at, b.center());
        self.roads_dirty = true;
        let c = usize::from(civ.0);
        let first = self.civs[c].built >> kind.index() & 1 == 0;
        self.civs[c].built |= 1 << kind.index();
        self.civs[c].mods_dirty = true;
        if quiet {
            return;
        }
        self.fx(center, Fx::Built { at, kind });
        if kind == BuildingKind::TownCenter {
            self.town_founded(id);
        } else if kind.is_wonder() {
            self.wonder_finished(civ, kind, at);
        } else if first && !matches!(kind, BuildingKind::Wall | BuildingKind::Garden) && !self.about_to_learn(c, kind) {
            let text = say!(
                "Your first of its kind is finished: {building}.",
                building = kind.word()
            );
            self.tell(civ, NoticeKind::Good, text, Some(at));
        }
    }

    fn wonder_finished(&mut self, civ: CivId, kind: BuildingKind, at: TilePos) {
        let name = self.civs[usize::from(civ.0)].name.clone();
        // It can be lost and grown again, but it closes only the first era.
        let last = kind == BuildingKind::WorldTree && self.annals.era == 1;
        let text = if last {
            say!(
                "The Hearth Tree is in bloom. {name} has won the age for its people!",
                name
            )
        } else {
            say!("{name} has completed a wonder: {wonder}!", name, wonder = kind.word())
        };
        self.notice(Audience::All, NoticeKind::Epic, text, Some(at));
        self.chronicle(
            Some(civ),
            ChronicleKind::Wonder,
            say!("{name} completed a wonder: {wonder}.", name, wonder = kind.word()),
        );
        if last {
            self.end_era(civ);
        }
        // Everyone else still building it gets their materials back.
        let losers: Vec<_> = (self.buildings.iter())
            .filter(|b| b.kind == kind && !b.done)
            .map(|b| (b.id, b.owner, b.at))
            .collect();
        for (id, owner, at) in losers {
            self.civs[usize::from(owner.0)].refund(kind.def().cost, 1.0);
            self.remove_building(id);
            let text = say!(
                "{name} was first to finish a wonder: {wonder}. Your materials were recovered.",
                name,
                wonder = kind.word()
            );
            self.tell(owner, NoticeKind::Warning, text, Some(at));
        }
        for c in 0..self.civs.len() {
            if c != usize::from(civ.0) {
                self.shift_opinion(CivId(c as u16), civ, 3.0);
            }
        }
    }

    /// Takes a building off the map. People living there look for a new home.
    pub(crate) fn remove_building(&mut self, id: BuildingId) -> Option<Building> {
        let b = self.buildings.remove(id.0)?;
        self.land.occupy(b.at, b.size(), None);
        self.roads_dirty = true;
        let civ = &mut self.civs[usize::from(b.owner.0)];
        civ.mods_dirty = true;
        for u in &b.queue {
            civ.pop += u.def().pop;
            civ.refund(u.def().cost, 1.0);
        }
        Some(b)
    }

    pub(crate) fn demolish(&mut self, civ: CivId, id: BuildingId) -> Result<(), CommandError> {
        let b = self.own_building(civ, id)?;
        if b.is_town() {
            // A realm needs a town hall, and a finished one if it has any.
            let others = |done: bool| {
                (self.buildings.iter()).any(|o| o.is_town() && o.owner == civ && o.id != id && (o.done || !done))
            };
            if !others(b.done) {
                return Err(Er::NotNow);
            }
        }
        if self.tick < b.last_hit + 100 && b.last_hit > 0 {
            // No denying the enemy their prize mid-siege.
            return Err(Er::NotNow);
        }
        let share = if b.done { 0.5 * b.hp } else { 1.0 - 0.5 * b.built };
        let was_town = b.is_town();
        let (kind, at, center) = (b.kind, b.at, b.center());
        self.remove_building(id);
        self.civs[usize::from(civ.0)].refund(kind.def().cost, share);
        self.fx(center, Fx::Destroyed { at, kind });
        if was_town {
            self.reassign_towns(civ);
            self.land_dirty = true;
        }
        Ok(())
    }

    pub(crate) fn reassign_towns(&mut self, civ: CivId) {
        let homes: Vec<_> = (self.buildings.iter())
            .filter(|b| b.owner == civ && !b.is_town())
            .map(|b| (b.id, self.nearest_town(civ, b.center())))
            .collect();
        for (id, town) in homes {
            if let (Some(b), Some(t)) = (self.buildings.get_mut(id.0), town) {
                b.town = t;
            }
        }
    }

    pub(crate) fn repair(&mut self, civ: CivId, id: BuildingId) -> Result<(), CommandError> {
        let b = self.own_building(civ, id)?;
        if !b.done || b.hp >= 0.999 && b.burning == 0 || b.repairing {
            return Err(Er::NotNow);
        }
        let share = (1.0 - b.hp) * 0.4;
        let cost: Vec<Amount> = b.def().cost.iter().map(|(r, a)| (*r, (a * share).floor())).collect();
        self.civs[usize::from(civ.0)].pay(&cost)?;
        if let Some(b) = self.buildings.get_mut(id.0) {
            b.repairing = true;
        }
        Ok(())
    }

    /// Orders and pays for road on every tile it can. Fails only if nothing at all could be done.
    pub(crate) fn build_road(&mut self, civ: CivId, tiles: &[TilePos]) -> Result<(), CommandError> {
        let c = usize::from(civ.0);
        let mut any = false;
        let mut err = Er::Invalid;
        for &p in tiles.iter().take(1024) {
            if self.civs[c].roadworks.contains(&p) {
                err = Er::Blocked;
                continue;
            }
            match self.check_road(civ, p).and_then(|cost| self.civs[c].pay(cost)) {
                Ok(()) => {
                    self.civs[c].roadworks.push_back(p);
                    any = true;
                }
                Err(e) => err = e,
            }
        }
        if any { Ok(()) } else { Err(err) }
    }

    /// The road gang lays the next tile of what was ordered.
    pub(crate) fn roads_step(&mut self, c: usize) {
        let civ = CivId(c as u16);
        while let Some(p) = self.civs[c].roadworks.pop_front() {
            if self.check_road(civ, p).is_err() {
                // Something got there first.
                let cost = road_cost(self.tile(p).terrain);
                self.civs[c].refund(cost, 1.0);
                continue;
            }
            if self.tile(p).feature != Feature::None {
                if self.tile(p).feature == Feature::BeaverDam {
                    self.dam_breaks(p);
                }
                self.land.set_feature(p, Feature::None);
                self.refresh_sites(p.center());
            }
            self.land.set_road(p, true);
            self.roads_dirty = true;
            if self.tile(p).terrain.move_cost().is_none() {
                self.land.refresh_regions();
            }
            break;
        }
    }

    /// Whether `civ` may lay road here, and for how much.
    fn check_road(&self, civ: CivId, p: TilePos) -> Result<Cost, CommandError> {
        let t = *self.land.get(p).ok_or(Er::BadSite)?;
        if t.road {
            return Err(Er::Blocked);
        }
        if t.owner.is_some_and(|o| o != civ) {
            return Err(Er::OutsideTerritory);
        }
        let c = usize::from(civ.0);
        // Roads may link towns through the wilds, but only where someone has been.
        if self.civs[c].sight[self.land.idx(p)] == Sight::Unknown {
            return Err(Er::OutsideTerritory);
        }
        if t.terrain == Terrain::DeepWater {
            return Err(Er::BadSite);
        }
        if self.land.building_at(p).is_some() || !t.feature.clearable() {
            return Err(Er::Blocked);
        }
        Ok(road_cost(t.terrain))
    }

    pub(crate) fn remove_road(&mut self, civ: CivId, tiles: &[TilePos]) -> Result<(), CommandError> {
        let c = usize::from(civ.0);
        let mut any = false;
        let mut closed = false;
        for &p in tiles.iter().take(1024) {
            if let Some(i) = self.civs[c].roadworks.iter().position(|q| *q == p) {
                self.civs[c].roadworks.remove(i);
                let cost = road_cost(self.tile(p).terrain);
                self.civs[c].refund(cost, 1.0);
                any = true;
            }
            let mine = |t: &Tile| t.road && t.owner.is_none_or(|o| o == civ);
            let explored = self.land.has(p) && self.civs[usize::from(civ.0)].sight[self.land.idx(p)] != Sight::Unknown;
            // Gatehouses keep the road under them.
            if explored && self.land.get(p).is_some_and(mine) && self.land.building_at(p).is_none() {
                self.land.set_road(p, false);
                any = true;
                closed |= self.tile(p).terrain.move_cost().is_none();
            }
        }
        self.roads_dirty |= any;
        if closed {
            self.land.refresh_regions();
        }
        if any { Ok(()) } else { Err(Er::Gone) }
    }

    pub(crate) fn build_wall(&mut self, civ: CivId, tiles: &[TilePos]) -> Result<(), CommandError> {
        let mut any = false;
        let mut err = Er::Invalid;
        for &p in tiles.iter().take(512) {
            match self.build(civ, BuildingKind::Wall, p) {
                Ok(()) => any = true,
                Err(e @ (Er::NotEnough(_) | Er::NeedsTech(_) | Er::LimitReached)) => {
                    err = e;
                    break;
                }
                Err(e) => err = e,
            }
        }
        if any { Ok(()) } else { Err(err) }
    }

    pub(crate) fn found_town(&mut self, civ: CivId, unit: UnitId) -> Result<(), CommandError> {
        let u = self.units.get(unit.0).ok_or(Er::Gone)?;
        if u.owner != Some(civ) {
            return Err(Er::NotYours);
        }
        if u.kind != UnitKind::Settler {
            return Err(Er::Invalid);
        }
        let t = u.pos.tile();
        if t.x == 0 || t.y == 0 {
            return Err(Er::BadSite);
        }
        let at = TilePos::new(t.x - 1, t.y - 1);
        let kind = BuildingKind::TownCenter;
        self.check_ground(kind, at, |o| o.is_none_or(|o| o == civ), Some(civ))?;
        let here = crate::land::center(at, kind.def().size);
        if (self.buildings.iter()).any(|b| b.is_town() && b.center().dist(here) < TOWN_SPACING) {
            return Err(Er::TooCloseToTown);
        }
        // Somebody is still to come, and has been promised this place.
        if !self.off_seat(here, TOWN_SPACING) {
            return Err(Er::TooCloseToTown);
        }
        let c = usize::from(civ.0);
        self.civs[c].pay(kind.def().cost)?;
        if let Some(u) = self.units.remove(unit.0) {
            self.folk.end(&u, Fate::Settled, u.crew());
        }
        self.civs[c].pop += UnitKind::Settler.def().pop;
        let id = self.place(civ, kind, at);
        let name = self.town_name(self.civs[c].culture_kind);
        if let Some(b) = self.buildings.get_mut(id.0) {
            b.name = Some(name);
            b.priority = 2;
        }
        Ok(())
    }

    fn town_founded(&mut self, id: BuildingId) {
        let Some(b) = self.buildings.get(id.0) else { return };
        let (civ, at, pos) = (b.owner, b.at, b.center());
        let town = b.name.clone().unwrap_or_default();
        let name = self.civs[usize::from(civ.0)].name.clone();
        self.fx(pos, Fx::TownFounded { at });
        self.notice(
            Audience::Seen(pos),
            NoticeKind::Good,
            say!("{name} has founded {town}.", name, town),
            Some(at),
        );
        self.chronicle(
            Some(civ),
            ChronicleKind::Town,
            say!("{name} founded {town}.", name, town),
        );
        self.land_dirty = true;
        self.reassign_towns(civ);
    }

    /// What realms and towns are called. Both draw on the same names, and nobody should wonder which one is meant.
    pub fn names_in_use(&self) -> Vec<String> {
        let realms = self.civs.iter().filter(|c| !c.fallen).map(|c| c.name.clone());
        realms
            .chain(self.buildings.iter().filter_map(|b| b.name.clone()))
            .collect()
    }

    /// A town name nobody uses yet.
    pub(crate) fn town_name(&mut self, culture: Culture) -> String {
        let used = self.names_in_use();
        let taken = |n: &String| used.contains(n);
        let names = culture.town_names();
        for prefix in ["", "New ", "Upper ", "Lower ", "Far "] {
            if let Some(n) = names.iter().map(|n| format!("{prefix}{n}")).find(|n| !taken(n)) {
                return n;
            }
        }
        format!("{} {}", names[self.rng.below(names.len())], self.tick)
    }

    /// Moves everyone standing in a footprint to its nearest open edge.
    fn eject_units(&mut self, at: TilePos, size: u32) {
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if !u.kind.is_ship() && gap(u.pos, at, size) <= 0.0 && self.step_cost(u.owner, u.pos.tile()).is_none() {
                let (owner, pos) = (u.owner, u.pos);
                if let Some(p) = self.open_spot(owner, pos) {
                    self.units[i].pos = p;
                    self.units[i].path.clear();
                }
            }
        }
    }

    /// The nearest tile centre `who` could stand on.
    pub(crate) fn open_spot(&self, who: impl Into<naval::Mover>, near: Pos) -> Option<Pos> {
        let who = who.into();
        (self.land.disc(near, 9.0))
            .filter(|t| self.step_cost(who, *t).is_some())
            .map(TilePos::center)
            .min_by(|a, b| a.dist(near).total_cmp(&b.dist(near)))
    }

    /// Which workplaces are linked by road to one of their owner's town halls.
    pub(crate) fn refresh_roads(&mut self) {
        self.roads_dirty = false;
        let mut linked = vec![false; self.land.tiles.len()];
        let mut open: Vec<TilePos> = Vec::new();
        let towns: Vec<_> = (self.buildings.iter())
            .filter(|b| b.is_town() && b.done)
            .map(|b| (b.owner, b.at, b.size()))
            .collect();
        // Each realm walks its own network: its territory plus unclaimed land.
        for c in 0..self.civs.len() {
            let civ = CivId(c as u16);
            if self.civs[c].fallen {
                continue;
            }
            linked.fill(false);
            let usable = |land: &Land, p: TilePos| {
                let t = land.tiles[land.idx(p)];
                t.road && t.owner.is_none_or(|o| o == civ)
            };
            for (_, at, size) in towns.iter().filter(|t| t.0 == civ) {
                open.extend(self.land.edge(*at, *size).filter(|p| usable(&self.land, *p)));
            }
            for p in &open {
                linked[self.land.idx(*p)] = true;
            }
            while let Some(p) = open.pop() {
                for q in self.land.edge(p, 1) {
                    let i = self.land.idx(q);
                    if !linked[i] && usable(&self.land, q) {
                        linked[i] = true;
                        open.push(q);
                    }
                }
            }
            for b in self.buildings.iter_mut().filter(|b| b.owner == civ) {
                b.connected = b.is_town() || self.land.edge(b.at, b.def().size).any(|p| linked[self.land.idx(p)]);
            }
        }
    }

    /// Wonders held by a civ, with their passive effects.
    pub(crate) fn wonders_of(&self, civ: CivId) -> impl Iterator<Item = (BuildingKind, &'static [Effect])> + '_ {
        (self.buildings.iter())
            .filter(move |b| b.owner == civ && b.done && b.kind.is_wonder())
            .map(|b| (b.kind, wonder_effects(b.kind)))
    }

    pub(crate) fn own_building(&self, civ: CivId, id: BuildingId) -> Result<&Building, CommandError> {
        let b = self.buildings.get(id.0).ok_or(Er::Gone)?;
        if b.owner == civ { Ok(b) } else { Err(Er::NotYours) }
    }
}
