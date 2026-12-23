//! Expeditions, from setting out to coming home. The world does not wait for them, and they do not wait for ever for
//! anybody either: a scene that nobody decides always ends in the careful way, whatever friends have advised.

use super::*;
use hm_words::{known, many, num, say, signed};

/// How long allies have to join.
const GATHER: u64 = MINUTE;
/// How long a party waits for a decision.
const PONDER: u64 = 150 * SECOND;
/// Between two scenes at a place, and between two off the map.
const BREATH: u64 = 12 * SECOND;
const LONG_BREATH: u64 = 30 * SECOND;
/// Tiles per second.
const PACE: f32 = 1.7;
/// Longest stretch of the way in one go, in tiles.
const LEG: usize = 6;
/// Nobody is there and back in less than this, each way.
const LEAST_WAY: u64 = 15 * SECOND;
/// To the edge of the map and beyond it, and to the first fire.
const FAR_WAY: u64 = 70 * SECOND;
const FIRE_WAY: u64 = 100 * SECOND;
/// Before the ways off the map are open again.
const SEASON_OFF: u64 = 9 * MINUTE;
/// What each of two realms gets, compared with one that went alone.
const SHARE: f32 = 0.65;
/// Hurt people are this much worse at everything, and this likely to die of another wound from something deadly.
pub(super) const HURT_COSTS: u8 = 2;
const DIES: f32 = 0.3;
/// Expeditions that are remembered.
const PAST_KEPT: usize = 5;
/// Prestige for reaching the first fire when somebody else was there before.
const FIRE_PRESTIGE: u32 = 60;

/// What is being carried home.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Haul {
    pub goods: BTreeMap<Resource, f32>,
    pub knowledge: f32,
    pub culture: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Trip {
    pub id: u32,
    pub civ: CivId,
    pub ally: Option<CivId>,
    pub open: bool,
    pub quest: Quest,
    pub site: Option<u32>,
    pub depth: u8,
    pub party: Vec<(CivId, u32)>,
    /// Everybody who set out, by name, for the story of those who do not come back.
    pub names: Vec<(CivId, String)>,
    pub kit: Vec<Kit>,
    pub stage: TripStage,
    pub since: u64,
    pub until: u64,
    /// The way there, in stretches. Empty off the map.
    pub way: Vec<TilePos>,
    pub leg: usize,
    pub walk: Walk,
    /// Half of the way is done, and the camp there. After it comes the place itself.
    pub camped: bool,
    pub arrived: bool,
    pub scenes: Vec<Scene>,
    pub step: u8,
    pub rival: Option<CivId>,
    pub advice: Option<u8>,
    pub haul: Haul,
    pub pages: Vec<TripPage>,
    pub turned: bool,
}

impl Trip {
    pub fn check(&self, known: &dyn Fn(CivId) -> bool, on_map: &dyn Fn(TilePos) -> bool) -> bool {
        known(self.civ)
            && self.ally.is_none_or(known)
            && self.rival.is_none_or(known)
            && self.party.iter().all(|p| known(p.0))
            && self
                .way
                .iter()
                .chain([&self.walk.from, &self.walk.to])
                .all(|p| on_map(*p))
            && (self.way.is_empty() || self.leg < self.way.len())
            && (self.stage != TripStage::Deciding || usize::from(self.step) < self.scenes.len())
    }
    /// Still on the way there, or busy there.
    pub fn outbound(&self) -> bool {
        self.stage != TripStage::Returning
    }
    pub fn scene(&self) -> Option<Scene> {
        let at = self.scenes.get(usize::from(self.step)).copied();
        at.filter(|_| self.stage == TripStage::Deciding)
    }
    pub fn realms(&self) -> impl Iterator<Item = CivId> + use<> {
        [Some(self.civ), self.ally].into_iter().flatten()
    }
}

pub(super) struct Odds {
    pub chance: u8,
    /// Place in the party.
    pub who: usize,
    pub skill: u8,
    pub help: u8,
    pub hard: u8,
    pub hurt: bool,
}

fn grown(age: Age) -> f32 {
    1.0 + 0.6 * age.index() as f32
}

impl Sim {
    /// How long it takes to walk there from the capital, in ticks.
    pub(super) fn way_ticks(&self, home: Option<TilePos>, quest: Quest, at: Option<TilePos>) -> u64 {
        match (quest, at, home.map(TilePos::center)) {
            (Quest::FirstFire, ..) => FIRE_WAY,
            (_, Some(at), Some(home)) => {
                // Roads bend.
                let secs = home.dist(at.center()) * 1.15 / PACE;
                ((secs * SECOND as f32) as u64).max(LEAST_WAY)
            }
            _ => FAR_WAY,
        }
    }

    /// What keeps a realm from an expedition of this kind, whoever goes, and what one can say about it.
    pub(super) fn way_barred(
        &self,
        c: usize,
        home: Option<TilePos>,
        quest: Quest,
        at: Option<TilePos>,
    ) -> Result<(), Er> {
        let civ = CivId(c as u16);
        let works = |k: BuildingKind| (self.buildings.iter()).any(|b| b.owner == civ && b.kind == k && b.operating());
        let needs = |k: BuildingKind| if works(k) { Ok(()) } else { Err(Er::NeedsBuilding(k)) };
        let age = |a: Age| {
            if self.civs[c].age >= a {
                Ok(())
            } else {
                Err(Er::NeedsAge(a))
            }
        };
        let band = self.heroes.band(c).ok_or(Er::NotNow)?;
        let rested = || {
            if band.rested <= self.tick {
                Ok(())
            } else {
                Err(Er::NotNow)
            }
        };
        match quest {
            Quest::FarIsles => {
                age(Age::Bronze)?;
                needs(BuildingKind::Dock)?;
                rested()
            }
            Quest::LongRoad => {
                age(Age::Bronze)?;
                needs(BuildingKind::TradingPost)?;
                rested()
            }
            Quest::FirstFire => {
                age(FIRST_FIRE_AGE)?;
                if band.pieces >= MAP_PIECES && !band.lit {
                    Ok(())
                } else {
                    Err(Er::NotNow)
                }
            }
            _ => {
                let (Some(at), Some(home)) = (at, home) else {
                    return Err(Er::Gone);
                };
                // Across the water somebody has to row.
                if self.foot_joined(home, at) {
                    Ok(())
                } else {
                    needs(BuildingKind::Dock)
                }
            }
        }
    }

