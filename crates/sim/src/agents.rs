//! Agents: a few named people who run errands in other realms, and what happens when somebody notices.
//!
//! Nobody can be ruined this way. Realms under protection, realms whose ruler is away and allies are left alone; after
//! any harm the victim has a while of peace from everyone, and always learns that something happened. Agents who arrive
//! in that time wait for it to end, and those with a real quarrel go first: friends cannot shield a realm by robbing it.

use crate::folk::{Office, Volunteer};
use crate::mods::TempKind;
use crate::*;
use CommandError as Er;
use hm_words::{known, mark, say};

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
/// How long a gift is remembered when it comes to who may do harm first.
const FAVOUR: u64 = 30 * MINUTE;

fn left(until: u64, now: u64) -> u32 {
    until.saturating_sub(now).min(u64::from(u32::MAX)) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Errand {
    pub mission: Mission,
    pub town: BuildingId,
    /// Whose town it was when the agent set out.
    pub owner: CivId,
    /// Has been counted among those that went well.
    pub credited: bool,
}

/// Where an agent is. Numbers are the ticks at which that ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Post {
    Learning(u64),
    Home,
    Away(Errand, u64),
    Working(Errand, u64),
    /// Since then, for the victim's peace to end and for those who go first.
    Waiting(Errand, u64),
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
    /// One of our own people. The whole street knows, and says nothing.
    pub own: Option<Volunteer>,
}

impl Agent {
    pub fn name(&self) -> String {
        match &self.own {
            Some(o) => o.name.clone(),
            None => AGENT_NAMES[usize::from(self.name) % AGENT_NAMES.len()].into(),
        }
    }
    fn shown_face(&self) -> u8 {
        self.own.as_ref().map_or(self.face, |o| o.face)
    }
    /// 1..=3
    pub fn level(&self) -> usize {
        1 + AGENT_LESSONS.iter().filter(|n| self.done >= **n).count()
    }
}

/// A foreign town as last seen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Seen {
    pub name: String,
    pub owner: CivId,
    pub at: Pos,
    pub towers: u32,
}

/// Everything discreet about a realm.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Cloak {
    pub agents: Vec<Agent>,
    /// Town halls of other realms seen so far, as they were then.
    pub seen: BTreeMap<u32, Seen>,
    /// Until when we may not try to harm a realm again.
    pub grudges: BTreeMap<u16, u64>,
    /// Until when nobody may harm us.
    pub peace_until: u64,
    /// When each realm last did us harm, and until when we count others as friends for what they gave us.
    pub harmed_by: BTreeMap<u16, u64>,
    pub favours: BTreeMap<u16, u64>,
    /// Errands abroad that went well, for the books.
    pub done: u32,
}

