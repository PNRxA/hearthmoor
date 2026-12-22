//! Agents: a few named people who run errands in other realms, and what happens when somebody notices.
//!
//! Nobody can be ruined this way. Realms under protection, realms whose ruler is away and allies are left alone; after
//! any harm the victim has a while of peace from everyone, and always learns that something happened.

use crate::mods::TempKind;
use crate::*;
use CommandError as Er;

const SECOND: u64 = TICKS_PER_SECOND as u64;
const MINUTE: u64 = 60 * SECOND;
/// How long unransomed agents are held.
const CELL: u64 = 8 * MINUTE;
/// Between two looks over the shoulder of somebody who keeps watch.
const GLANCE: u64 = 150 * SECOND;
/// How far an agent keeping watch sees.
const WINDOW: f32 = 11.0;
/// Towers this close to a town hall see who comes and goes.
const TOWER_REACH: f32 = 14.0;
/// Out of ten failures, how many end in a cell, and how many more where somebody stands guard.
const CAUGHT: f32 = 0.55;
const CAUGHT_GUARDED: f32 = 0.2;
/// Share of the chance to fail with which somebody was seen although all went well.
const NOTICED: f32 = 0.35;
const LEVEL_BONUS: f32 = 0.10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Errand {
    pub mission: Mission,
    pub town: BuildingId,
    /// Whose town it was when the agent set out.
    pub owner: CivId,
}

/// Where an agent is. Numbers are the ticks at which that ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Post {
    Learning(u64),
    Home,
    Away(Errand, u64),
    Working(Errand, u64),
    /// Until called home; the number is the next moment of danger.
    Settled(Errand, u64),
    Returning(u64),
    Captive {
        by: CivId,
        ransom: u32,
        until: u64,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Agent {
    pub id: u32,
    pub name: u8,
    pub face: u8,
    pub quirk: u8,
    /// Errands that went well.
    pub done: u32,
    pub post: Post,
}

impl Agent {
    pub fn name(&self) -> &'static str {
        AGENT_NAMES[usize::from(self.name) % AGENT_NAMES.len()]
    }
    /// 1..=3
    pub fn level(&self) -> usize {
        1 + AGENT_LESSONS.iter().filter(|n| self.done >= **n).count()
    }
}

/// Everything discreet about a realm.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Cloak {
    pub agents: Vec<Agent>,
    /// Town halls of other realms seen so far, whoever owns them now.
    pub seen: BTreeSet<u32>,
    /// Until when we may not try to harm a realm again.
    pub grudges: BTreeMap<u16, u64>,
    /// Until when nobody may harm us.
    pub peace_until: u64,
    /// Errands abroad that went well, for the books.
    pub done: u32,
}

impl Cloak {
    /// Every realm mentioned here.
    pub fn owners(&self) -> impl Iterator<Item = CivId> + '_ {
        (self.agents.iter()).filter_map(|a| match a.post {
            Post::Away(e, _) | Post::Working(e, _) | Post::Settled(e, _) => Some(e.owner),
            Post::Captive { by, .. } => Some(by),
            _ => None,
        })
    }
}

/// Chances of one errand, and what they are made of.
struct Odds {
    good: f32,
    /// Of ending in a cell.
    cell: f32,
}

impl Sim {
    /// Once a second for every living realm.
    pub(crate) fn agents_step(&mut self, c: usize) {
        let me = CivId(c as u16);
        let beat = self.tick / ECON_TICKS + c as u64;
        if beat.is_multiple_of(5) {
            self.note_towns(c);
        }
        for i in 0..self.civs[c].life.cloak.agents.len() {
            let now = self.tick;
            let a = &self.civs[c].life.cloak.agents[i];
            let name = a.name();
            let next = match a.post {
                Post::Learning(t) if t <= now => {
                    let text = format!("{name} is ready for work, and was never here.");
                    self.tell(me, NoticeKind::Good, text, None);
                    Post::Home
                }
                Post::Returning(t) if t <= now => Post::Home,
                Post::Away(e, _) | Post::Working(e, _) | Post::Settled(e, _) if self.called_off(c, &e).is_some() => {
                    let why = self.called_off(c, &e).unwrap_or_default();
                    self.tell(me, NoticeKind::Info, format!("{name} is on the way home. {why}"), None);
                    self.way_home(c, &e)
                }
                Post::Away(e, t) if t <= now => self.arrive(c, i, e),
                Post::Working(e, t) if t <= now => self.attempt(c, i, e),
                Post::Settled(e, t) if t <= now && e.mission.abroad() => self.glance(c, i, e),
                Post::Captive { by, until, .. } if until <= now || self.living(by).is_none() => {
                    let text = format!("{name} has been let go. The cook could not keep up.");
                    self.tell(me, NoticeKind::Good, text, None);
                    Post::Returning(now + 20 * SECOND)
                }
                post => post,
            };
            if let Some(a) = self.civs[c].life.cloak.agents.get_mut(i) {
                a.post = next;
            }
        }
    }