    /// The hall itself stands on ground that nobody can walk on, so its surroundings count.
    pub(super) fn foot_joined(&self, home: TilePos, at: TilePos) -> bool {
        self.land.joined(home, at) || (self.land.disc(home.center(), 3.5)).any(|p| self.land.joined(p, at))
    }

    /// Depth of the ways that leave the map.
    pub(super) fn way_depth(&self, c: usize, quest: Quest) -> u8 {
        match quest {
            Quest::FirstFire => 3,
            _ if self.civs[c].age >= Age::Crown => 3,
            _ => 2,
        }
    }

    fn thrift(&self, c: usize, heroes: &[u32]) -> f32 {
        self.party_gift(heroes.iter().map(|h| (c, *h)), |g| match g {
            Gift::Thrift(v) => Some(*v),
            _ => None,
        })
    }
    /// All gifts of one kind in a party together.
    fn party_gift(&self, who: impl Iterator<Item = (usize, u32)>, pick: impl Fn(&Gift) -> Option<f32>) -> f32 {
        who.filter_map(|(c, h)| self.heroes.hero(c, h))
            .flat_map(|h| self.heroes.gifts(h))
            .filter_map(|g| pick(&g))
            .sum()
    }
    fn trip_gift(&self, t: &Trip, pick: impl Fn(&Gift) -> Option<f32>) -> f32 {
        self.party_gift(t.party.iter().map(|p| (usize::from(p.0.0), p.1)), pick)
    }

    /// How much faster than others a party travels, there and back.
    fn swiftness(&self, t: &Trip) -> f32 {
        1.0 + self.trip_gift(t, |g| if let Gift::Swift(v) = g { Some(*v) } else { None })
    }

    /// Heroes who may go: ours, at home, well, and each only once.
    fn fit_to_go(&self, c: usize, heroes: &[PersonId]) -> Result<Vec<u32>, Er> {
        let mut out: Vec<u32> = Vec::new();
        for id in heroes.iter().take(PARTY_MOST + 1) {
            let h = self.at_home(c, *id)?;
            if h.hurt(self.tick) {
                return Err(Er::HeroHurt);
            }
            if out.contains(&h.id) {
                return Err(Er::Invalid);
            }
            out.push(h.id);
        }
        if out.is_empty() {
            return Err(Er::Invalid);
        }
        if out.len() > PARTY_MOST {
            return Err(Er::PartyFull(PARTY_MOST as u8));
        }
        Ok(out)
    }

    pub(crate) fn send_expedition(
        &mut self,
        civ: CivId,
        quest: Quest,
        site: Option<u32>,
        heroes: &[PersonId],
        kit: &[Kit],
        open: bool,
    ) -> Result<(), Er> {
        let c = usize::from(civ.0);
        let who = self.fit_to_go(c, heroes)?;
        let mut kit = kit.to_vec();
        kit.truncate(KIT_MOST + 1);
        kit.sort();
        if kit.len() > KIT_MOST || kit.windows(2).any(|w| w[0] == w[1]) || quest.on_map() != site.is_some() {
            return Err(Er::Invalid);
        }
        let place = match site {
            None => None,
            Some(id) => {
                let known = &self.heroes.bands[c].known;
                let s = known.iter().find(|s| s.id == id).ok_or(Er::Gone)?;
                if s.quest != quest {
                    return Err(Er::Invalid);
                }
                if s.spent.is_some() {
                    return Err(Er::Gone);
                }
                Some(s.clone())
            }
        };
        self.way_barred(c, self.capital(civ), quest, place.as_ref().map(|s| s.at))?;
        if quest == Quest::FirstFire {
            if who.len() < FIRE_PARTY {
                return Err(Er::NotEnoughPeople);
            }
            let old_hand = |id: &u32| self.heroes.hero(c, *id).is_some_and(|h| h.level() >= FIRE_LEVEL);
            if !who.iter().any(old_hand) {
                return Err(Er::NotNow);
            }
        }
        // The ways off the map are free again once a party is home and has rested, a place as soon as it is left.
        let same = |t: &Trip| t.civ == civ && t.quest == quest && t.site == site && (t.outbound() || !quest.on_map());
        if self.heroes.trips.iter().any(same) {
            return Err(Er::TripUnderWay);
        }
        let depth = place.as_ref().map_or_else(|| self.way_depth(c, quest), |s| s.depth);
        let thrift = self.thrift(c, &who);
        let [gold, food] = trip_cost(self.civs[c].age, quest, depth, who.len(), &kit, thrift);
        self.civs[c].pay(&[(Resource::Gold, gold), (Resource::Food, food)])?;

        let id = self.heroes.next_id;
        self.heroes.next_id += 1;
        for h in &who {
            if let Some(h) = self.heroes.hero_mut(c, *h) {
                h.post = Post::Away(id);
            }
        }
        self.civs[c].mods_dirty = true;
        let home = self.capital(civ).unwrap_or_default();
        let friends: Vec<CivId> = (self.civs.iter())
            .filter(|o| !o.fallen && o.id != civ && self.relation(civ, o.id) == Relation::Allied)
            .map(|o| o.id)
            .collect();
        let open = open && !friends.is_empty();
        let names = who.iter().map(|h| (civ, self.hero_name(c, *h))).collect();
        self.heroes.trips.push(Trip {
            id,
            civ,
            ally: None,
            open,
            quest,
            site,
            depth,
            party: who.iter().map(|h| (civ, *h)).collect(),
            names,
            kit,
            stage: TripStage::Gathering,
            since: self.tick,
            until: self.tick + if open { GATHER } else { 0 },
            way: Vec::new(),
            leg: 0,
            walk: Walk::resting(home),
            camped: false,
            arrived: false,
            scenes: Vec::new(),
            step: 0,
            rival: None,
            advice: None,
            haul: Haul::default(),
            pages: Vec::new(),
            turned: false,
        });
        if open {
            let realm = self.civs[c].name.clone();
            for f in friends {
                let text = fill(INVITED, &[("realm", &realm), ("place", &quest.word())]);
                self.tell(f, NoticeKind::Info, text, None);
            }
        } else {
            self.depart(self.heroes.trips.len() - 1);
        }
        Ok(())
    }

