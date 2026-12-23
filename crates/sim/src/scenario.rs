//! Scenarios: how one starts, what it counts, and when it is over. Names, worlds and marks are in the table of
//! `hm-content`; here are only the few rules that a table cannot hold. An ordinary world has no [`Trial`], and nothing
//! in this file touches it.
//!
//! Who takes part: the realms that are there at the start, which is to say the founders of the first two minutes, plus the
//! town that is kept for a friend in Two Hearths. Only they have a [`Run`]. Whoever founds a realm later plays along in an
//! ordinary way, without gifts, oaths or a medal, and appears in nobody's tally. A rival stays a rival, whoever rules it.
//! When every run is over the world is an ordinary one for good, and nothing starts another run in it.

use crate::mods::TempKind;
use crate::*;
use hm_words::{known, mark, say};
use std::collections::BTreeSet;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
/// Time to look around before the first attack of a siege, and between two of them.
const FIRST_WAVE: u64 = 4 * MINUTE;
const WAVE_EVERY: u64 = 9 * MINUTE / 4;
/// How long after the first founder others still count as having been there from the start.
const MUSTER: u64 = 2 * MINUTE;
/// Warbands in each attack.
const WAVES: [usize; 12] = [1, 2, 3, 4, 5, 6, 8, 10, 12, 14, 17, 20];
const SIDES: [&str; 8] = [
    mark!("They come from the east."),
    mark!("They come from the south-east."),
    mark!("They come from the south."),
    mark!("They come from the south-west."),
    mark!("They come from the west."),
    mark!("They come from the north-west."),
    mark!("They come from the north."),
    mark!("They come from the north-east."),
];
/// When raiders look in on the guided game, whether or not anybody is ready for them.
const LESSON_RAID: u64 = 16 * MINUTE;

/// How a new world differs from the usual one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rules {
    pub map: MapKind,
    /// Where every realm starts.
    pub age: Age,
    pub temperament: Temperament,
    pub might: RaiderMight,
    pub pace: Pace,
    /// `None`: nature keeps quiet, and woods never run out.
    pub wildness: Option<Wildness>,
    pub scenario: Option<Scenario>,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            map: MapKind::Continent,
            age: Age::Hearth,
            temperament: Temperament::Mixed,
            might: RaiderMight::Usual,
            pace: Pace::Normal,
            wildness: Some(Wildness::Normal),
            scenario: None,
        }
    }
}

impl SimConfig {
    /// The world a scenario is played in.
    pub fn scenario(scenario: Scenario) -> Self {
        let d = scenario.def();
        Self {
            seed: d.seed,
            width: d.size,
            height: d.size,
            ai_civs: d.rivals,
            raiders: d.raiders.is_some(),
            protection_ticks: d.protection_minutes * MINUTE as u32,
            rules: Rules {
                map: d.map,
                age: d.age,
                temperament: d.temperament,
                might: d.raiders.unwrap_or(RaiderMight::Usual),
                pace: d.pace,
                wildness: d.wildness,
                scenario: Some(scenario),
            },
        }
    }
}

/// How one realm fares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Run {
    value: u32,
    /// The medal and when it was given. From then on nothing is counted.
    done: Option<(Option<Medal>, u64)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Trial {
    scenario: Scenario,
    /// Tells this world from every other one, see [`Sim::set_world_id`].
    id: u64,
    /// The clock starts with the first founder.
    began: Option<u64>,
    /// Realms that stand and fall together: founders, and partners who wait for one.
    league: BTreeSet<u16>,
    /// Founded after the start. They play along and are left out of every tally.
    late: BTreeSet<u16>,
    runs: BTreeMap<u16, Run>,
    waves: u32,
    next_wave: u64,
    /// A rival has reached the goal of a race.
    beaten: bool,
    /// Happenings that have come to a realm, by their place in the table, and when they may come again.
    happened: BTreeMap<(u16, u16), u64>,
    /// Realms for which a story has ended the scenario, until the next second.
    ends: BTreeMap<u16, Option<Medal>>,
}