    /// Remembers foreign towns in sight, and forgets those that are gone.
    fn note_towns(&mut self, c: usize) {
        let me = CivId(c as u16);
        let halls = || self.buildings.iter().filter(|b| b.is_town() && b.done && b.owner != me);
        let new: Vec<u32> = halls()
            .filter(|b| self.can_see(me, b.center().tile()))
            .map(|b| b.id.0)
            .collect();
        let mut seen = std::mem::take(&mut self.civs[c].life.cloak.seen);
        seen.retain(|id| self.buildings.get(*id).is_some());
        seen.extend(new);
        self.civs[c].life.cloak.seen = seen;
    }

    /// Why nobody of ours has any business in this town, whatever the errand.
    fn barred(&self, me: CivId, town: BuildingId) -> Option<CommandError> {
        let Some(b) = self.buildings.get(town.0).filter(|b| b.is_town() && b.done) else {
            return Some(Er::Gone);
        };
        let Some(o) = self.living(b.owner) else {
            return Some(Er::Gone);
        };
        if b.owner == me {
            return Some(Er::Invalid);
        }
        let them = &self.civs[o];
        if them.controller == Controller::Steward {
            Some(Er::RulerAway)
        } else if them.protected_until > self.tick {
            Some(Er::Protected)
        } else if self.relation(me, b.owner) == Relation::Allied {
            Some(Er::Allies)
        } else {
            None
        }
    }

    /// Why a realm may not be harmed at the moment. `fresh` also counts what we did to them ourselves lately.
    fn harm_barred(&self, me: CivId, them: CivId, fresh: bool) -> Option<CommandError> {
        let now = self.tick;
        let mine = &self.civs[usize::from(me.0)];
        if mine.protected_until > now {
            return Some(Er::Sheltered);
        }
        let pact = self.pact(me, them);
        if pact.relation == Relation::NonAggression {
            return Some(Er::PactInForce);
        }
        let grudge = mine.life.cloak.grudges.get(&them.0).copied().filter(|_| fresh);
        let peace = self.civs[usize::from(them.0)].life.cloak.peace_until;
        let until = peace.max(pact.truce_until).max(grudge.unwrap_or(0));
        (until > now).then(|| Er::OnGuard((until - now).div_ceil(SECOND) as u32))
    }