    fn trip_index(&self, id: u32) -> Result<usize, Er> {
        self.heroes.trips.iter().position(|t| t.id == id).ok_or(Er::Gone)
    }

    pub(crate) fn join_expedition(&mut self, civ: CivId, id: u32, heroes: &[PersonId]) -> Result<(), Er> {
        let c = usize::from(civ.0);
        let i = self.trip_index(id)?;
        let t = &self.heroes.trips[i];
        let friends = t.civ != civ && self.relation(civ, t.civ) == Relation::Allied;
        if !t.open || !friends {
            return Err(Er::NotYours);
        }
        if t.stage != TripStage::Gathering {
            return Err(Er::Gone);
        }
        if t.ally.is_some() {
            // One friend is company.
            return Err(Er::PartyFull(JOINT_MOST as u8));
        }
        let who = self.fit_to_go(c, heroes)?;
        let t = &self.heroes.trips[i];
        if t.party.len() + who.len() > JOINT_MOST {
            return Err(Er::PartyFull(JOINT_MOST as u8));
        }
        let (quest, depth, host) = (t.quest, t.depth, t.civ);
        let cost = trip_cost(self.civs[c].age, quest, depth, who.len(), &[], self.thrift(c, &who));
        self.civs[c].pay(&[(Resource::Gold, cost[0]), (Resource::Food, cost[1])])?;
        for h in &who {
            if let Some(h) = self.heroes.hero_mut(c, *h) {
                h.post = Post::Away(id);
            }
        }
        self.civs[c].mods_dirty = true;
        let names: Vec<_> = who.iter().map(|h| (civ, self.hero_name(c, *h))).collect();
        let t = &mut self.heroes.trips[i];
        t.names.extend(names);
        t.ally = Some(civ);
        t.party.extend(who.iter().map(|h| (civ, *h)));
        let realm = self.civs[c].name.clone();
        let text = fill(JOINED, &[("realm", &realm), ("place", &quest.word())]);
        self.tell(host, NoticeKind::Good, text, None);
        self.shift_opinion(host, civ, 4.0);
        self.shift_opinion(civ, host, 4.0);
        // Nobody else is expected.
        self.depart(i);
        Ok(())
    }

    /// Off they go.
    fn depart(&mut self, i: usize) {
        let now = self.tick;
        let t = &self.heroes.trips[i];
        let (civ, quest, site) = (t.civ, t.quest, t.site);
        let c = usize::from(civ.0);
        let swift = self.swiftness(t);
        let home = self.capital(civ).unwrap_or(t.walk.from);
        let at = site
            .and_then(|s| self.heroes.bands[c].known.iter().find(|k| k.id == s))
            .map(|s| s.at);
        let mut scenes: Vec<Scene> = quest.def().scenes.to_vec();
        let mut way = Vec::new();
        if let Some(at) = at {
            let k = self.heroes.rng.below(Scene::TRAIL.len());
            scenes.insert(0, Scene::TRAIL[k]);
            way = self.stretches(civ, home, at);
        }
        let length: f32 = way.windows(2).map(|w| w[0].center().dist(w[1].center())).sum();
        // However close it is, it is a walk.
        let least = LEAST_WAY as f32 / SECOND as f32;
        let speed = (PACE * swift).min(length.max(1.0) / least);
        let ticks = if way.is_empty() {
            (self.way_ticks(None, quest, None) as f32 / swift) as u64
        } else {
            (length / speed * SECOND as f32) as u64
        };
        let first = [way.first().copied(), way.get(1).copied()];
        let t = &mut self.heroes.trips[i];
        t.scenes = scenes;
        t.stage = TripStage::Walking;
        (t.since, t.until) = (now, now + ticks);
        t.way = way;
        t.walk = Walk {
            from: first[0].unwrap_or(home),
            to: first[1].unwrap_or(home),
            since: now,
            speed,
        };
        for (civ, who) in self.leaders(i) {
            let text = fill(SET_OUT, &[("name", &who), ("place", &quest.word())]);
            self.tell(
                civ,
                NoticeKind::Info,
                text,
                at.filter(|_| civ == self.heroes.trips[i].civ),
            );
        }
    }

    /// The realms of a party, each with the most experienced of its heroes.
    fn leaders(&self, i: usize) -> Vec<(CivId, String)> {
        let t = &self.heroes.trips[i];
        t.realms()
            .filter_map(|civ| {
                let c = usize::from(civ.0);
                let best = (t.party.iter().filter(|p| p.0 == civ))
                    .filter_map(|p| self.heroes.hero(c, p.1))
                    .max_by_key(|h| (h.xp, std::cmp::Reverse(h.id)))?;
                Some((civ, self.hero_name(c, best.id)))
            })
            .collect()
    }

    /// The way from home to a place in short straight pieces. As the crow flies where feet do not go.
    pub(super) fn stretches(&self, civ: CivId, home: TilePos, at: TilePos) -> Vec<TilePos> {
        let door = self.open_spot(Some(civ), home.center()).unwrap_or(home.center());
        let mut out = vec![door.tile()];
        let path = (self.foot_joined(home, at))
            .then(|| self.path_for(Some(civ), door, at.center(), crate::units::PATH_NODES))
            .flatten()
            .filter(|p| p.last().is_some_and(|l| l.dist(at.center()) < 4.0));
        // Across open ground a path is one long line, which is cut into pieces like any other.
        let go = |out: &mut Vec<TilePos>, to: Pos| {
            let from = out[out.len() - 1].center();
            let n = (from.dist(to) / LEG as f32).ceil().max(1.0) as usize;
            for k in 1..=n {
                let f = k as f32 / n as f32;
                out.push(Pos::new(from.x + (to.x - from.x) * f, from.y + (to.y - from.y) * f).tile());
            }
        };
        let mut run = 0.0;
        for p in path.iter().flatten() {
            run += p.dist(out[out.len() - 1].center());
            if run >= LEG as f32 {
                go(&mut out, *p);
                run = 0.0;
            }
        }
        if out[out.len() - 1] != at || out.len() == 1 {
            go(&mut out, at.center());
        }
        out
    }