impl Cloak {
    /// Every realm mentioned here.
    pub fn owners(&self) -> impl Iterator<Item = CivId> + '_ {
        (self.agents.iter()).filter_map(|a| match a.post {
            Post::Away(e, _) | Post::Working(e, _) | Post::Waiting(e, _) | Post::Settled(e, _) => Some(e.owner),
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
                    let text = say!("{name} is ready for work, and was never here.", name);
                    self.tell(me, NoticeKind::Good, text, None);
                    Post::Home
                }
                Post::Returning(t) if t <= now => Post::Home,
                Post::Away(e, _) | Post::Working(e, _) | Post::Waiting(e, _) | Post::Settled(e, _)
                    if self.called_off(c, &e).is_some() =>
                {
                    let why = self.called_off(c, &e).unwrap_or_default();
                    self.tell(
                        me,
                        NoticeKind::Info,
                        say!("{name} is on the way home. {why}", name, why = known(why, &[])),
                        None,
                    );
                    self.way_home(c, &e)
                }
                Post::Away(e, t) if t <= now => self.arrive(c, i, e),
                Post::Working(e, t) if t <= now => self.attempt(c, i, e, now),
                Post::Waiting(e, since) => self.attempt(c, i, e, since),
                Post::Settled(e, t) if t <= now && e.mission.abroad() => self.glance(c, i, e),
                Post::Captive { by, until, .. } if until <= now || self.living(by).is_none() => {
                    let text = say!("{name} has been let go. The cook could not keep up.", name);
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
        let towers = self.towers();
        let new: Vec<(u32, Seen)> = (self.buildings.iter())
            .filter(|b| b.is_town() && b.done && b.owner != me && self.eyes_on(c, b))
            .map(|b| (b.id.0, self.look_at(c, b, &towers)))
            .collect();
        let mut seen = std::mem::take(&mut self.civs[c].life.cloak.seen);
        // Nobody hears of a hall that is gone until somebody looks.
        seen.retain(|id, s| self.buildings.get(*id).is_some() || !self.can_see(me, s.at.tile()));
        seen.extend(new);
        self.civs[c].life.cloak.seen = seen;
    }

    /// Whether we know what goes on in a foreign town right now.
    fn eyes_on(&self, c: usize, b: &Building) -> bool {
        self.inside(c, b.id) || self.can_see(CivId(c as u16), b.center().tile())
    }
    /// Whether an agent of ours is in this town.
    fn inside(&self, c: usize, town: BuildingId) -> bool {
        (self.civs[c].life.cloak.agents.iter()).any(
            |a| matches!(a.post, Post::Working(e, _) | Post::Waiting(e, _) | Post::Settled(e, _) if e.town == town),
        )
    }
    pub(crate) fn look_at(&self, c: usize, b: &Building, towers: &[(CivId, Pos)]) -> Seen {
        let (me, inside) = (CivId(c as u16), self.inside(c, b.id));
        let seen: Vec<(CivId, Pos)> = (towers.iter().copied())
            .filter(|t| inside || self.can_see(me, t.1.tile()))
            .collect();
        Seen {
            name: b.name.clone().unwrap_or_default(),
            owner: b.owner,
            at: b.center(),
            towers: Self::towers_at(&seen, b),
        }
    }

    /// Why nobody of ours has any business in this town, whatever the errand.
    fn barred(&self, me: CivId, town: BuildingId) -> Option<CommandError> {
        let Some(b) = self.buildings.get(town.0).filter(|b| b.is_town() && b.done) else {
            return Some(Er::Gone);
        };
        if b.owner == me {
            return Some(Er::Invalid);
        }
        self.shut_out(me, b.owner)
    }

    /// The same for a whole realm.
    fn shut_out(&self, me: CivId, owner: CivId) -> Option<CommandError> {
        let Some(o) = self.living(owner) else {
            return Some(Er::Gone);
        };
        let them = &self.civs[o];
        if them.controller == Controller::Steward {
            Some(Er::RulerAway)
        } else if them.protected_until > self.tick {
            Some(Er::Protected)
        } else if self.relation(me, owner) == Relation::Allied {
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
        let until = pact.truce_until.max(grudge.unwrap_or(0));
        (until > now).then(|| Er::OnGuard((until - now).div_ceil(SECOND) as u32))
    }

    /// Whoever gave us more than they got is a friend for a while.
    pub(crate) fn owe_favour(&mut self, me: CivId, giver: CivId) {
        let until = self.tick + FAVOUR;
        let favours = &mut self.civs[usize::from(me.0)].life.cloak.favours;
        favours.insert(giver.0, until);
    }

    /// Place in the line of those who mean a realm harm; lowest first. There is only one turn in every spell of peace, so
    /// it goes to those with a quarrel and not to friends, who might only be there to use it up. Among equals it goes to
    /// whoever has waited longest for another turn.
    fn place_in_line(&self, c: usize, id: u32, victim: CivId, since: u64) -> (u8, u64, u64, u32) {
        let me = CivId(c as u16);
        let cloak = &self.civs[usize::from(victim.0)].life.cloak;
        let pact = self.pact(me, victim);
        let friend = pact.trade || cloak.favours.get(&me.0).is_some_and(|t| *t > self.tick);
        let class = if pact.relation == Relation::War {
            0
        } else if friend {
            2
        } else if self.opinion(victim, me) < -10.0 {
            0
        } else {
            1
        };
        (class, cloak.harmed_by.get(&me.0).copied().unwrap_or(0), since, id)
    }

    /// Whether an agent in place may act now. The victim's peace comes first, then those further ahead in line.
    fn my_turn(&self, c: usize, id: u32, victim: CivId, since: u64) -> bool {
        if self.civs[usize::from(victim.0)].life.cloak.peace_until > self.tick {
            return false;
        }
        let mine = self.place_in_line(c, id, victim, since);
        let others = (self.civs.iter().enumerate()).flat_map(|(o, v)| v.life.cloak.agents.iter().map(move |a| (o, a)));
        !others.into_iter().any(|(o, a)| match a.post {
            // Those who will not go through with it hold nobody up.
            Post::Waiting(e, t) if e.owner == victim && a.id != id => {
                self.called_off(o, &e).is_none()
                    && self.harm_barred(CivId(o as u16), victim, false).is_none()
                    && self.place_in_line(o, a.id, victim, t) < mine
            }
            _ => false,
        })
    }

    /// Why an agent who is already out should give up and come home.
    fn called_off(&self, c: usize, e: &Errand) -> Option<&'static str> {
        let me = CivId(c as u16);
        let owner = self.buildings.get(e.town.0).map(|b| b.owner);
        if !e.mission.abroad() {
            return (owner != Some(me)).then_some(mark!("There is nothing left to guard."));
        }
        if self.civs[c].controller == Controller::Steward {
            return Some(mark!("Stewards do not hold with that sort of thing."));
        }
        if owner != Some(e.owner) {
            return Some(mark!("The town is under new management."));
        }
        Some(match self.barred(me, e.town)? {
            Er::RulerAway => mark!("Their ruler has gone away, and it would not be sporting."),
            Er::Allies => mark!("One does not do that to an ally."),
            _ => mark!("There is nothing to be done there."),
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

    /// What makes errands in a town easier or harder than usual, in percent. Without `eyes` on it, only what can be known
    /// from afar.
    fn circumstances(
        &self,
        me: CivId,
        (owner, town): (CivId, BuildingId),
        towers: u32,
        eyes: bool,
    ) -> Vec<(String, i8)> {
        let them = &self.civs[usize::from(owner.0)];
        let mut out: Vec<(String, i8)> = Vec::new();
        let mut add = |text: &str, v: i8| out.push((known(text, &[]), v));
        match self.guards(owner, town) {
            _ if !eyes => {}
            (true, _) => add(mark!("One of their own stands guard there"), -25),
            (_, true) => add(mark!("Their own agents are about"), -10),
            _ => {}
        }
        if towers > 0 {
            add(mark!("Watchtowers beside the town"), -5 * towers.min(2) as i8);
        }
        let main = |o: CivId| self.faiths.main(usize::from(o.0));
        if let (Some(ours), Some(theirs)) = (main(me), main(owner)) {
            if ours == theirs {
                add(mark!("You know the same songs"), 6);
            } else if self.fervent(usize::from(owner.0)) {
                add(mark!("They do not know your songs, and say so"), -6);
            }
        }
        if !eyes {
        } else if them.happiness < 40.0 {
            add(mark!("People there are glad to complain"), 8);
        } else if them.happiness > 72.0 {
            add(mark!("People there have nothing to complain of"), -5);
        }
        if self.pact(me, owner).trade {
            add(mark!("Your traders know the way in"), 5);
        }
        if eyes && them.life.cloak.peace_until > self.tick {
            add(mark!("The town is still counting its spoons"), -8);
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
    pub(crate) fn towers(&self) -> Vec<(CivId, Pos)> {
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
        let sum = (self
            .circumstances(CivId(c as u16), (b.owner, b.id), towers, true)
            .iter())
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
        let text = say!(
            "{name} has taken a room in {town} with a view of everything.",
            name,
            town = self.hall_name(e.town)
        );
        let at = self.buildings.get(e.town.0).map(|b| b.at);
        self.tell(CivId(c as u16), NoticeKind::Good, text, at);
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
        // Taking a room is no achievement. Keeping it is, once.
        if !e.credited {
            self.credit(c, i);
        }
        Post::Settled(Errand { credited: true, ..e }, self.tick + GLANCE)
    }

    /// The moment of truth, or another moment of waiting for it.
    fn attempt(&mut self, c: usize, i: usize, e: Errand, since: u64) -> Post {
        let me = CivId(c as u16);
        let name = self.civs[c].life.cloak.agents[i].name();
        if e.mission.def().harmful && self.harm_barred(me, e.owner, false).is_some() {
            // There is a truce by now.
            let text = say!(
                "{name} found every door watched in {town}, and left it.",
                name,
                town = self.hall_name(e.town)
            );
            self.tell(me, NoticeKind::Info, text, None);
            return self.way_home(c, &e);
        }
        if e.mission.def().harmful && !self.my_turn(c, self.civs[c].life.cloak.agents[i].id, e.owner, since) {
            if since == self.tick {
                let text = say!(
                    "Every door is watched in {town} after the last visitor. {name} takes a room, and waits for a turn.",
                    name,
                    town = self.hall_name(e.town)
                );
                self.tell(me, NoticeKind::Info, text, None);
            }
            return Post::Waiting(e, since);
        }
        let Some(odds) = self.chances(c, i, &e) else {
            return Post::Home;
        };
        if !self.rng.chance(odds.good) {
            return self.failed(c, i, &e, &odds);
        }
        let seen = self.rng.chance((1.0 - odds.good) * NOTICED);
        self.succeed(c, &name, &e, seen);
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
            let text = say!("{name} has become better at this than is comfortable.", name = a.name());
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
                if gold < 1.0 {
                    let text = say!(
                        "{name} found the treasury in {place}, and a moth in it. Nothing was taken.",
                        name,
                        place
                    );
                    self.tell(me, NoticeKind::Info, text, at);
                    return;
                }
                self.civs[v].take(Resource::Gold, gold);
                self.civs[c].gain(Resource::Gold, gold);
                (
                    say!(
                        "{name} is back from {place} with a heavier coat: +{gold} gold.",
                        name,
                        place,
                        gold
                    ),
                    Some(say!(
                        "{gold} gold is missing from the treasury in {place}, and the cat flap is swinging.",
                        gold,
                        place
                    )),
                )
            }
            Mission::Unrest if self.civs[v].happiness < 30.0 => (
                say!(
                    "{name} tried to spread a rumour in {place}, but people there had worse ones.",
                    name,
                    place
                ),
                None,
            ),
            Mission::Unrest => {
                self.civs[v].set_temp(TempKind::Rumours, day);
                (
                    say!("By evening all of {place} knows it, and nobody knows from whom.", place),
                    Some(say!(
                        "A rumour about your hat is going round {place}: -5 happiness for a day.",
                        place
                    )),
                )
            }
            Mission::Sabotage => self.loosen(e, v, name, &place, day),
            Mission::Watch | Mission::Guard => return,
        };
        self.tell(me, NoticeKind::Good, mine, at);
        let Some(theirs) = theirs else {
            if seen {
                self.expose(c, e, Some(Caught::Reading));
            }
            return;
        };
        let cloak = &mut self.civs[v].life.cloak;
        cloak.peace_until = self.tick + u64::from(AGENT_PEACE_SECS) * SECOND;
        cloak.harmed_by.insert(me.0, self.tick);
        let who = if seen {
            say!(
                "Somebody saw a face, and it belongs to {realm}.",
                realm = self.civs[c].name
            )
        } else {
            say!("Nobody saw a thing. An agent of your own standing guard would help.")
        };
        self.tell(
            e.owner,
            NoticeKind::Warning,
            say!("{news} {who}", news = theirs, who),
            at,
        );
        if seen {
            self.expose(c, e, Some(Caught::Leaving));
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
            return say!(
                "{name} sat through every lecture. They know nothing that you do not: +15 knowledge.",
                name
            );
        };
        let most = 40.0 + 35.0 * self.civs[c].age.index() as f32;
        let have = self.civs[c].tech_points[t.index()];
        let gain = (t.def().cost * 0.3)
            .min(most)
            .min((t.def().cost - have).max(0.0))
            .round();
        self.civs[c].tech_points[t.index()] += gain;
        say!(
            "{name} comes home with ink up to the elbows: +{gain} knowledge towards a discovery, {technology}.",
            name,
            gain,
            technology = t.word()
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
                say!(
                    "{name} looked all over {place} for a machine, and found a mangle.",
                    name,
                    place
                ),
                None,
            );
        }
        let b = &mut self.buildings[shops[self.rng.below(shops.len())]];
        b.hp = (b.hp - 0.35).max(b.hp.min(0.3));
        b.progress = 0.0;
        let shop = b.kind.word();
        self.civs[v].set_temp(TempKind::LooseCogs, day);
        (
            say!(
                "{name} has a pin in one pocket. Something in {place} has stopped, rather suddenly: {building}.",
                name,
                place,
                building = shop
            ),
            Some(say!(
                "A pin is missing from a building in {place}: {building}. Mend it; your workshops make 12% less for a day.",
                place,
                building = shop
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
            let text = say!(
                "{name} has been caught in {place}. {realm} asks {ransom} gold, or will let go once the novelty wears off.",
                name,
                place,
                realm = them,
                ransom
            );
            self.tell(me, NoticeKind::Warning, text, at);
            let text = say!(
                "{name}, an agent of {realm}, was found behind a curtain in {place}, and is in your cells.",
                name,
                realm,
                place
            );
            self.tell(e.owner, NoticeKind::Warning, text, at);
            self.chronicle(
                Some(e.owner),
                ChronicleKind::Agent,
                say!("An agent of {realm} was caught in {place}.", realm, place),
            );
            self.expose(c, e, None);
            return Post::Captive {
                by: e.owner,
                ransom,
                until: self.tick + CELL,
            };
        }
        let text = say!(
            "It did not work out in {place}. {name} left by a window that was thought to be a door.",
            place,
            name
        );
        self.tell(me, NoticeKind::Info, text, at);
        if self.rng.chance(0.5) {
            self.expose(c, e, Some(Caught::Chased));
        } else {
            let text = say!(
                "The guards in {place} chased a stranger over three roofs, and lost.",
                place
            );
            self.nag(e.owner, Nag::Stranger, 90, NoticeKind::Info, text, at);
        }
        self.way_home(c, e)
    }

    /// The victim knows who it was. Word gets around, too. `how` is nothing when they have been told already.
    fn expose(&mut self, c: usize, e: &Errand, how: Option<Caught>) {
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
        let Some(how) = how else { return };
        let place = self.hall_name(e.town);
        let at = self.buildings.get(e.town.0).map(|b| b.at);
        let theirs = {
            let realm = &self.civs[c].name;
            match how {
                Caught::Reading => say!("An agent of {realm} was seen taking notes in {place}.", realm, place),
                Caught::Leaving => say!("An agent of {realm} was seen leaving {place}.", realm, place),
                Caught::Chased => say!("An agent of {realm} was chased out of {place}.", realm, place),
            }
        };
        if harmful {
            self.tell(e.owner, NoticeKind::Warning, theirs, at);
        } else {
            self.nag(e.owner, Nag::Stranger, 90, NoticeKind::Warning, theirs, at);
        }
        let them = self.civs[usize::from(e.owner.0)].name.clone();
        self.tell(
            me,
            NoticeKind::Info,
            say!("{realm} knows that it was you.", realm = them),
            None,
        );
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
        let own = self.folk_volunteer(c, 0.3);
        if let Some(o) = &own {
            self.folk_office(c, o.id, Office::Agent);
        }
        let agent = Agent {
            id: self.new_id(),
            name,
            face,
            quirk: self.rng.below(AGENT_QUIRKS.len()) as u8,
            done: 0,
            post: Post::Learning(self.tick + u64::from(AGENT_SECS) * SECOND),
            own,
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
        let Some(b) = self.buildings.get(town.0) else {
            // They ask around, and nobody there remembers it.
            self.civs[c].life.cloak.seen.remove(&town.0);
            return Err(Er::Gone);
        };
        let errand = Errand {
            mission,
            town,
            owner: b.owner,
            credited: false,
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
        if !self.civs[c].life.cloak.seen.contains_key(&town.0) || !self.civs[c].met.contains(&errand.owner.0) {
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
            Post::Away(e, _) | Post::Working(e, _) | Post::Waiting(e, _) | Post::Settled(e, _) => self.way_home(c, &e),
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
        let text = say!(
            "{realm} has paid {ransom} gold for {name}, who shook hands with all the guards.",
            realm,
            ransom,
            name
        );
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
        let text = say!(
            "{realm} has let {name} go, with a packed lunch and no hard feelings.",
            realm,
            name
        );
        self.tell(from, NoticeKind::Good, text, None);
        Ok(())
    }

    // Views

    pub(crate) fn agents_view(&self, c: usize) -> AgentsView {
        let me = CivId(c as u16);
        let cloak = &self.civs[c].life.cloak;
        let clock = |until: u64| match until {
            u64::MAX => 0,
            t => left(t, self.tick),
        };
        let agents = (cloak.agents.iter())
            .map(|a| {
                let (state, until, errand) = match a.post {
                    Post::Learning(t) => (AgentState::Learning, t, None),
                    Post::Home => (AgentState::Home, 0, None),
                    Post::Away(e, t) => (AgentState::Away, t, Some(e)),
                    Post::Working(e, t) => (AgentState::Working, t, Some(e)),
                    Post::Waiting(e, _) => {
                        let peace = self.civs[usize::from(e.owner.0)].life.cloak.peace_until;
                        (AgentState::Waiting, peace, Some(e))
                    }
                    Post::Settled(e, _) => (AgentState::Settled, 0, Some(e)),
                    Post::Returning(t) => (AgentState::Returning, t, None),
                    Post::Captive { by, ransom, until } => (AgentState::Captive { by, ransom }, until, None),
                };
                let level = a.level();
                AgentView {
                    id: a.id,
                    name: a.name(),
                    face: a.shown_face(),
                    quirk: known(AGENT_QUIRKS[usize::from(a.quirk) % AGENT_QUIRKS.len()], &[]),
                    level: level as u8,
                    done: a.done,
                    lessons: AGENT_LESSONS.get(level - 1).map_or(0, |n| n - a.done),
                    state,
                    ticks_left: clock(until),
                    mission: errand.map(|e| e.mission),
                    town: errand.map(|e| e.town),
                    place: errand.map_or_else(String::new, |e| match (a.post, cloak.seen.get(&e.town.0)) {
                        (Post::Away(..), Some(s)) => s.name.clone(),
                        _ => self.hall_name(e.town),
                    }),
                }
            })
            .collect();
        let captives = (self.civs.iter().filter(|v| !v.fallen))
            .flat_map(|v| v.life.cloak.agents.iter().map(move |a| (v.id, a)))
            .filter_map(|(from, a)| match a.post {
                Post::Captive { by, ransom, until } if by == me => Some(CaptiveView {
                    agent: a.id,
                    name: a.name(),
                    face: a.shown_face(),
                    from,
                    ransom,
                    ticks_left: clock(until),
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
            peace: clock(cloak.peace_until),
        }
    }

    /// Foreign towns we know, with our chances there. Of no interest to anyone without agents.
    fn targets(&self, c: usize) -> Vec<TargetView> {
        let me = CivId(c as u16);
        let cloak = &self.civs[c].life.cloak;
        if cloak.agents.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<TargetView> = (cloak.seen.iter())
            .filter_map(|(id, seen)| {
                let town = BuildingId(*id);
                let there = self.buildings.get(*id).filter(|b| b.is_town() && b.done);
                // That a town has changed hands is told to all the world. That one is gone is not.
                let owner = there.map_or(seen.owner, |b| b.owner);
                if owner == me || self.living(owner).is_none() || !self.civs[c].met.contains(&owner.0) {
                    return None;
                }
                let fresh = there.is_some_and(|b| self.eyes_on(c, b));
                let factors = self.circumstances(me, (owner, town), seen.towers, fresh);
                let sum = factors.iter().map(|f| i32::from(f.1)).sum();
                let guarded = fresh && self.guards(owner, town).0;
                let peace = self.civs[usize::from(owner.0)].life.cloak.peace_until;
                let table = |pick: fn(&Odds) -> f32| -> Vec<[u8; AGENT_LEVELS]> {
                    (Mission::ALL.iter().filter(|m| m.abroad()))
                        .map(|m| {
                            std::array::from_fn(|l| (pick(&self.odds(*m, l + 1, guarded, sum)) * 100.0).round() as u8)
                        })
                        .collect()
                };
                Some(TargetView {
                    town,
                    name: seen.name.clone(),
                    owner,
                    odds: table(|o| o.good),
                    risk: table(|o| o.cell),
                    factors,
                    refusal: self.shut_out(me, owner),
                    harm_refusal: self.harm_barred(me, owner, true),
                    fresh,
                    wait: if fresh { left(peace, self.tick) } else { 0 },
                })
            })
            .collect();
        // Doors that are open come first.
        out.sort_by_key(|t| (t.refusal.is_some(), t.owner, t.town));
        out
    }
}

/// What an agent was seen doing.
#[derive(Clone, Copy)]
enum Caught {
    Reading,
    Leaving,
    Chased,
}