impl Trial {
    pub fn new(scenario: Scenario) -> Self {
        Self {
            scenario,
            id: 0,
            began: None,
            league: BTreeSet::new(),
            late: BTreeSet::new(),
            runs: BTreeMap::new(),
            waves: 0,
            next_wave: 0,
            beaten: false,
            happened: BTreeMap::new(),
            ends: BTreeMap::new(),
        }
    }
    fn def(&self) -> &'static ScenarioDef {
        self.scenario.def()
    }
    /// When time is up.
    fn bell(&self) -> u64 {
        self.began.unwrap_or(0) + u64::from(self.def().minutes) * MINUTE
    }
    fn over(&self) -> bool {
        !self.runs.is_empty() && self.runs.values().all(|r| r.done.is_some())
    }
    pub fn known(&self, civs: usize) -> bool {
        self.league
            .iter()
            .chain(&self.late)
            .chain(self.runs.keys())
            .chain(self.ends.keys())
            .chain(self.happened.keys().map(|k| &k.0))
            .all(|c| usize::from(*c) < civs)
    }
}

/// What a tally is worth at the bell or at the end of a siege.
fn worth(tally: Tally, marks: [u32; 3], value: u32) -> Option<Medal> {
    (Medal::ALL.iter().rev().copied()).find(|m| reached(tally, marks[m.index()], value))
}

fn reached(tally: Tally, mark: u32, value: u32) -> bool {
    match tally {
        // The best place is the first.
        Tally::Rank => value > 0 && value <= mark,
        _ => value >= mark,
    }
}

/// What reaching the goal of a race after `ticks` is worth. Rivals who were first cost one medal, but not the last one.
fn race_worth(minutes: [u32; 3], ticks: u64, beaten: bool) -> Option<Medal> {
    let m = (Medal::ALL.iter().rev().copied()).find(|m| ticks <= u64::from(minutes[m.index()]) * MINUTE)?;
    let less = Medal::from_index(m.index().saturating_sub(1)).filter(|_| beaten);
    Some(less.unwrap_or(m))
}

impl Sim {
    // -- what other parts of the simulation ask --