    pub(super) fn trips_step(&mut self) {
        let now = self.tick;
        // Those that come home are taken off the list, so go from the back.
        for i in (0..self.heroes.trips.len()).rev() {
            if self.heroes.trips[i].party.is_empty() {
                self.lose_party(i);
                continue;
            }
            let t = &self.heroes.trips[i];
            let due = t.until <= now;
            let told = (t.id, t.pages.len());
            match t.stage {
                TripStage::Gathering if due => self.depart(i),
                TripStage::Walking | TripStage::Returning if t.way.is_empty() => {
                    if due {
                        self.come_to_end(i);
                    }
                }
                // Nobody has answered, so they are careful. What friends think is only for the ruler to know.
                TripStage::Deciding if due => {
                    self.play_out(i, 2);
                    self.tell_unasked(told);
                }
                TripStage::Resting if due => {
                    if t.arrived {
                        self.open_scene(i);
                    } else {
                        self.break_camp(i);
                    }
                }
                _ => {}
            }
        }
    }

    /// How a scene ended that the ruler did not decide, and so may not have seen.
    fn tell_unasked(&mut self, (id, pages): (u32, usize)) {
        let Some(t) = self.heroes.trips.iter().find(|t| t.id == id) else {
            return;
        };
        let (civ, text) = (t.civ, t.pages.get(pages).map(|p| p.text.clone()));
        if let Some(text) = text {
            self.tell(civ, NoticeKind::Info, text, None);
        }
    }

    /// Those on foot go on as soon as they reach the end of a stretch, or a long way would take longer than it says.
    pub(super) fn walkers_step(&mut self) {
        for i in (0..self.heroes.trips.len()).rev() {
            let t = &self.heroes.trips[i];
            let walking = matches!(t.stage, TripStage::Walking | TripStage::Returning);
            if walking && !t.way.is_empty() && !t.party.is_empty() {
                self.walk_on(i);
            }
        }
    }

    fn walk_on(&mut self, i: usize) {
        let now = self.tick;
        let t = &mut self.heroes.trips[i];
        if t.walk.part(now as f64) < 1.0 {
            return;
        }
        t.leg += 1;
        if t.leg + 1 >= t.way.len() {
            t.leg = t.way.len() - 1;
            // They go home as fast as they came.
            t.walk = Walk {
                speed: t.walk.speed,
                ..Walk::resting(t.way[t.leg])
            };
            self.come_to_end(i);
            return;
        }
        let (from, to, speed) = (t.way[t.leg], t.way[t.leg + 1], t.walk.speed);
        t.walk = Walk {
            from,
            to,
            since: now,
            speed,
        };
        if t.stage == TripStage::Walking && !t.camped && t.leg * 2 >= t.way.len() - 1 {
            t.camped = true;
            t.walk = Walk {
                speed,
                ..Walk::resting(from)
            };
            self.open_scene(i);
        }
    }

    /// On from the camp half way.
    fn break_camp(&mut self, i: usize) {
        let now = self.tick;
        let t = &mut self.heroes.trips[i];
        let left: f32 = (t.way[t.leg..].windows(2))
            .map(|w| w[0].center().dist(w[1].center()))
            .sum();
        t.stage = TripStage::Walking;
        (t.since, t.until) = (now, now + (left / t.walk.speed * SECOND as f32) as u64);
        t.walk = Walk {
            from: t.way[t.leg],
            to: t.way[(t.leg + 1).min(t.way.len() - 1)],
            since: now,
            speed: t.walk.speed,
        };
    }

    /// There, or home again.
    fn come_to_end(&mut self, i: usize) {
        if self.heroes.trips[i].stage == TripStage::Returning {
            self.come_home(i);
            return;
        }
        let t = &mut self.heroes.trips[i];
        t.arrived = true;
        // The way was too short for a camp, and for what would have happened there.
        if !t.camped && !t.way.is_empty() {
            t.camped = true;
            t.scenes.drain(..t.scenes.len().min(1));
        }
        let (civ, quest, site) = (t.civ, t.quest, t.site);
        let place = quest.word();
        let place = [("place", place.as_str())];
        if let Some(id) = site {
            let c = usize::from(civ.0);
            let there = self.site(id).cloned();
            let Some(s) = there.filter(|s| s.spent.is_none()) else {
                self.heroes.bands[c].known.retain(|k| k.id != id);
                self.tell(civ, NoticeKind::Warning, fill(GONE_ALREADY, &place), None);
                self.turn_home(i, false);
                return;
            };
            self.reveal(c, s.at.center(), 6.0);
            self.meet_rivals(i, id);
        }
        let at = self.heroes.trips[i].way.last().copied();
        // Whoever sent them is asked a question at once. Friends hear that they are there.
        if let Some(r) = self.heroes.trips[i].ally {
            self.tell(r, NoticeKind::Info, fill(ARRIVED, &place), at);
        }
        self.open_scene(i);
    }

    /// Is somebody else here?
    fn meet_rivals(&mut self, i: usize, site: u32) {
        let t = &self.heroes.trips[i];
        let ours: Vec<CivId> = t.realms().collect();
        let there = |o: &&Trip| o.id != t.id && o.site == Some(site) && o.arrived && o.outbound();
        let other = (self.heroes.trips.iter().filter(there))
            .map(|o| o.civ)
            .find(|o| !ours.contains(o));
        let Some(other) = other else { return };
        let (civ, quest) = (t.civ, t.quest);
        self.introduce(civ, other);
        let realm = self.civs[usize::from(civ.0)].name.clone();
        let text = fill(RIVALS, &[("realm", &realm), ("place", &quest.word())]);
        self.tell(other, NoticeKind::Info, text, None);
        let t = &mut self.heroes.trips[i];
        let step = usize::from(t.step).min(t.scenes.len());
        t.scenes.insert(step, Scene::OtherLanterns);
        t.rival = Some(other);
    }