    /// Why an agent who is already out should give up and come home.
    fn called_off(&self, c: usize, e: &Errand) -> Option<&'static str> {
        let me = CivId(c as u16);
        let owner = self.buildings.get(e.town.0).map(|b| b.owner);
        if !e.mission.abroad() {
            return (owner != Some(me)).then_some("There is nothing left to guard.");
        }
        if self.civs[c].controller == Controller::Steward {
            return Some("Stewards do not hold with that sort of thing.");
        }
        if owner != Some(e.owner) {
            return Some("The town is under new management.");
        }
        Some(match self.barred(me, e.town)? {
            Er::RulerAway => "Their ruler has gone away, and it would not be sporting.",
            Er::Allies => "One does not do that to an ally.",
            _ => "There is nothing to be done there.",
        })
    }

    /// Ticks it takes to get to a town. Agents know a captain, so the sea is no obstacle.
    fn journey(&self, c: usize, town: BuildingId) -> u64 {
        let home = self.capital(CivId(c as u16)).map(TilePos::center);
        let there = self.buildings.get(town.0).map(Building::center);
        let tiles = home.zip(there).map_or(40.0, |(a, b)| a.dist(b));
        ((8.0 + tiles * 0.4).min(60.0) * SECOND as f32) as u64
    }

    fn way_home(&self, c: usize, e: &Errand) -> Post {
        if !e.mission.abroad() {
            return Post::Home;
        }
        Post::Returning(self.tick + self.journey(c, e.town) / 2)
    }

    /// Whether an agent of this realm stands guard in a town, and whether one does anywhere.
    fn guards(&self, owner: CivId, town: BuildingId) -> (bool, bool) {
        let posts = || {
            let all = &self.civs[usize::from(owner.0)].life.cloak.agents;
            all.iter().filter_map(|a| match a.post {
                Post::Settled(e, _) if e.mission == Mission::Guard => Some(e.town),
                _ => None,
            })
        };
        (posts().any(|t| t == town), posts().next().is_some())
    }

    /// What makes errands in a town easier or harder than usual, in percent.
    fn circumstances(&self, me: CivId, b: &Building, towers: u32) -> Vec<(String, i8)> {
        let them = &self.civs[usize::from(b.owner.0)];
        let mut out: Vec<(String, i8)> = Vec::new();
        let mut add = |text: &str, v: i8| out.push((text.into(), v));
        match self.guards(b.owner, b.id) {
            (true, _) => add("One of their own stands guard there", -25),
            (_, true) => add("Their own agents are about", -10),
            _ => {}
        }
        if towers > 0 {
            add("Watchtowers beside the town", -5 * towers.min(2) as i8);
        }
        let main = |o: CivId| self.faiths.main(usize::from(o.0));
        if let (Some(ours), Some(theirs)) = (main(me), main(b.owner)) {
            if ours == theirs {
                add("You know the same songs", 6);
            } else if self.fervent(usize::from(b.owner.0)) {
                add("They do not know your songs, and say so", -6);
            }
        }
        if them.happiness < 40.0 {
            add("People there are glad to complain", 8);
        } else if them.happiness > 72.0 {
            add("People there have nothing to complain of", -5);
        }
        if self.pact(me, b.owner).trade {
            add("Your traders know the way in", 5);
        }
        if them.life.cloak.peace_until > self.tick {
            add("The town is still counting its spoons", -8);
        }
        out
    }

    fn odds(&self, mission: Mission, level: usize, guarded: bool, sum: i32) -> Odds {
        let good = mission.def().odds + sum as f32 / 100.0 + LEVEL_BONUS * (level as f32 - 1.0);
        let good = good.clamp(0.05, 0.95);
        let cell = (1.0 - good) * (CAUGHT + if guarded { CAUGHT_GUARDED } else { 0.0 });
        Odds { good, cell }
    }

    /// Watchtowers in service, for [`Self::towers_at`].
    fn towers(&self) -> Vec<(CivId, Pos)> {
        (self.buildings.iter())
            .filter(|b| b.kind == BuildingKind::Watchtower && b.operating())
            .map(|b| (b.owner, b.center()))
            .collect()
    }
    fn towers_at(towers: &[(CivId, Pos)], b: &Building) -> u32 {
        let near = |t: &&(CivId, Pos)| t.0 == b.owner && t.1.dist(b.center()) <= TOWER_REACH;
        towers.iter().filter(near).count() as u32
    }

    /// The chances of an agent of ours in the town they are sent to.
    fn chances(&self, c: usize, i: usize, e: &Errand) -> Option<Odds> {
        let b = self.buildings.get(e.town.0)?;
        let level = self.civs[c].life.cloak.agents[i].level();
        let towers = Self::towers_at(&self.towers(), b);
        let sum = (self.circumstances(CivId(c as u16), b, towers).iter())
            .map(|f| i32::from(f.1))
            .sum();
        let (guarded, _) = self.guards(b.owner, b.id);
        Some(self.odds(e.mission, level, guarded, sum))
    }

    fn arrive(&mut self, c: usize, i: usize, e: Errand) -> Post {
        let now = self.tick;
        if e.mission.def().secs > 0 {
            return Post::Working(e, now + u64::from(e.mission.def().secs) * SECOND);
        }
        if !e.mission.abroad() {
            return Post::Settled(e, u64::MAX);
        }
        let Some(odds) = self.chances(c, i, &e) else {
            return Post::Home;
        };
        if !self.rng.chance(odds.good) {
            return self.failed(c, i, &e, &odds);
        }
        let name = self.civs[c].life.cloak.agents[i].name();
        let text = format!(
            "{name} has taken a room in {} with a view of everything.",
            self.hall_name(e.town)
        );
        let at = self.buildings.get(e.town.0).map(|b| b.at);
        self.tell(CivId(c as u16), NoticeKind::Good, text, at);
        self.credit(c, i);
        Post::Settled(e, now + GLANCE)
    }

    /// Somebody who has been staying for weeks is looked at twice.
    fn glance(&mut self, c: usize, i: usize, e: Errand) -> Post {
        let Some(odds) = self.chances(c, i, &e) else {
            return Post::Home;
        };
        if self.rng.chance((1.0 - odds.good) * NOTICED) {
            return self.failed(c, i, &e, &odds);
        }
        Post::Settled(e, self.tick + GLANCE)
    }

    /// The moment of truth.
    fn attempt(&mut self, c: usize, i: usize, e: Errand) -> Post {
        let me = CivId(c as u16);
        let name = self.civs[c].life.cloak.agents[i].name();
        if e.mission.def().harmful && self.harm_barred(me, e.owner, false).is_some() {
            // Somebody else was faster, or there is a truce by now.
            let text = format!(
                "{name} found every door watched in {}, and left it.",
                self.hall_name(e.town)
            );
            self.tell(me, NoticeKind::Info, text, None);
            return self.way_home(c, &e);
        }
        let Some(odds) = self.chances(c, i, &e) else {
            return Post::Home;
        };
        if !self.rng.chance(odds.good) {
            return self.failed(c, i, &e, &odds);
        }
        let seen = self.rng.chance((1.0 - odds.good) * NOTICED);
        self.succeed(c, name, &e, seen);
        self.credit(c, i);
        self.way_home(c, &e)
    }

    /// An errand went well, and somebody learned something from it.
    fn credit(&mut self, c: usize, i: usize) {
        let cloak = &mut self.civs[c].life.cloak;
        cloak.done += 1;
        let a = &mut cloak.agents[i];
        let before = a.level();
        a.done += 1;
        if a.level() > before {
            let text = format!("{} has become better at this than is comfortable.", a.name());
            self.tell(CivId(c as u16), NoticeKind::Good, text, None);
        }
    }

    fn succeed(&mut self, c: usize, name: &str, e: &Errand, seen: bool) {
        let me = CivId(c as u16);
        let v = usize::from(e.owner.0);
        let place = self.hall_name(e.town);
        let at = self.buildings.get(e.town.0).map(|b| b.at);
        let day = self.tick + TICKS_PER_DAY;
        // What we are told, and what they are.
        let (mine, theirs) = match e.mission {
            Mission::Borrow => (self.borrow(c, v, name), None),
            Mission::Purse => {
                let most = 30.0 + 20.0 * self.civs[v].age.index() as f32;
                let gold = (self.civs[v].has(Resource::Gold) / 12.0).min(most).floor();
                self.civs[v].take(Resource::Gold, gold);
                self.civs[c].gain(Resource::Gold, gold);
                (
                    format!("{name} is back from {place} with a heavier coat: +{gold} gold."),
                    Some(format!(
                        "{gold} gold is missing from the treasury in {place}, and the cat flap is swinging."
                    )),
                )
            }
            Mission::Unrest if self.civs[v].happiness < 30.0 => (
                format!("{name} tried to spread a rumour in {place}, but people there had worse ones."),
                None,
            ),
            Mission::Unrest => {
                self.civs[v].set_temp(TempKind::Rumours, day);
                (
                    format!("By evening all of {place} knows it, and nobody knows from whom."),
                    Some(format!(
                        "A rumour about your hat is going round {place}: -5 happiness for a day."
                    )),
                )
            }
            Mission::Sabotage => self.loosen(e, v, name, &place, day),
            Mission::Watch | Mission::Guard => return,
        };
        self.tell(me, NoticeKind::Good, mine, at);
        let Some(theirs) = theirs else {
            if seen {
                self.expose(c, e, "was seen taking notes in");
            }
            return;
        };
        self.civs[v].life.cloak.peace_until = self.tick + u64::from(AGENT_PEACE_SECS) * SECOND;
        let who = if seen {
            format!("Somebody saw a face, and it belongs to {}.", self.civs[c].name)
        } else {
            "Nobody saw a thing. An agent of your own standing guard would help.".into()
        };
        self.tell(e.owner, NoticeKind::Warning, format!("{theirs} {who}"), at);
        if seen {
            self.expose(c, e, "was seen leaving");
        }
    }

    /// Knowledge towards something they know and we could learn.
    fn borrow(&mut self, c: usize, v: usize, name: &str) -> String {
        let useful = |t: &Tech| self.civs[v].knows(*t) && self.check_tech(c, *t).is_ok();
        let at_hand = self.civs[c].researching.filter(useful);
        let idea = at_hand.or_else(|| {
            // Whatever is furthest from being understood has the most to copy.
            (Tech::ALL.iter().copied().filter(useful)).max_by(|a, b| {
                let left = |t: &Tech| t.def().cost - self.civs[c].tech_points[t.index()];
                left(a).total_cmp(&left(b))
            })
        });
        let Some(t) = idea else {
            self.add_knowledge(c, 15.0);
            return format!("{name} sat through every lecture. They know nothing that you do not: +15 knowledge.");
        };
        let most = 40.0 + 35.0 * self.civs[c].age.index() as f32;
        let have = self.civs[c].tech_points[t.index()];
        let gain = (t.def().cost * 0.3)
            .min(most)
            .min((t.def().cost - have).max(0.0))
            .round();
        self.civs[c].tech_points[t.index()] += gain;
        format!(
            "{name} comes home with ink up to the elbows: +{gain} knowledge towards {}.",
            t.name()
        )
    }

    fn loosen(&mut self, e: &Errand, v: usize, name: &str, place: &str, day: u64) -> (String, Option<String>) {
        let shops: Vec<usize> = (0..self.buildings.len())
            .filter(|i| {
                let b = &self.buildings[*i];
                b.owner == e.owner && b.town == e.town && b.done && b.def().category == BuildCategory::Industry
            })
            .collect();
        if shops.is_empty() {
            return (
                format!("{name} looked all over {place} for a machine, and found a mangle."),
                None,
            );
        }
        let b = &mut self.buildings[shops[self.rng.below(shops.len())]];
        b.hp = (b.hp - 0.35).max(b.hp.min(0.3));
        b.progress = 0.0;
        let shop = b.kind.name().to_lowercase();
        self.civs[v].set_temp(TempKind::LooseCogs, day);
        (
            format!("{name} has a pin in one pocket. The {shop} in {place} has stopped, rather suddenly."),
            Some(format!(
                "A pin is missing from the {shop} in {place}. Mend it; your workshops make 12% less for a day."
            )),
        )
    }

    fn failed(&mut self, c: usize, i: usize, e: &Errand, odds: &Odds) -> Post {
        let me = CivId(c as u16);
        let place = self.hall_name(e.town);
        let at = self.buildings.get(e.town.0).map(|b| b.at);
        let a = &self.civs[c].life.cloak.agents[i];
        let (name, level) = (a.name(), a.level() as u32);
        // `cell` counts all errands, and this one has gone wrong already.
        if self.rng.chance(odds.cell / (1.0 - odds.good).max(0.01)) {
            let ransom = 40 + 20 * level + 20 * self.civs[c].age.index() as u32;
            let realm = self.civs[c].name.clone();
            let them = self.civs[usize::from(e.owner.0)].name.clone();
            let text = format!(
                "{name} has been caught in {place}. {them} asks {ransom} gold, or will let go once the novelty wears off."
            );
            self.tell(me, NoticeKind::Warning, text, at);
            let text =
                format!("{name}, an agent of {realm}, was found behind a curtain in {place}, and is in your cells.");
            self.tell(e.owner, NoticeKind::Warning, text, at);
            self.chronicle(
                Some(e.owner),
                ChronicleKind::Agent,
                format!("An agent of {realm} was caught in {place}."),
            );
            self.expose(c, e, "");
            return Post::Captive {
                by: e.owner,
                ransom,
                until: self.tick + CELL,
            };
        }
        let text = format!("It did not work out in {place}. {name} left by a window that was thought to be a door.");
        self.tell(me, NoticeKind::Info, text, at);
        if self.rng.chance(0.5) {
            self.expose(c, e, "was chased out of");
        } else {
            let text = format!("The guards in {place} chased a stranger over three roofs, and lost.");
            self.nag(e.owner, Nag::Stranger, 90, NoticeKind::Info, text, at);
        }
        self.way_home(c, e)
    }

    /// The victim knows who it was. Word gets around, too. `how` is empty when they have been told already.
    fn expose(&mut self, c: usize, e: &Errand, how: &str) {
        let me = CivId(c as u16);
        let harmful = e.mission.def().harmful;
        self.shift_opinion(e.owner, me, if harmful { -18.0 } else { -8.0 });
        if harmful {
            for o in 0..self.civs.len() {
                let other = CivId(o as u16);
                if other != me && other != e.owner && !self.civs[o].fallen && self.civs[o].met.contains(&me.0) {
                    self.shift_opinion(other, me, -2.0);
                }
            }
        }
        if how.is_empty() {
            return;
        }
        let place = self.hall_name(e.town);
        let at = self.buildings.get(e.town.0).map(|b| b.at);
        let theirs = format!("An agent of {} {how} {place}.", self.civs[c].name);
        if harmful {
            self.tell(e.owner, NoticeKind::Warning, theirs, at);
        } else {
            self.nag(e.owner, Nag::Stranger, 90, NoticeKind::Warning, theirs, at);
        }
        let them = self.civs[usize::from(e.owner.0)].name.clone();
        self.tell(me, NoticeKind::Info, format!("{them} knows that it was you."), None);
    }

    /// Where agents of a realm keep watch.
    pub(crate) fn watched(&self, c: usize) -> Vec<(Pos, f32)> {
        (self.civs[c].life.cloak.agents.iter())
            .filter_map(|a| match a.post {
                Post::Settled(e, _) if e.mission == Mission::Watch => self.buildings.get(e.town.0),
                _ => None,
            })
            .map(|b| (b.center(), WINDOW))
            .collect()
    }

    // Orders

    fn agent_fee(&self, c: usize) -> f32 {
        AGENT_FEE * (self.civs[c].age.index() + 1) as f32
    }
    fn agents_most(&self, c: usize) -> usize {
        match self.civs[c].age {
            a if a < AGENT_AGE => 0,
            a => (a.index() + 1).min(AGENTS_MOST),
        }
    }
    /// What stands in the way of taking on another agent, the fee aside.
    fn may_hire(&self, c: usize) -> Result<(), CommandError> {
        if self.civs[c].age < AGENT_AGE {
            return Err(Er::NeedsAge(AGENT_AGE));
        }
        let me = CivId(c as u16);
        let tavern = |b: &Building| b.owner == me && b.kind == BuildingKind::Tavern && b.operating();
        if !self.buildings.iter().any(tavern) {
            return Err(Er::NeedsBuilding(BuildingKind::Tavern));
        }
        if self.civs[c].life.cloak.agents.len() >= self.agents_most(c) {
            return Err(Er::LimitReached);
        }
        Ok(())
    }

    pub(crate) fn hire_agent(&mut self, c: usize) -> Result<(), CommandError> {
        self.may_hire(c)?;
        let fee = self.agent_fee(c);
        self.civs[c].pay(&[(Resource::Gold, fee)])?;
        let taken =
            |f: &dyn Fn(&Agent) -> u8, n: u8| (self.civs.iter().flat_map(|v| &v.life.cloak.agents)).any(|a| f(a) == n);
        let ours = |n: u8| self.civs[c].life.cloak.agents.iter().any(|a| a.face == n);
        let names = AGENT_NAMES.len();
        let (first, face) = (self.rng.below(names), self.rng.below(usize::from(AGENT_FACES)));
        // In a world full of agents, two may well claim to be the same person.
        let name = (0..names)
            .map(|k| ((first + k) % names) as u8)
            .find(|n| !taken(&|a| a.name, *n))
            .unwrap_or(first as u8);
        let faces = usize::from(AGENT_FACES);
        let face = (0..faces)
            .map(|k| ((face + k) % faces) as u8)
            .find(|n| !ours(*n))
            .unwrap_or(face as u8);
        let agent = Agent {
            id: self.new_id(),
            name,
            face,
            quirk: self.rng.below(AGENT_QUIRKS.len()) as u8,
            done: 0,
            post: Post::Learning(self.tick + u64::from(AGENT_SECS) * SECOND),
        };
        self.civs[c].life.cloak.agents.push(agent);
        Ok(())
    }

    fn agent(&self, c: usize, id: u32) -> Result<(usize, Post), CommandError> {
        let all = &self.civs[c].life.cloak.agents;
        let i = all.iter().position(|a| a.id == id).ok_or(Er::Gone)?;
        Ok((i, all[i].post))
    }

    pub(crate) fn send_agent(
        &mut self,
        c: usize,
        id: u32,
        town: BuildingId,
        mission: Mission,
    ) -> Result<(), CommandError> {
        let me = CivId(c as u16);
        let (i, post) = self.agent(c, id)?;
        // Whoever stands guard at home can leave at once.
        let guarding = matches!(post, Post::Settled(e, _) if !e.mission.abroad());
        if post != Post::Home && !guarding {
            return Err(Er::AgentBusy);
        }
        let now = self.tick;
        let b = self.buildings.get(town.0).ok_or(Er::Gone)?;
        let errand = Errand {
            mission,
            town,
            owner: b.owner,
        };
        if !mission.abroad() {
            if b.owner != me {
                return Err(Er::NotYours);
            }
            if !b.is_town() || !b.done {
                return Err(Er::Invalid);
            }
            self.civs[c].life.cloak.agents[i].post = Post::Settled(errand, u64::MAX);
            return Ok(());
        }
        if !self.civs[c].life.cloak.seen.contains(&town.0) || !self.civs[c].met.contains(&errand.owner.0) {
            return Err(Er::UnseenTown);
        }
        if let Some(why) = self.barred(me, town) {
            return Err(why);
        }
        if mission.def().harmful
            && let Some(why) = self.harm_barred(me, errand.owner, true)
        {
            return Err(why);
        }
        self.civs[c].pay(&[(Resource::Gold, mission.def().cost)])?;
        let there = now + self.journey(c, town);
        let cloak = &mut self.civs[c].life.cloak;
        cloak.agents[i].post = Post::Away(errand, there);
        if mission.def().harmful {
            cloak.grudges.retain(|_, t| *t > now);
            let until = now + u64::from(AGENT_GRUDGE_SECS) * SECOND;
            cloak.grudges.insert(errand.owner.0, until);
        }
        Ok(())
    }

    pub(crate) fn recall_agent(&mut self, c: usize, id: u32) -> Result<(), CommandError> {
        let (i, post) = self.agent(c, id)?;
        let next = match post {
            Post::Away(e, _) | Post::Working(e, _) | Post::Settled(e, _) => self.way_home(c, &e),
            _ => return Err(Er::NotNow),
        };
        self.civs[c].life.cloak.agents[i].post = next;
        Ok(())
    }

    pub(crate) fn ransom_agent(&mut self, c: usize, id: u32) -> Result<(), CommandError> {
        let (i, post) = self.agent(c, id)?;
        let Post::Captive { by, ransom, .. } = post else {
            return Err(Er::NotNow);
        };
        let gold = ransom as f32;
        self.civs[c].pay(&[(Resource::Gold, gold)])?;
        self.civs[usize::from(by.0)].gain(Resource::Gold, gold);
        let a = &mut self.civs[c].life.cloak.agents[i];
        a.post = Post::Returning(self.tick + 20 * SECOND);
        let (name, realm) = (a.name(), self.civs[c].name.clone());
        let text = format!("{realm} has paid {ransom} gold for {name}, who shook hands with all the guards.");
        self.tell(by, NoticeKind::Good, text, None);
        Ok(())
    }

    pub(crate) fn free_captive(&mut self, c: usize, id: u32) -> Result<(), CommandError> {
        let me = CivId(c as u16);
        let held = |a: &Agent| a.id == id && matches!(a.post, Post::Captive { by, .. } if by == me);
        let (o, i) = (self.civs.iter().enumerate())
            .find_map(|(o, v)| v.life.cloak.agents.iter().position(held).map(|i| (o, i)))
            .ok_or(Er::Gone)?;
        let a = &mut self.civs[o].life.cloak.agents[i];
        a.post = Post::Returning(self.tick + 20 * SECOND);
        let name = a.name();
        let from = CivId(o as u16);
        self.shift_opinion(from, me, 12.0);
        let realm = self.civs[c].name.clone();
        let text = format!("{realm} has let {name} go, with a packed lunch and no hard feelings.");
        self.tell(from, NoticeKind::Good, text, None);
        Ok(())
    }

    // Views

    pub(crate) fn agents_view(&self, c: usize) -> AgentsView {
        let me = CivId(c as u16);
        let cloak = &self.civs[c].life.cloak;
        let left = |until: u64| match until {
            u64::MAX => 0,
            t => t.saturating_sub(self.tick).min(u64::from(u32::MAX)) as u32,
        };
        let agents = (cloak.agents.iter())
            .map(|a| {
                let (state, until, errand) = match a.post {
                    Post::Learning(t) => (AgentState::Learning, t, None),
                    Post::Home => (AgentState::Home, 0, None),
                    Post::Away(e, t) => (AgentState::Away, t, Some(e)),
                    Post::Working(e, t) => (AgentState::Working, t, Some(e)),
                    Post::Settled(e, _) => (AgentState::Settled, 0, Some(e)),
                    Post::Returning(t) => (AgentState::Returning, t, None),
                    Post::Captive { by, ransom, until } => (AgentState::Captive { by, ransom }, until, None),
                };
                let level = a.level();
                AgentView {
                    id: a.id,
                    name: a.name().into(),
                    face: a.face,
                    quirk: AGENT_QUIRKS[usize::from(a.quirk) % AGENT_QUIRKS.len()].into(),
                    level: level as u8,
                    done: a.done,
                    lessons: AGENT_LESSONS.get(level - 1).map_or(0, |n| n - a.done),
                    state,
                    ticks_left: left(until),
                    mission: errand.map(|e| e.mission),
                    town: errand.map(|e| e.town),
                    place: errand.map(|e| self.hall_name(e.town)).unwrap_or_default(),
                }
            })
            .collect();
        let captives = (self.civs.iter().filter(|v| !v.fallen))
            .flat_map(|v| v.life.cloak.agents.iter().map(move |a| (v.id, a)))
            .filter_map(|(from, a)| match a.post {
                Post::Captive { by, ransom, until } if by == me => Some(CaptiveView {
                    agent: a.id,
                    name: a.name().into(),
                    face: a.face,
                    from,
                    ransom,
                    ticks_left: left(until),
                }),
                _ => None,
            })
            .collect();
        AgentsView {
            agents,
            captives,
            targets: self.targets(c),
            most: self.agents_most(c) as u8,
            fee: self.agent_fee(c) as u32,
            refusal: self.may_hire(c).err(),
            peace: left(cloak.peace_until),
        }
    }

    /// Foreign towns we know, with our chances there. Of no interest to anyone without agents.
    fn targets(&self, c: usize) -> Vec<TargetView> {
        let me = CivId(c as u16);
        let cloak = &self.civs[c].life.cloak;
        if cloak.agents.is_empty() {
            return Vec::new();
        }
        let towers = self.towers();
        let mut out: Vec<TargetView> = (cloak.seen.iter())
            .filter_map(|id| self.buildings.get(*id))
            .filter(|b| b.owner != me && b.is_town() && b.done && self.civs[c].met.contains(&b.owner.0))
            .map(|b| {
                let factors = self.circumstances(me, b, Self::towers_at(&towers, b));
                let sum = factors.iter().map(|f| i32::from(f.1)).sum();
                let (guarded, _) = self.guards(b.owner, b.id);
                let table = |pick: fn(&Odds) -> f32| -> Vec<[u8; AGENT_LEVELS]> {
                    (Mission::ALL.iter().filter(|m| m.abroad()))
                        .map(|m| {
                            std::array::from_fn(|l| (pick(&self.odds(*m, l + 1, guarded, sum)) * 100.0).round() as u8)
                        })
                        .collect()
                };
                TargetView {
                    town: b.id,
                    name: b.name.clone().unwrap_or_default(),
                    owner: b.owner,
                    odds: table(|o| o.good),
                    risk: table(|o| o.cell),
                    factors,
                    refusal: self.barred(me, b.id),
                    harm_refusal: self.harm_barred(me, b.owner, true),
                }
            })
            .collect();
        // Doors that are open come first.
        out.sort_by_key(|t| (t.refusal.is_some(), t.owner, t.town));
        out
    }
}