    /// The world is ready, but the clock of its scenario waits for somebody to found a realm.
    pub fn waiting(&self) -> bool {
        self.trial.as_ref().is_some_and(|t| t.began.is_none())
    }
    pub fn scenario(&self) -> Option<Scenario> {
        self.trial.as_ref().map(|t| t.scenario)
    }
    /// For the lobby: how far the scenario has come, and so what a newcomer can expect.
    pub fn stage(&self) -> Option<Stage> {
        let t = self.trial.as_ref()?;
        Some(match t.began {
            None => Stage::Waiting,
            _ if t.over() => Stage::Over,
            _ if self.mustering() || self.open_seat().is_some() => Stage::Open,
            _ => Stage::Running,
        })
    }
    /// Gives a new world a number of its own, by which players recognise a scenario they have already finished. It is only
    /// passed on, so it may come from a source of chance that the simulation must not use.
    pub fn set_world_id(&mut self, id: u64) {
        if let Some(t) = &mut self.trial {
            t.id = id;
        }
    }
    /// Whether a realm founded now takes part.
    fn mustering(&self) -> bool {
        let Some(t) = &self.trial else { return false };
        let Some(began) = t.began else { return true };
        match t.scenario {
            // One pupil at a time. Whoever lost the only town may start the lesson over.
            Scenario::FirstHearth => t.runs.keys().all(|c| self.civs[usize::from(*c)].fallen),
            Scenario::TwoHearths => false,
            _ => !t.over() && self.tick < began + MUSTER,
        }
    }
    /// A realm that is being kept for whoever comes next, instead of founding another.
    pub fn open_seat(&self) -> Option<CivId> {
        let t = self.trial.as_ref().filter(|t| !t.over())?;
        (t.league.iter().map(|c| CivId(*c)))
            .find(|c| (self.living(*c)).is_some_and(|i| self.civs[i].controller == Controller::Ai))
    }
    pub(crate) fn endless_winter(&self) -> bool {
        (self.trial.as_ref()).is_some_and(|t| t.def().winter && !t.over())
    }
    /// Whether the founder of this realm has sworn not to build one of these before the scenario is over.
    pub(crate) fn sworn_off(&self, civ: CivId, kind: BuildingKind) -> bool {
        (self.trial.as_ref())
            .is_some_and(|t| t.runs.get(&civ.0).is_some_and(|r| r.done.is_none()) && t.def().banned.contains(&kind))
    }
    /// The fewest technologies, people and goods anybody starts with here.
    pub(crate) fn head_start(&self, human: bool) -> (usize, u32, &'static [Amount]) {
        use Resource::*;
        if human && self.scenario() == Some(Scenario::LastEmber) && self.mustering() {
            return (3, 7, &[]);
        }
        let techs = self.cfg.rules.age.techs_needed() as usize;
        match self.cfg.rules.age {
            Age::Hearth => (techs, 0, &[]),
            Age::Bronze => (
                techs,
                18,
                &[
                    (Gold, 140.0),
                    (Food, 320.0),
                    (Wood, 280.0),
                    (Stone, 160.0),
                    (Planks, 60.0),
                ],
            ),
            Age::Iron => (
                techs,
                26,
                &[
                    (Gold, 260.0),
                    (Food, 420.0),
                    (Wood, 380.0),
                    (Stone, 280.0),
                    (Planks, 160.0),
                    (Bricks, 80.0),
                    (Tools, 10.0),
                ],
            ),
            Age::Crown | Age::Reason => (
                techs,
                35,
                &[
                    (Gold, 500.0),
                    (Food, 440.0),
                    (Wood, 440.0),
                    (Stone, 400.0),
                    (Planks, 260.0),
                    (Bricks, 220.0),
                    (Metal, 80.0),
                    (Tools, 30.0),
                    (Cloth, 40.0),
                ],
            ),
        }
    }
    /// Technologies that a new realm grows up with: everybody's in the scenarios of the game, and the founder's in one that a player
    /// has made. There the other realms have a list of their own.
    pub(crate) fn lore(&self, human: bool) -> &'static [Tech] {
        let all = self.scenario().map_or(&[][..], |s| s.def().lore);
        let theirs = self.scenario() != Some(Scenario::Added) || human && self.mustering();
        if theirs { all } else { &[] }
    }

    // -- the start --

    /// A human has founded a realm.
    pub(crate) fn trial_founded(&mut self, c: usize, at: TilePos) {
        let takes_part = self.mustering();
        let Some(mut t) = self.trial.take() else { return };
        let def = t.def();
        let civ = CivId(c as u16);
        if !takes_part {
            t.late.insert(civ.0);
            if !t.over() {
                self.founded_late(&t, civ);
            }
            self.trial = Some(t);
            return;
        }
        if t.scenario.is_lesson() {
            // The first pupil, or one whose only town was lost: from the beginning.
            t = Trial {
                id: t.id,
                ..Trial::new(t.scenario)
            };
        }
        self.civs[c].goals.active = t.scenario.is_lesson();
        self.civs[c].refund(def.gifts, 1.0);
        if t.began.is_none() {
            t.began = Some(self.tick);
            t.next_wave = self.tick + FIRST_WAVE;
        }
        t.runs.insert(civ.0, Run::default());
        match t.scenario {
            Scenario::HighWalls => {
                self.wall_in(civ, at);
                // The attacks are announced; nobody else needs to drop by.
                self.civs[c].next_raid = u64::MAX;
            }
            Scenario::TwoHearths => {
                t.league = (0..self.civs.len() as u16).filter(|o| *o != civ.0).collect();
                for o in t.league.clone() {
                    self.flood(usize::from(o), t.bell());
                }
                self.befriend(&t, civ);
                t.league.insert(civ.0);
            }
            Scenario::LastEmber => self.burn_down(civ, at),
            Scenario::FirstHearth => {
                self.civs[c].next_raid = u64::MAX;
                for o in (0..self.civs.len()).filter(|o| *o != c) {
                    self.shift_opinion(CivId(o as u16), civ, 40.0);
                }
            }
            _ => {}
        }
        for (k, r) in def.realms.iter().enumerate().filter(|(k, _)| *k < c) {
            if r.opinion != 0.0 && self.civs[k].controller != Controller::Human {
                self.shift_opinion(CivId(k as u16), civ, r.opinion);
            }
        }
        for (kind, n) in def.works {
            for _ in 0..*n {
                let stands = [false, true]
                    .iter()
                    .any(|afar| self.starter_work(civ, at, *kind, *afar).is_some());
                if !stands {
                    self.civs[c].refund(kind.def().cost, 1.0);
                    let text = say!(
                        "There is no good place for this near your town: {building}. You have been given what it costs instead.",
                        building = kind.word()
                    );
                    self.tell(civ, NoticeKind::Info, text, Some(at));
                }
            }
        }
        // Places are handed out by score, so everybody needs one from the start.
        (0..self.civs.len()).for_each(|c| self.update_score(c));
        self.trial = Some(t);
    }

    /// A human has founded a realm while the others are already at it.
    fn founded_late(&mut self, t: &Trial, civ: CivId) {
        if t.scenario.is_lesson() {
            return;
        }
        if t.scenario == Scenario::TwoHearths {
            self.befriend(t, civ);
        }
        let text = say!(
            "{scenario} began before you came. Play along as you please: there is no medal in it for you, and your realm counts in nobody's result.",
            scenario = t.scenario.word()
        );
        self.tell(civ, NoticeKind::Info, text, self.capital(civ));
    }

    /// Somebody has sat down on the throne of a realm that was already there. False if it takes no part in anything.
    pub(crate) fn trial_joined(&mut self, civ: CivId) -> bool {
        let Some(mut t) = self.trial.take() else { return false };
        let on = t.began.is_some() && !t.over();
        // The town that was kept for a friend.
        if on && t.league.contains(&civ.0) && !t.runs.contains_key(&civ.0) {
            t.runs.insert(civ.0, Run::default());
            self.civs[usize::from(civ.0)].goals.active = false;
        }
        let part = on && t.runs.contains_key(&civ.0);
        self.trial = Some(t);
        part
    }

    /// Friends for life, or for as long as it takes.
    fn befriend(&mut self, t: &Trial, civ: CivId) {
        for o in t.league.iter().filter(|o| **o != civ.0).map(|o| CivId(*o)) {
            self.introduce(civ, o);
            self.pact_mut(civ, o).relation = Relation::Allied;
            for (a, b) in [(civ, o), (o, civ)] {
                self.shift_opinion(a, b, 80.0);
            }
        }
        self.refresh_war();
    }

    /// The river has been through here.
    fn flood(&mut self, c: usize, bell: u64) {
        let civ = &mut self.civs[c];
        for r in Resource::ALL {
            let lost = civ.has(*r) * 0.7;
            civ.take(*r, lost);
        }
        civ.pop = civ.pop.min(6);
        civ.happiness = 40.0;
        civ.health = 38.0;
        civ.set_temp(TempKind::Mud, bell);
    }

    /// What is left after the last siege.
    fn burn_down(&mut self, civ: CivId, at: TilePos) {
        let c = usize::from(civ.0);
        let me = &mut self.civs[c];
        me.pop = 7;
        me.stock = Stock::default();
        for (r, n) in [
            (Resource::Food, 130.0),
            (Resource::Wood, 120.0),
            (Resource::Stone, 40.0),
            (Resource::Gold, 30.0),
        ] {
            me.stock[r.index()] = n;
        }
        self.shelter(civ, at, 10);
        for b in self.buildings.iter_mut().filter(|b| b.owner == civ) {
            b.hp = if b.is_town() { 0.4 } else { 0.3 };
        }
    }

    /// A ring of wall just inside the border, with a gate on each side.
    fn wall_in(&mut self, civ: CivId, at: TilePos) {
        let mid = at.center();
        let inside: BTreeSet<TilePos> = self.land.disc(mid, 9.5).collect();
        let step = |p: TilePos, dx: i32, dy: i32| {
            let (x, y) = (i32::from(p.x) + dx, i32::from(p.y) + dy);
            (x >= 0 && y >= 0).then(|| TilePos::new(x as u16, y as u16))
        };
        // Corners included, so that nobody slips through between two stones.
        let ring: BTreeSet<TilePos> = (inside.iter())
            .flat_map(|p| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dx| (*p, dx, dy))))
            .filter_map(|(p, dx, dy)| step(p, dx, dy))
            .filter(|p| self.land.has(*p) && !inside.contains(p))
            .collect();
        let open = |p: TilePos| self.tile(p).terrain.move_cost().is_some() && self.land.building_at(p).is_none();
        let gates: Vec<TilePos> = [(1, 0), (0, 1), (-1, 0), (0, -1)]
            .into_iter()
            .filter_map(|(dx, dy)| {
                let through = |p: &TilePos| [-1, 1].iter().all(|k| step(*p, dx * k, dy * k).is_some_and(open));
                let off = |p: &TilePos| {
                    let (x, y) = (
                        i32::from(p.x) - i32::from(at.x) - dx * 10,
                        i32::from(p.y) - i32::from(at.y) - dy * 10,
                    );
                    x * x + y * y
                };
                (ring.iter().filter(|p| open(**p) && through(p)))
                    .min_by_key(|p| off(p))
                    .filter(|p| off(p) < 30)
                    .copied()
            })
            .collect();
        let ring: Vec<TilePos> = ring.into_iter().filter(|p| open(*p)).collect();
        for p in ring {
            let kind = if gates.contains(&p) {
                BuildingKind::Gate
            } else {
                BuildingKind::Wall
            };
            let id = self.place(civ, kind, p);
            self.finish(id, true);
        }
        self.refresh_borders();
    }

    // -- while it lasts --

    /// Once a second.
    pub(crate) fn trial_step(&mut self) {
        if !self.tick.is_multiple_of(ECON_TICKS) || self.trial.as_ref().is_none_or(|t| t.began.is_none()) {
            return;
        }
        self.happenings();
        let Some(mut t) = self.trial.clone() else { return };
        if t.scenario.is_lesson() {
            self.lesson_step(&mut t);
        } else if !t.over() {
            self.contest_step(&mut t);
        }
        self.trial = Some(t);
    }

    /// What a player's scenario has in store for those who still take part.
    fn happenings(&mut self) {
        let Some(t) = &self.trial else { return };
        let all = t.def().happenings;
        if all.is_empty() {
            return;
        }
        let on: Vec<u16> = (t.runs.iter()).filter(|r| r.1.done.is_none()).map(|r| *r.0).collect();
        for c in on.into_iter().map(usize::from) {
            if !self.civs[c].fallen {
                self.happenings_step(c, all);
            }
        }
    }
    pub(crate) fn is_due(&self, c: usize, i: usize) -> bool {
        let t = self.trial.as_ref();
        t.is_some_and(|t| t.happened.get(&(c as u16, i as u16)).is_none_or(|at| *at <= self.tick))
    }
    pub(crate) fn has_happened(&mut self, c: usize, i: usize, again: f32) {
        let next = if again > 0.0 { self.later(again) } else { u64::MAX };
        if let Some(t) = &mut self.trial {
            t.happened.insert((c as u16, i as u16), next);
        }
    }
    /// A story ends the scenario for a realm. The next [`Self::contest_step`] sees to it.
    pub(crate) fn trial_ends(&mut self, civ: CivId, medal: Option<Medal>) {
        if let Some(t) = &mut self.trial
            && t.runs.get(&civ.0).is_some_and(|r| r.done.is_none())
        {
            t.ends.entry(civ.0).or_insert(medal);
        }
    }
    /// What the scenario has counted for a realm that takes part.
    pub(crate) fn trial_value(&self, c: usize) -> Option<u32> {
        self.trial.as_ref()?.runs.get(&(c as u16)).map(|r| r.value)
    }
    /// Whether that value has got as far as `n`. For places among the realms this means at least as far up.
    pub(crate) fn tally_reached(&self, c: usize, n: u32) -> bool {
        let tally = self.trial.as_ref().map(|t| t.def().tally);
        (self.trial_value(c).zip(tally)).is_some_and(|(v, tally)| reached(tally, n, v))
    }
    /// When the clock started for a realm: with its scenario if it takes part in one, or else when it was founded.
    pub(crate) fn day_one(&self, c: usize) -> u64 {
        let t = self.trial.as_ref().filter(|t| t.runs.contains_key(&(c as u16)));
        t.and_then(|t| t.began).unwrap_or(self.civs[c].since)
    }

    fn contest_step(&mut self, t: &mut Trial) {
        let def = t.def();
        let contest = def.contest;
        let ran = self.tick - t.began.unwrap_or(self.tick);
        let bell = def.minutes > 0 && ran >= u64::from(def.minutes) * MINUTE;
        if let Some(Contest::Race {
            goal, contested: true, ..
        }) = contest
        {
            let rival = (0..self.civs.len()).any(|c| self.is_rival(t, c) && self.tally(t, c) >= goal);
            if rival && !t.beaten {
                t.beaten = true;
                for c in t.runs.iter().filter(|r| r.1.done.is_none()).map(|r| CivId(*r.0)) {
                    let text =
                        say!("A rival has got there first. Finish anyway: second place still has a medal in it.");
                    self.tell(c, NoticeKind::Warning, text, None);
                }
            }
        }
        if def.tally == Tally::Waves {
            self.waves_step(t);
        }
        for c in t.runs.keys().copied().collect::<Vec<_>>() {
            let i = usize::from(c);
            if t.runs[&c].done.is_some() {
                continue;
            }
            let value = self.tally(t, i);
            let fallen = self.civs[i].fallen;
            let end = match contest {
                _ if fallen => Some(None),
                _ if t.ends.contains_key(&c) => t.ends.remove(&c),
                None => None,
                Some(Contest::Race { goal, minutes, .. }) if value >= goal => Some(race_worth(minutes, ran, t.beaten)),
                Some(Contest::Race { .. }) => bell.then_some(None),
                Some(Contest::AtTheBell(marks)) => bell.then(|| worth(def.tally, marks, value)),
                Some(Contest::Siege(marks)) => {
                    let sacked = self.civs[i].temp(TempKind::Pillaged).is_some();
                    (sacked || value >= WAVES.len() as u32).then(|| worth(def.tally, marks, value))
                }
            };
            let run = Run {
                value,
                done: end.map(|m| (m, self.tick)),
            };
            t.runs.insert(c, run);
            if t.scenario == Scenario::LastEmber && !fallen {
                let realms = (self.civs.iter())
                    .filter(|o| !o.fallen && !t.late.contains(&o.id.0))
                    .count();
                self.nothing_to_lose(i, value, realms, t.bell(), end.is_some());
            }
            if let Some(medal) = end {
                self.trial_ended(t, i, medal);
            }
        }
        if t.over() {
            for c in &t.league {
                self.civs[usize::from(*c)].clear_temp(TempKind::Mud);
            }
        }
        if t.over() && def.winter {
            // The trial that `self` still holds is about to be replaced by `t`, which is over.
            self.trial = Some(t.clone());
            let season = self.season().inside();
            let text = say!(
                "The thaw! Water drips from every roof. By the calendar it is {season}, and nobody minds.",
                season
            );
            self.notice(Audience::All, NoticeKind::Epic, text, None);
            // Whatever the sky was up to, it is spring now.
            self.weather_until = self.tick;
        }
    }

    fn trial_ended(&mut self, t: &Trial, c: usize, medal: Option<Medal>) {
        let civ = CivId(c as u16);
        // From here on it is a world like any other, for those who have outgrown the first lessons.
        let me = &mut self.civs[c];
        me.goals.active = true;
        me.goals.learned = u32::MAX;
        if me.next_raid == u64::MAX {
            me.next_raid = self.tick + 8 * MINUTE;
        }
        let name = me.name.clone();
        if t.def().tally == Tally::Waves {
            // Whoever is still out there has heard how it ended.
            for u in self.units.iter_mut().filter(|u| u.owner.is_none()) {
                if let Some(r) = &mut u.raider
                    && matches!(r.phase, RaidPhase::Raid { on, .. } if on == civ)
                {
                    r.phase = RaidPhase::Home;
                    (u.target, u.order) = (None, Order::Idle);
                    u.path.clear();
                }
            }
        }
        let (kind, text) = match medal {
            Some(m) => (
                NoticeKind::Good,
                say!(
                    "{scenario}: {name} has earned a medal, {medal}.",
                    scenario = t.scenario.word(),
                    name,
                    medal = m.word()
                ),
            ),
            None => (
                NoticeKind::Warning,
                say!(
                    "{scenario}: {name} goes home without a medal.",
                    scenario = t.scenario.word(),
                    name
                ),
            ),
        };
        self.tell(civ, kind, text.clone(), None);
        self.chronicle(Some(civ), ChronicleKind::Deed, text);
        if !t.def().banned.is_empty() && !self.civs[c].fallen {
            let text = say!(
                "Your oath has been kept for as long as it was sworn. From now on your people may plough what they like."
            );
            self.tell(civ, NoticeKind::Info, text, None);
        }
    }

    /// Those at the bottom work harder, until they are not at the bottom any more.
    fn nothing_to_lose(&mut self, c: usize, rank: u32, realms: usize, bell: u64, over: bool) {
        let last = rank as usize + 1 >= realms;
        let now = self.civs[c].temp(TempKind::NothingToLose).is_some();
        if last && !over && !now {
            self.civs[c].set_temp(TempKind::NothingToLose, bell);
        } else if (over || !last) && now {
            self.civs[c].clear_temp(TempKind::NothingToLose);
        }
    }

    fn is_rival(&self, t: &Trial, c: usize) -> bool {
        let id = c as u16;
        !self.civs[c].fallen && !t.runs.contains_key(&id) && !t.league.contains(&id) && !t.late.contains(&id)
    }

    /// What the scenario counts, for one realm.
    fn tally(&self, t: &Trial, c: usize) -> u32 {
        let civ = &self.civs[c];
        match t.def().tally {
            Tally::People => civ.pop,
            Tally::LeastPeople => (t.league.iter())
                .map(|o| self.civs[usize::from(*o)].pop)
                .min()
                .unwrap_or(civ.pop),
            Tally::TradeGold => civ.life.foreign_gold as u32,
            Tally::Rank => {
                let mine = civ.score.total();
                let ahead = (self.civs.iter())
                    .filter(|o| !o.fallen && !t.late.contains(&o.id.0) && o.id != civ.id && o.score.total() > mine);
                1 + ahead.count() as u32
            }
            Tally::Waves => {
                // An attack counts once as many warbands are gone as had come by then.
                let sent = &WAVES[..t.waves as usize];
                let mut gone = sent.iter().sum::<usize>().saturating_sub(self.raiding(civ.id));
                let old = t.runs.get(&(c as u16)).map_or(0, |r| r.value);
                if civ.temp(TempKind::Pillaged).is_some() {
                    // They are leaving, but not because of us.
                    return old;
                }
                let seen_off = (sent.iter())
                    .take_while(|n| {
                        let all = gone >= **n;
                        gone = gone.saturating_sub(**n);
                        all
                    })
                    .count() as u32;
                old.max(seen_off)
            }
            Tally::Stock(r) => civ.has(r) as u32,
            Tally::Buildings(k) => self.owned(civ.id, k),
            Tally::Techs => civ.tech_count(),
            Tally::Land => civ.land,
            Tally::Camps => civ.camps_cleared,
            Tally::Sites => civ.explored_sites,
            Tally::Score => civ.score.total(),
        }
    }

    /// Warbands on their way to this realm, or already making a mess of it.
    pub(crate) fn raiding(&self, civ: CivId) -> usize {
        let after = |r: Raider| matches!(r.phase, RaidPhase::Raid { on, .. } if on == civ);
        self.units.iter().filter(|u| u.raider.is_some_and(after)).count()
    }

    // -- raiders by appointment --

    fn waves_step(&mut self, t: &mut Trial) {
        if self.tick < t.next_wave || t.waves as usize >= WAVES.len() {
            return;
        }
        let n = WAVES[t.waves as usize];
        // Even warlords run out of supplies in the end.
        let left = (WAVES.len() - t.waves as usize - 1) as u64 * WAVE_EVERY;
        let until = self.tick + left + 5 * MINUTE;
        t.waves += 1;
        t.next_wave = self.tick + WAVE_EVERY;
        let on: Vec<u16> = (t.runs.iter()).filter(|r| r.1.done.is_none()).map(|r| *r.0).collect();
        for c in on {
            if self.civs[usize::from(c)].fallen {
                continue;
            }
            let Some(side) = self.send_warbands(CivId(c), n, t.waves.is_multiple_of(4), until) else {
                continue;
            };
            let text = say!(
                n => "Attack {wave} of {waves}: one warband. {side}",
                "Attack {wave} of {waves}: {n} warbands. {side}",
                wave = t.waves, waves = WAVES.len(), side = known(side, &[])
            );
            self.tell(CivId(c), NoticeKind::Danger, text, self.capital(CivId(c)));
        }
    }

    /// Raiders appear out of the wilds around a town and march on it. Returns the side they come from.
    pub(crate) fn send_warbands(&mut self, on: CivId, n: usize, warlord: bool, until: u64) -> Option<&'static str> {
        let town = self.capital(on)?;
        let mid = town.center();
        let mut best: Option<(f32, usize, Pos)> = None;
        // The first good place in a random order of directions, or the furthest that will do.
        let turn = self.rng.below(SIDES.len());
        for k in 0..SIDES.len() * 3 {
            let side = (turn + k) % SIDES.len();
            let angle = side as f32 * std::f32::consts::TAU / SIDES.len() as f32;
            let far = [34.0, 28.0, 22.0][k / SIDES.len()];
            let Some(p) = self.on_map(Pos::new(mid.x + angle.cos() * far, mid.y + angle.sin() * far)) else {
                continue;
            };
            let Some(p) = self.open_spot(None, p) else { continue };
            let d = p.dist(mid);
            // Looking for a way takes longest, so it comes last.
            if d > 16.0 && self.land.joined(p.tile(), town) && best.is_none_or(|b| d > b.0 + 4.0) {
                let way = self.path_for(None, p, mid, units::PATH_NODES);
                if (way.and_then(|w| w.last().copied())).is_some_and(|e| e.dist(mid) < 14.0) {
                    best = Some((d, side, p));
                }
            }
            if best.is_some_and(|b| b.0 > 26.0) {
                break;
            }
        }
        let (_, side, from) = best?;
        let phase = RaidPhase::Raid { on, until };
        for k in 0..n {
            let kind = match k {
                0 if warlord => UnitKind::Warlord,
                k if k % 3 == 2 => UnitKind::RaiderArcher,
                _ => UnitKind::Raider,
            };
            // They have no camp to go home to.
            self.add_raider(kind, PoiId(u32::MAX), from, phase);
        }
        Some(SIDES[side])
    }

    // -- the guided first game --

    /// A neighbour who shares what they know, and one small band of raiders when there is somebody to meet them.
    fn lesson_step(&mut self, t: &mut Trial) {
        let ran = self.tick - t.began.unwrap_or(self.tick);
        let Some(c) = t.runs.keys().next().map(|c| usize::from(*c)) else {
            return;
        };
        let civ = CivId(c as u16);
        if self.civs[c].fallen {
            return;
        }
        let friend = self.civs[c].met.iter().next().copied();
        if let Some(f) = friend
            && !self.civs[c].knows(Tech::Trade)
        {
            let name = self.civs[usize::from(f)].name.clone();
            let text = say!(
                "{name} is delighted to have a neighbour, and shows your people how to keep a market.",
                name
            );
            self.tell(civ, NoticeKind::Good, text, self.capital(CivId(f)));
            self.learn(c, Tech::Trade, false);
        }
        if t.waves == 0 {
            let squads = (self.units.iter())
                .filter(|u| u.owner == Some(civ) && u.kind.is_military())
                .count();
            if (squads >= 2 || ran >= LESSON_RAID) && ran > 3 * MINUTE {
                if let Some(side) = self.send_warbands(civ, 1, false, self.tick + 4 * MINUTE) {
                    let text = say!(
                        "A small band of raiders has been sighted, heading for your lands. {side}",
                        side = known(side, &[])
                    );
                    self.tell(civ, NoticeKind::Danger, text, self.capital(civ));
                }
                t.waves = 1;
                // Outlaws respect the truce of a newcomer, so it ends here. They are announcement enough.
                self.civs[c].protected_until = 0;
            }
        } else if self.civs[c].next_raid == u64::MAX && self.raiding(civ) == 0 {
            // The one in the lesson is dealt with. The next will take its time.
            self.civs[c].next_raid = self.tick + 15 * MINUTE;
            t.runs.insert(civ.0, Run { value: 1, done: None });
        }
    }

    // -- what the player sees --

    pub(crate) fn trial_view(&self, c: usize) -> Option<TrialView> {
        let t = self.trial.as_ref()?;
        let run = t.runs.get(&(c as u16))?;
        let began = t.began?;
        let def = t.def();
        let ran = run.done.map_or(self.tick, |d| d.1) - began;
        let medal = match (run.done, def.contest) {
            (Some((medal, _)), _) => medal,
            (None, Some(Contest::AtTheBell(marks) | Contest::Siege(marks))) => worth(def.tally, marks, run.value),
            (None, Some(Contest::Race { minutes, .. })) => race_worth(minutes, ran, t.beaten),
            (None, None) => None,
        };
        let who = |o: usize| (self.civs[o].name.clone(), self.tally(t, o));
        let other = match def.tally {
            Tally::LeastPeople => (t.league.iter().map(|o| usize::from(*o)).filter(|o| *o != c))
                .min_by_key(|o| self.civs[*o].pop)
                .map(|o| (self.civs[o].name.clone(), self.civs[o].pop)),
            _ if matches!(def.contest, Some(Contest::Race { contested: true, .. })) => (0..self.civs.len())
                .filter(|o| self.is_rival(t, *o))
                .map(who)
                .max_by_key(|o| o.1),
            _ => None,
        };
        let coming = def.tally == Tally::Waves && run.done.is_none() && (t.waves as usize) < WAVES.len();
        Some(TrialView {
            scenario: t.scenario,
            world: t.id,
            elapsed: ran as u32,
            value: run.value,
            medal,
            over: run.done.is_some(),
            waves: t.waves,
            next_wave: if coming {
                t.next_wave.saturating_sub(self.tick) as u32
            } else {
                0
            },
            other,
            beaten: t.beaten,
        })
    }
}

#[cfg(test)]
mod tests;