    pub(super) fn open_scene(&mut self, i: usize) {
        let now = self.tick;
        let t = &mut self.heroes.trips[i];
        let Some(scene) = t.scenes.get(usize::from(t.step)).copied() else {
            self.turn_home(i, false);
            return;
        };
        t.stage = TripStage::Deciding;
        t.advice = None;
        (t.since, t.until) = (now, now + PONDER);
        let civ = t.civ;
        let name = (self.leaders(i).into_iter().find(|l| l.0 == civ)).map_or_else(String::new, |l| l.1);
        let text = fill(DECIDE, &[("name", &name), ("scene", &scene.word())]);
        self.tell(civ, NoticeKind::Warning, text, None);
    }

    pub(crate) fn decide_expedition(&mut self, civ: CivId, id: u32, step: u8, choice: u8) -> Result<(), Er> {
        let i = self.trip_index(id)?;
        let t = &self.heroes.trips[i];
        if t.civ != civ && t.ally != Some(civ) {
            return Err(Er::Gone);
        }
        // Nobody listens to friends who are none any more.
        if t.civ != civ && self.relation(civ, t.civ) != Relation::Allied {
            return Err(Er::NotYours);
        }
        let t = &mut self.heroes.trips[i];
        // Somebody else at the same table may have been quicker.
        if t.stage != TripStage::Deciding || t.step != step {
            return Err(Er::NotNow);
        }
        if choice > 2 {
            return Err(Er::Invalid);
        }
        if t.civ == civ {
            self.play_out(i, usize::from(choice));
        } else {
            t.advice = Some(choice);
        }
        Ok(())
    }

    pub(crate) fn recall_expedition(&mut self, civ: CivId, id: u32) -> Result<(), Er> {
        let i = self.trip_index(id)?;
        let t = &self.heroes.trips[i];
        if t.civ != civ {
            return Err(Er::NotYours);
        }
        if t.stage == TripStage::Returning {
            return Err(Er::NotNow);
        }
        self.turn_home(i, true);
        Ok(())
    }

    // --- scenes -----------------------------------------------------------------------------------------------------

    /// How a choice stands for a party, or `None` if nobody is left in it.
    pub(super) fn trip_odds(&self, t: &Trip, choice: &Choice) -> Option<Odds> {
        let now = self.tick;
        let each: Vec<(u8, bool, u32)> = (t.party.iter())
            .map(|(civ, id)| {
                let Some(h) = self.heroes.hero(usize::from(civ.0), *id) else {
                    return (0, false, 0);
                };
                let hurt = h.hurt(now);
                let skill = choice.craft.map_or(0, |c| self.heroes.crafts(h)[c.index()]);
                (skill.saturating_sub(if hurt { HURT_COSTS } else { 0 }), hurt, h.xp)
            })
            .collect();
        let who = (0..each.len()).max_by_key(|k| (each[*k].0, each[*k].2, std::cmp::Reverse(*k)))?;
        let (skill, hurt, _) = each[who];
        if choice.craft.is_none() {
            return Some(Odds {
                chance: 100,
                who,
                skill: 0,
                help: 0,
                hard: 0,
                hurt,
            });
        }
        let all: Vec<u8> = each.iter().map(|e| e.0).collect();
        let help = party_craft(&all) - skill;
        let hard = choice.hard + t.depth.saturating_sub(1);
        let packed = choice.kit.is_some_and(|k| t.kit.contains(&k));
        let chance = 0.5 + 0.07 * (f32::from(skill + help) - f32::from(hard)) + if packed { KIT_HELPS } else { 0.0 };
        Some(Odds {
            chance: (chance * 100.0).round().clamp(5.0, 95.0) as u8,
            who,
            skill,
            help,
            hard,
            hurt,
        })
    }

