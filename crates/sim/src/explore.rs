//! Places worth finding and the scouts who find them.

use crate::mods::TempKind;
use crate::*;
use hm_words::say;

/// How close a unit must come to search a site.
const REACH: f32 = 1.6;
/// Emptied sites stay on the map this long; camps make room for new ones sooner.
const FADE_CAMP: u64 = 6 * TICKS_PER_DAY;

impl Sim {
    pub(crate) fn add_poi(&mut self, kind: PoiKind, at: TilePos) -> PoiId {
        let id = PoiId(self.new_id());
        let camp = matches!(kind, PoiKind::RaiderCamp | PoiKind::PirateCove).then(|| self.new_camp());
        self.pois.push(Poi {
            id,
            kind,
            at,
            spent: None,
            camp,
        });
        if kind == PoiKind::PirateCove {
            self.man_cove(id);
        } else if camp.is_some() {
            self.garrison(id, 2);
        }
        id
    }

    /// Once a second: searched sites, cleared camps and scouts deciding where to go.
    pub(crate) fn explore_step(&mut self) {
        let now = self.tick;
        let faded: Vec<PoiId> = (self.pois.iter())
            .filter(|p| p.camp.is_some() && p.spent.is_some_and(|t| t + FADE_CAMP < now))
            .map(|p| p.id)
            .collect();
        for id in faded {
            self.pois.remove(id.0);
        }
        for p in 0..self.pois.len() {
            let poi = &self.pois[p];
            if poi.spent.is_some() {
                continue;
            }
            let at = poi.at.center();
            let cove = poi.kind == PoiKind::PirateCove;
            let reach = |u: &Unit| {
                if cove && u.kind.is_ship() {
                    naval::BROADSIDE
                } else {
                    REACH
                }
            };
            let visitor = (self.units.iter())
                .filter(|u| u.route.is_none() && u.pos.dist(at) <= reach(u))
                .filter(|u| if cove { u.kind.is_military() } else { !u.kind.is_ship() })
                .find_map(|u| u.owner.map(|o| (o, u.id, u.kind)));
            let Some((civ, unit, kind)) = visitor else { continue };
            if poi.camp.is_some() {
                let guarded = (self.units.iter()).any(|u| u.owner.is_none() && u.pos.dist(at) < 7.0);
                if !guarded && kind.is_military() {
                    self.clear_camp(p, civ);
                }
            } else {
                self.search_site(p, civ, unit);
            }
        }
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if u.explore && u.path.is_empty() && u.want.is_none() && now >= u.calm_until {
                self.wander(i);
            }
        }
    }

    /// Sends a scout to the most promising place it knows of, or to the edge of the known world.
    fn wander(&mut self, i: usize) {
        let u = &self.units[i];
        let who = u.mover();
        let (pos, Some(civ)) = (u.pos, u.owner) else { return };
        let c = usize::from(civ.0);
        // Sites with a camp nearby are best left alone.
        let danger =
            |p: Pos| (self.pois.iter()).any(|o| o.camp.is_some() && o.spent.is_none() && o.at.center().dist(p) < 9.0);
        let site = (self.pois.iter())
            .filter(|p| p.spent.is_none() && p.camp.is_none() && self.explored(c, p.at) && !danger(p.at.center()))
            .map(|p| p.at.center())
            .filter(|p| p.dist(pos) < 45.0 && p.dist(pos) > REACH && self.linked(who, pos.tile(), p.tile()))
            .min_by(|a, b| a.dist(pos).total_cmp(&b.dist(pos)));
        // A stuck scout sometimes ignores the obvious target and tries elsewhere.
        if let Some(p) = site
            && self.rng.chance(0.8)
        {
            self.send(i, p);
            return;
        }
        let mut best: Option<(f32, Pos)> = None;
        for k in 0..36 {
            let reach = if k < 24 { 32.0 } else { 90.0 };
            let (dx, dy) = (self.rng.range(-reach, reach), self.rng.range(-reach, reach));
            let Some(p) = self.on_map(Pos::new(pos.x + dx, pos.y + dy)) else {
                continue;
            };
            let t = p.tile();
            let new = !self.explored(c, t);
            if !self.linked(who, pos.tile(), t) || dx.hypot(dy) < 5.0 {
                continue;
            }
            let score = dx.hypot(dy) + if new { 0.0 } else { 150.0 };
            if best.is_none_or(|(b, _)| score < b) {
                best = Some((score, p));
            }
        }
        // Once everything around is known, stroll rather than sprint.
        let patrol = best.is_none_or(|(s, _)| s >= 150.0);
        self.units[i].calm_until = self.tick + if patrol { 200 } else { 15 };
        if let Some((_, p)) = best {
            self.send(i, p);
        }
    }

    fn search_site(&mut self, p: usize, civ: CivId, unit: UnitId) {
        let (kind, at) = (self.pois[p].kind, self.pois[p].at);
        self.pois[p].spent = Some(self.tick);
        let c = usize::from(civ.0);
        self.civs[c].explored_sites += 1;
        // Later finds are worth more, to keep exploring worthwhile.
        let scale = 1.0 + 0.6 * self.civs[c].age.index() as f32;
        let text = match kind {
            PoiKind::SunkenHoard => {
                let gold = (self.rng.range(45.0, 90.0) * scale).round();
                self.civs[c].gain(Resource::Gold, gold);
                self.coins(at, gold);
                say!("Your people dug up a buried hoard: +{gold} gold.", gold)
            }
            PoiKind::AncientShrine => {
                let culture = (25.0 * scale).round();
                self.add_culture(c, culture);
                let until = self.tick + 2 * TICKS_PER_DAY;
                self.civs[c].set_temp(TempKind::Blessing, until);
                say!(
                    "An ancient shrine lifts every heart: +{culture} culture and a blessing for two days.",
                    culture
                )
            }
            PoiKind::HermitHut => match self.rng.below(3) {
                0 => {
                    let points = (14.0 * scale * scale).round();
                    self.add_knowledge(c, points);
                    say!("A hermit shares a lifetime of thought: +{points} knowledge.", points)
                }
                1 => {
                    self.reveal(c, at.center(), 34.0);
                    say!("A hermit draws you a map of the surrounding lands.")
                }
                _ => {
                    if let Some(u) = self.units.get_mut(unit.0) {
                        u.xp += 160.0;
                        u.hp = 1.0;
                    }
                    let food = (60.0 * scale).round();
                    self.civs[c].gain(Resource::Food, food);
                    say!(
                        "A hermit feeds your party and teaches them the wild: +{food} food and a promotion.",
                        food
                    )
                }
            },
            PoiKind::Ruins | PoiKind::RaiderCamp | PoiKind::PirateCove => match self.rng.below(6) {
                0 => {
                    let until = self.tick + 2 * TICKS_PER_DAY;
                    self.civs[c].set_temp(TempKind::Tales, until);
                    let points = (10.0 * scale * scale).round();
                    self.add_knowledge(c, points);
                    say!(
                        "Carvings in the ruins tell old tales: +{points} knowledge, and culture blooms for a while.",
                        points
                    )
                }
                1 => {
                    let n = (8.0 * scale).round();
                    self.civs[c].gain(Resource::Tools, n);
                    say!("The ruins hide a cache of good tools: +{n} tools.", n)
                }
                2 => {
                    let (r, base) = [
                        (Resource::Stone, 70.0),
                        (Resource::Planks, 35.0),
                        (Resource::Bricks, 30.0),
                    ][self.rng.below(3)];
                    let n = (base * scale).round();
                    self.civs[c].gain(r, n);
                    say!("The ruins are full of usable material: {goods}.", goods = r.change(n))
                }
                3 => {
                    let spot = self.open_spot(Some(civ), at.center()).unwrap_or(at.center());
                    self.add_unit(UnitKind::Militia, Some(civ), spot);
                    say!("Survivors living in the ruins join you as militia.")
                }
                4 if self.cfg.raiders && self.civs[c].protected_until <= self.tick => {
                    for _ in 0..2 {
                        let spot = self.open_spot(None, at.center()).unwrap_or(at.center());
                        let id = self.add_unit(UnitKind::Raider, None, spot);
                        if let Some(u) = self.units.get_mut(id.0) {
                            u.stance = Stance::Aggressive;
                        }
                    }
                    say!("It was a trap! Raiders were hiding in the ruins.")
                }
                _ => {
                    let gold = (self.rng.range(25.0, 55.0) * scale).round();
                    self.civs[c].gain(Resource::Gold, gold);
                    self.coins(at, gold);
                    say!("Among the rubble, a purse of old coins: +{gold} gold.", gold)
                }
            },
        };
        self.tell(civ, NoticeKind::Good, text, Some(at));
    }

    pub(crate) fn coins(&mut self, at: TilePos, gold: f32) {
        let at = at.center();
        self.fx(
            at,
            Fx::Coins {
                at,
                amount: gold as u32,
            },
        );
    }

    /// One-off culture goes to the realm and its capital.
    pub(crate) fn add_culture(&mut self, c: usize, amount: f32) {
        self.civs[c].culture += amount;
        let first = (self.buildings.iter_mut()).find(|b| usize::from(b.owner.0) == c && b.is_town() && b.done);
        if let Some(b) = first {
            b.culture += amount;
        }
    }
}