    pub(super) fn play_out(&mut self, i: usize, choice: usize) {
        let t = &self.heroes.trips[i];
        let Some(scene) = t.scene() else { return };
        let c = &scene.def().choices[choice.min(2)];
        let Some(odds) = self.trip_odds(t, c) else { return };
        let (owner, hero) = t.party[odds.who];
        let o = usize::from(owner.0);
        let won = self.heroes.rng.below(100) < usize::from(odds.chance);
        let ending = if won { &c.win } else { &c.lose };
        let name = self.hero_name(o, hero);
        let town = self.folk_town(o, hero);
        let t = &self.heroes.trips[i];
        let realm = t
            .rival
            .map_or_else(String::new, |r| self.civs[usize::from(r.0)].name.clone());
        let text = fill(ending.text, &[("name", &name), ("town", &town), ("realm", &realm)]);

        let xp = match (c.craft, won) {
            (None, _) => 6 + 2 * u32::from(t.depth),
            (_, true) => 20 + 8 * u32::from(t.depth),
            (_, false) => 12 + 4 * u32::from(t.depth),
        };
        let teachers: Vec<(u32, f32)> = (t.party.iter())
            .filter_map(|p| self.heroes.hero(usize::from(p.0.0), p.1))
            .flat_map(|h| self.heroes.gifts(h).into_iter().map(move |g| (h.id, g)))
            .filter_map(|(id, g)| if let Gift::Teach(v) = g { Some((id, v)) } else { None })
            .collect();
        for (civ, id) in t.party.clone() {
            let taught = teachers.iter().filter(|t| t.0 != id).map(|t| t.1).fold(0.0, f32::max);
            self.teach(usize::from(civ.0), id, (xp as f32 * (1.0 + taught)).round() as u32);
        }

        let finds = self.collect(i, ending.finds, (owner, hero), c.deadly && odds.hurt);
        if scene == Scene::OtherLanterns
            && let Some(r) = self.heroes.trips[i].rival
        {
            let host = self.heroes.trips[i].civ;
            let warmth = match c.craft {
                Some(Craft::Guile) => -4.0,
                _ => 3.0,
            };
            self.shift_opinion(r, host, warmth);
            self.shift_opinion(host, r, warmth);
        }
        let now = self.tick;
        let died = self.heroes.hero(o, hero).is_none();
        let t = &mut self.heroes.trips[i];
        // What was written for a wound is not true of somebody who died of it.
        let text = match (died, t.party.is_empty()) {
            (false, _) => text,
            (true, false) => fill(DIED_AMONG_FRIENDS, &[("name", &name)]),
            (true, true) => fill(DIED_ALONE, &[("name", &name)]),
        };
        // No notice: whoever decides reads it in the window, and it stays in the story.
        t.pages.push(TripPage {
            scene,
            choice: choice.min(2) as u8,
            won,
            text,
            finds: finds.0,
        });
        if t.party.is_empty() {
            self.lose_party(i);
            return;
        }
        // Nobody of theirs is left to come home and tell the story.
        if died && !t.party.iter().any(|p| p.0 == owner) {
            let t = t.clone();
            self.remember_lost(owner, &t);
        }
        let t = &mut self.heroes.trips[i];
        // With nobody left of those whose idea it was, their friends decide.
        if !t.party.iter().any(|p| p.0 == t.civ) {
            if let Some(a) = t.ally.take() {
                t.civ = a;
            }
        } else if t.ally.is_some_and(|a| !t.party.iter().any(|p| p.0 == a)) {
            t.ally = None;
        }
        t.step += 1;
        if usize::from(t.step) < t.scenes.len() {
            t.stage = TripStage::Resting;
            let breath = if t.way.is_empty() { LONG_BREATH } else { BREATH };
            (t.since, t.until) = (now, now + breath + finds.1);
            return;
        }
        if let Some(id) = t.site {
            let realms: Vec<CivId> = t.realms().collect();
            self.empty_site(id);
            if let Some(s) = self.site(id).cloned() {
                for r in realms {
                    self.learn_of(usize::from(r.0), s.clone(), false);
                }
            }
        }
        self.turn_home(i, false);
        let t = &mut self.heroes.trips[i];
        t.until += finds.1;
        // On the map the walk itself starts later.
        t.walk.since += finds.1;
    }

    /// Takes what an ending brings. Returns it in words, and the time it costs.
    fn collect(&mut self, i: usize, finds: &[Find], who: (CivId, u32), mortal: bool) -> (String, u64) {
        let t = &self.heroes.trips[i];
        let (host, ally, depth, id) = (t.civ, t.ally, t.depth, t.id);
        let better = 1.0 + self.trip_gift(t, |g| if let Gift::Haul(v) = g { Some(*v) } else { None });
        let age = self.civs[usize::from(host.0)].age;
        let near = 0.85 + 0.25 * f32::from(depth - 1);
        let worth = grown(age) * near * better;
        let mut words: Vec<String> = Vec::new();
        // Whole sentences, which come after the list.
        let mut notes: Vec<String> = Vec::new();
        let mut delay = 0;
        for f in finds {
            let carry = |sim: &mut Self, r: Resource, n: f32, words: &mut Vec<String>| {
                let n = n.round().max(1.0);
                *sim.heroes.trips[i].haul.goods.entry(r).or_insert(0.0) += n;
                words.push(r.change(n));
            };
            match *f {
                Find::Gold(n) => carry(self, Resource::Gold, n * worth, &mut words),
                Find::Food(n) => carry(self, Resource::Food, n * worth, &mut words),
                Find::Goods(n) => {
                    use Resource::*;
                    let r = [Wood, Planks, Bricks, Tools, Cloth][age.index()];
                    carry(self, r, n * 4.0 * worth / r.base_price(), &mut words);
                }
                Find::Knowledge(n) => {
                    let n = (n * grown(age) * near).round();
                    self.heroes.trips[i].haul.knowledge += n;
                    words.push(say!("{n} knowledge", n = signed(n, 0)));
                }
                Find::Culture(n) => {
                    let n = (n * grown(age) * near).round();
                    self.heroes.trips[i].haul.culture += n;
                    words.push(say!("{n} culture", n = signed(n, 0)));
                }
                Find::Relic(p) => {
                    let lucky = self.heroes.rng.chance(p);
                    match self.find_relic().filter(|_| lucky) {
                        Some(r) => {
                            // It belongs to whoever picked it up.
                            self.heroes.relics[r.index()] = Lies::Bagged(who.0, id);
                            let c = usize::from(who.0.0);
                            self.folk_road_page(c, who.1, Chapter::FoundRelic, r.index() as u32);
                            words.push(r.word());
                        }
                        None => carry(self, Resource::Gold, 14.0 * worth, &mut words),
                    }
                }
                Find::MapPiece => {
                    if depth < 2 {
                        continue;
                    }
                    for civ in [Some(host), ally].into_iter().flatten() {
                        self.find_piece(civ, &mut words);
                    }
                }
                Find::Rumour => {
                    let mut heard = false;
                    for civ in [Some(host), ally].into_iter().flatten() {
                        heard |= self.word_of_a_site(usize::from(civ.0));
                    }
                    if !heard {
                        carry(self, Resource::Gold, 10.0 * worth, &mut words);
                    }
                }
                Find::Delay(secs) => delay += (secs * SECOND as f32) as u64,
                Find::Wound => notes.push(self.wound(i, who, mortal)),
            }
        }
        let mut text = String::new();
        if !words.is_empty() {
            // translators: a list as a sentence of its own.
            text = say!("{things}.", things = many(&words));
        }
        for n in notes {
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(&n);
        }
        (text, delay)
    }

    fn find_piece(&mut self, civ: CivId, words: &mut Vec<String>) {
        let Some(b) = self.heroes.bands.get_mut(usize::from(civ.0)) else {
            return;
        };
        if b.pieces >= MAP_PIECES {
            return;
        }
        b.pieces += 1;
        let (n, most) = (b.pieces.to_string(), MAP_PIECES.to_string());
        let whole = b.pieces == MAP_PIECES;
        let text = fill(PIECE_FOUND, &[("n", &n), ("most", &most)]);
        self.tell(civ, NoticeKind::Good, text, None);
        if whole {
            self.tell(civ, NoticeKind::Epic, known(MAP_WHOLE, &[]), None);
        }
        // translators: in a list of what heroes bring home
        let piece = say!("a piece of the old map");
        if !words.contains(&piece) {
            words.push(piece);
        }
    }

    fn wound(&mut self, i: usize, (civ, id): (CivId, u32), mortal: bool) -> String {
        let t = &self.heroes.trips[i];
        let mut through = if t.kit.contains(&Kit::Remedies) {
            1.0 - REMEDIES_SPARE
        } else {
            1.0
        };
        for p in &t.party {
            let Some(h) = self.heroes.hero(usize::from(p.0.0), p.1) else {
                continue;
            };
            for g in self.heroes.gifts(h) {
                if let Gift::Nurse(v) = g {
                    through *= 1.0 - v;
                }
            }
        }
        if !self.heroes.rng.chance(through) {
            return known(NO_HARM, &[]);
        }
        let c = usize::from(civ.0);
        let name = self.hero_name(c, id);
        let slips = (self.heroes.hero(c, id)).is_some_and(|h| self.heroes.gifts(h).contains(&Gift::Escape));
        if mortal && !slips && self.heroes.rng.chance(DIES) {
            self.lose_hero(c, id, false);
            return fill(HERO_DIED, &[("name", &name)]);
        }
        self.hurt_hero(c, id);
        fill(HURT, &[("name", &name)])
    }

    // --- home -------------------------------------------------------------------------------------------------------

    fn turn_home(&mut self, i: usize, early: bool) {
        let now = self.tick;
        let swift = self.swiftness(&self.heroes.trips[i]);
        let t = &mut self.heroes.trips[i];
        let off_map = t.way.is_empty();
        let gone = match t.stage {
            // Those who have not left are back at once, those half way there have half the way back.
            TripStage::Gathering => 0,
            TripStage::Walking if off_map => now - t.since,
            _ => u64::MAX,
        };
        t.turned = early;
        t.stage = TripStage::Returning;
        if off_map {
            let far = if t.quest == Quest::FirstFire { FIRE_WAY } else { FAR_WAY };
            let far = (far as f32 / swift) as u64;
            (t.since, t.until) = (now, now + gone.min(far));
        } else {
            // Back along the pieces behind them, from where they are.
            let here = t.walk.pos(now as f64).tile();
            let mut back: Vec<TilePos> = t.way[..=t.leg.min(t.way.len() - 1)].to_vec();
            back.push(here);
            back.dedup();
            back.reverse();
            if back.len() == 1 {
                back.push(back[0]);
            }
            let length: f32 = back.windows(2).map(|w| w[0].center().dist(w[1].center())).sum();
            let speed = t.walk.speed;
            t.leg = 0;
            t.walk = Walk {
                from: back[0],
                to: back[1],
                since: now,
                speed,
            };
            t.way = back;
            (t.since, t.until) = (now, now + (length / speed * SECOND as f32) as u64);
        }
        if early {
            for (civ, who) in self.leaders(i) {
                let place = self.heroes.trips[i].quest.word();
                let text = fill(TURNED_BACK, &[("name", &who), ("place", &place)]);
                self.tell(civ, NoticeKind::Info, text, None);
            }
        }
    }

    /// What a party carries, or "".
    pub(super) fn haul_words(&self, t: &Trip, civ: CivId) -> String {
        let share = if t.ally.is_some() { SHARE } else { 1.0 };
        let mut out: Vec<String> = (t.haul.goods.iter())
            .map(|(r, n)| {
                // translators: how much of something, such as "12 wood".
                say!("{n} {goods}", n = num(n * share, 0), goods = r.inside())
            })
            .collect();
        if t.haul.knowledge > 0.0 {
            out.push(say!("{n} knowledge", n = num(t.haul.knowledge * share, 0)));
        }
        if t.haul.culture > 0.0 {
            out.push(say!("{n} culture", n = num(t.haul.culture * share, 0)));
        }
        for (r, l) in Relic::ALL.iter().zip(&self.heroes.relics) {
            if *l == Lies::Bagged(civ, t.id) {
                out.push(r.word());
            }
        }
        many(&out)
    }

    fn come_home(&mut self, i: usize) {
        let leaders = self.leaders(i);
        let t = self.heroes.trips[i].clone();
        let share = if t.ally.is_some() { SHARE } else { 1.0 };
        // The last page is about the fire, if they got that far.
        let at_fire = t.quest == Quest::FirstFire && t.pages.iter().any(|p| p.scene == Scene::TheFirstFire);
        for (civ, leader) in leaders {
            let c = usize::from(civ.0);
            let haul = self.haul_words(&t, civ);
            for (r, n) in &t.haul.goods {
                self.civs[c].gain(*r, (n * share).round());
            }
            if t.haul.knowledge > 0.0 {
                self.add_knowledge(c, (t.haul.knowledge * share).round());
            }
            if t.haul.culture > 0.0 {
                self.add_culture(c, (t.haul.culture * share).round());
            }
            for k in 0..self.heroes.relics.len() {
                if self.heroes.relics[k] == Lies::Bagged(civ, t.id) {
                    self.heroes.relics[k] = Lies::Stored(civ);
                    let thing = Relic::ALL[k].word();
                    self.folk_road_news(c, News::RelicFound, &leader, &thing);
                    let text = fill(RELIC_FOUND, &[("thing", &thing)]);
                    self.tell(civ, NoticeKind::Good, text.clone(), None);
                    self.hero_entry(c, text);
                }
            }
            let mut names = Vec::new();
            for (_, id) in t.party.iter().filter(|p| p.0 == civ) {
                names.push(self.hero_name(c, *id));
                if let Some(h) = self.heroes.hero_mut(c, *id) {
                    h.post = Post::Home;
                    h.trips = h.trips.saturating_add(1);
                }
                if !t.pages.is_empty() {
                    let page = if at_fire {
                        Chapter::SawFirstFire
                    } else {
                        Chapter::CameBack
                    };
                    self.folk_road_page(c, *id, page, t.quest.index() as u32);
                }
            }
            self.civs[c].mods_dirty = true;
            let band = &mut self.heroes.bands[c];
            if !t.turned && !t.pages.is_empty() {
                band.done += 1;
            }
            if matches!(t.quest, Quest::FarIsles | Quest::LongRoad) {
                band.rested = self.tick + SEASON_OFF;
            }
            if !t.pages.is_empty() {
                band.remember(PastTrip {
                    id: t.id,
                    quest: t.quest,
                    tick: self.tick,
                    names: hm_words::many(&names),
                    haul: haul.clone(),
                    pages: t.pages.clone(),
                    lost: false,
                });
                self.folk_road_news(c, News::HeroHome, &leader, &t.quest.word());
            }
            let text = fill(HOME_AGAIN, &[("name", &leader), ("place", &t.quest.word())]);
            let bag = if haul.is_empty() {
                known(NOTHING_FOUND, &[])
            } else {
                fill(BROUGHT, &[("things", &haul)])
            };
            self.tell(civ, NoticeKind::Good, format!("{text} {bag}"), self.capital(civ));
            if !t.pages.is_empty() {
                self.hero_entry(c, text);
            }
            if at_fire {
                self.light_home(civ, &leader, &t);
            }
        }
        self.heroes.trips.remove(i);
        // Whoever carried the rest did not come home with it.
        self.unpack(t.id);
    }

    /// Somebody has been to the first fire and back.
    pub(super) fn light_home(&mut self, civ: CivId, leader: &str, t: &Trip) {
        let c = usize::from(civ.0);
        // The world hears of a realm's first time, and it counts once.
        let again = std::mem::replace(&mut self.heroes.bands[c].lit, true);
        let realm = self.civs[c].name.clone();
        let ember = t.pages.last().is_some_and(|p| p.won && p.choice < 2) && t.civ == civ;
        let mut line = FIRE_FOUND;
        if ember {
            let k = Relic::FirstEmber.index();
            match self.heroes.relics[k].owner() {
                None => {
                    self.heroes.relics[k] = Lies::Stored(civ);
                    line = EMBER_FOUND;
                }
                Some(o) if o != civ => {
                    let theirs = self.civs[usize::from(o.0)].name.clone();
                    self.tell(civ, NoticeKind::Info, fill(EMBER_COLD, &[("realm", &theirs)]), None);
                }
                _ => {}
            }
        }
        if again {
            if line == EMBER_FOUND {
                let text = fill(RELIC_FOUND, &[("thing", &Relic::FirstEmber.word())]);
                self.tell(civ, NoticeKind::Good, text, None);
            }
            return;
        }
        let text = fill(line, &[("name", leader), ("realm", &realm)]);
        self.folk_road_news(c, News::FirstFire, leader, "");
        if self.heroes.fire.is_none() {
            self.heroes.fire = Some((civ, leader.to_string()));
        } else {
            self.civs[c].life.prestige += FIRE_PRESTIGE;
        }
        self.notice(Audience::All, NoticeKind::Epic, text.clone(), None);
        self.chronicle(Some(civ), ChronicleKind::Deed, text);
    }

    /// Nobody is coming back.
    fn lose_party(&mut self, i: usize) {
        let t = self.heroes.trips.remove(i);
        self.unpack(t.id);
        for r in t.realms() {
            self.remember_lost(r, &t);
            let text = fill(LOST_PARTY, &[("place", &t.quest.word())]);
            self.tell(r, NoticeKind::Danger, text, None);
        }
    }

    /// Those at home learn how it ended, although nobody came back to tell them.
    fn remember_lost(&mut self, civ: CivId, t: &Trip) {
        let names: Vec<&str> = (t.names.iter()).filter(|n| n.0 == civ).map(|n| n.1.as_str()).collect();
        let tick = self.tick;
        if let Some(band) = self.heroes.bands.get_mut(usize::from(civ.0))
            && !t.pages.is_empty()
        {
            band.remember(PastTrip {
                id: t.id,
                quest: t.quest,
                tick,
                names: hm_words::many(&names),
                haul: String::new(),
                pages: t.pages.clone(),
                lost: true,
            });
        }
    }

    /// What was in the bags is out there again.
    fn unpack(&mut self, trip: u32) {
        for l in &mut self.heroes.relics {
            if matches!(l, Lies::Bagged(_, t) if *t == trip) {
                *l = Lies::Hidden;
            }
        }
    }

    /// A realm is gone, and with it its people on the road. Friends go on alone.
    pub(super) fn trips_without(&mut self, civ: CivId) {
        let mut over = Vec::new();
        for t in &mut self.heroes.trips {
            t.party.retain(|p| p.0 != civ);
            if t.ally == Some(civ) {
                t.ally = None;
            }
            if t.civ == civ {
                match t.ally.take() {
                    Some(a) => t.civ = a,
                    None => over.push(t.id),
                }
            }
            if t.rival == Some(civ)
                && !t
                    .scenes
                    .get(usize::from(t.step))
                    .is_some_and(|s| *s == Scene::OtherLanterns)
            {
                t.rival = None;
            }
        }
        for id in over {
            self.heroes.trips.retain(|t| t.id != id);
            self.unpack(id);
        }
    }
}

impl Band {
    fn remember(&mut self, trip: PastTrip) {
        self.past.push(trip);
        if self.past.len() > PAST_KEPT {
            self.past.remove(0);
        }
    }
}

impl Sim {
    /// What people on the road see, for whoever sent them.
    pub(crate) fn party_eyes(&self, c: usize) -> impl Iterator<Item = (Pos, f32)> + '_ {
        let me = CivId(c as u16);
        (self.heroes.trips.iter())
            .filter(move |t| !t.way.is_empty() && t.party.iter().any(|p| p.0 == me))
            .map(|t| (t.walk.pos(self.tick as f64), 4.0))
    }
}
