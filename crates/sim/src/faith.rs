//! Faiths: founding them, how they travel from town to town, and what comes of keeping one.
//!
//! Every town has a flock: the share of its people who follow each faith. Shrines, temples and the Grand Cathedral
//! speak for the faith their town keeps; neighbours, traders and pilgrims carry it further. A flock drifts slowly
//! towards what it hears, and nobody loses anything by it.

use crate::folk::Fate;
use crate::mods::mult;
use crate::*;
use CommandError as Er;
use hm_words::{known, say};

/// Ticks between two looks at what people believe.
const BEAT: u64 = 5 * TICKS_PER_SECOND as u64;
const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
/// How loudly each house of worship speaks, and how many of a kind are heard in one town.
const SHRINE: (f32, u32) = (1.0, 3);
const TEMPLE: (f32, u32) = (3.0, 2);
const CATHEDRAL: f32 = 8.0;
/// The place where a faith was founded has something about it, and never speaks for any other.
const CRADLE: f32 = 4.0;
/// Tiles over which a town is heard by its neighbours, and with a cathedral.
const EARSHOT: f32 = 45.0;
const FAR_EARSHOT: f32 = 90.0;
const NEIGHBOURLY: f32 = 0.35;
/// What one trade route carries, plus a share of the voice of the town it comes from, and the most of it all.
const ROUTE: f32 = 1.0;
const ROUTE_SHARE: f32 = 0.25;
const ROUTES_MOST: f32 = 3.5;
/// The voice of those who would rather sleep in.
const DOUBT: f32 = 3.0;
/// Change of a share in one beat: taking something up, letting go of it, and letting go where nothing is heard at all.
const LEARN: f32 = 0.012;
const LAPSE: f32 = 0.006;
const FADE: f32 = 0.001;
/// A town keeps a faith from this share on, until it falls below the second or another is ahead by the third.
const KEEP: f32 = 0.35;
const DROP: f32 = 0.25;
const AHEAD: f32 = 0.05;
/// What settlers bring along to a new town, and founders start with.
const SETTLED: f32 = 0.4;
const FOUNDED: f32 = 0.5;
/// How close pilgrims must come to a town hall, and how far they are willing to walk.
const DOORSTEP: f32 = 4.0;
const LONG_WALK: f32 = 110.0;
/// Ticks after which pilgrims who keep finding the gates shut give up.
const PATIENCE: u64 = 8 * MINUTE;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Creed {
    pub faith: Faith,
    pub tenets: [Tenet; TENETS],
    pub founder: CivId,
    /// The town where it was founded. Whoever holds it is its keeper.
    pub cradle: BuildingId,
}

impl Creed {
    fn asks(&self, t: Tenet) -> bool {
        self.tenets.contains(&t)
    }
}

type Shares = [f32; Faith::COUNT];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Flock {
    pub shares: Shares,
    /// What was heard at the last look.
    pub voices: Shares,
    pub keeps: Option<Faith>,
    /// When pilgrims last came by.
    pub visited: u64,
}

/// What comes to the keeper of a faith.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Letters {
    pub followers: u32,
    /// Per minute.
    pub gold: f32,
    pub culture: f32,
    /// Foreign towns that keep a faith of ours.
    pub towns: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Faiths {
    /// In the order they were founded.
    pub creeds: Vec<Creed>,
    /// By the id of the town hall.
    pub flocks: BTreeMap<u32, Flock>,
    /// What most people of each realm believe, and what each gets from afar. By realm, as of the last look.
    main: Vec<Option<Faith>>,
    letters: Vec<Letters>,
}

impl Faiths {
    pub fn creed(&self, f: Faith) -> Option<&Creed> {
        self.creeds.iter().find(|c| c.faith == f)
    }
    /// What most people of a realm believe.
    pub fn main(&self, c: usize) -> Option<Faith> {
        self.main.get(c).copied().flatten()
    }
    pub fn letters(&self, c: usize) -> Letters {
        self.letters.get(c).copied().unwrap_or_default()
    }
    pub fn kept_in(&self, town: BuildingId) -> Option<Faith> {
        self.flocks.get(&town.0).and_then(|f| f.keeps)
    }
    /// What keeping a faith does in a town.
    pub fn effects_in(&self, town: BuildingId) -> impl Iterator<Item = Effect> + '_ {
        (self.kept_in(town).and_then(|f| self.creed(f)).into_iter())
            .flat_map(|c| c.tenets.iter().flat_map(|t| t.def().effects.iter().copied()))
    }
}

/// A town during one look.
struct Pulpit {
    id: u32,
    owner: usize,
    at: Pos,
    /// How loudly it speaks, and for what.
    voice: f32,
    says: Option<Faith>,
    far: bool,
    /// Of its realm's people, how many live here.
    people: f32,
}

impl Sim {
    /// Once a tick. Does something every few seconds.
    pub(crate) fn faith_step(&mut self) {
        if self.tick.is_multiple_of(ECON_TICKS) {
            self.pilgrims_step();
        }
        if self.tick.is_multiple_of(BEAT) {
            let towns = self.pulpits();
            self.preach(&towns);
            self.count_flocks(&towns);
        }
    }

    pub(crate) fn fervent(&self, c: usize) -> bool {
        self.civs[c].life.stance == FaithStance::Fervour
    }

    /// Every finished town, with what its houses of worship say. Settles what new towns believe.
    fn pulpits(&mut self) -> Vec<Pulpit> {
        let mut towns: Vec<Pulpit> = (self.buildings.iter())
            .filter(|b| b.is_town() && b.done)
            .map(|b| {
                let owner = usize::from(b.owner.0);
                let lives = self.civs[owner].life.towns.get(&b.id.0).map_or(0.0, |t| t.share);
                Pulpit {
                    id: b.id.0,
                    owner,
                    at: b.center(),
                    voice: 0.0,
                    says: None,
                    far: false,
                    people: lives * self.civs[owner].pop as f32,
                }
            })
            .collect();
        // Ids are in order, as buildings are.
        let place = |towns: &[Pulpit], id: BuildingId| towns.binary_search_by_key(&id.0, |t| t.id).ok();
        let mut count = vec![(0u32, 0u32); towns.len()];
        for b in self.buildings.iter() {
            let holy = matches!(
                b.kind,
                BuildingKind::Shrine | BuildingKind::Temple | BuildingKind::GrandCathedral
            );
            if !holy || !b.operating() {
                continue;
            }
            let Some(i) = place(&towns, b.town) else { continue };
            let (shrines, temples) = &mut count[i];
            match b.kind {
                BuildingKind::Shrine if *shrines < SHRINE.1 => {
                    *shrines += 1;
                    towns[i].voice += SHRINE.0;
                }
                BuildingKind::Temple if *temples < TEMPLE.1 => {
                    *temples += 1;
                    towns[i].voice += TEMPLE.0;
                }
                BuildingKind::GrandCathedral => {
                    towns[i].voice += CATHEDRAL;
                    towns[i].far = true;
                }
                _ => {}
            }
        }
        self.faiths
            .flocks
            .retain(|id, _| place(&towns, BuildingId(*id)).is_some());
        for t in &mut towns {
            let main = self.faiths.main(t.owner);
            let flock = self.faiths.flocks.entry(t.id).or_insert_with(|| {
                let mut new = Flock::default();
                if let Some(f) = main {
                    new.shares[f.index()] = SETTLED;
                    new.keeps = Some(f);
                }
                new
            });
            let founded = (self.faiths.creeds.iter()).find(|c| usize::from(c.founder.0) == t.owner);
            let own = founded.map(|c| c.faith);
            let fervent = self.civs[t.owner].life.stance == FaithStance::Fervour;
            t.says = if fervent { own.or(main) } else { None }.or(flock.keeps).or(own);
            if let Some(c) = self.faiths.creeds.iter().find(|c| c.cradle.0 == t.id) {
                t.voice += CRADLE;
                t.says = Some(c.faith);
            }
        }
        towns
    }

    /// Everybody listens to everybody within earshot.
    fn preach(&mut self, towns: &[Pulpit]) {
        let mut heard: Vec<Shares> = vec![Shares::default(); towns.len()];
        let zeal: Vec<bool> = (0..self.civs.len()).map(|c| self.fervent(c)).collect();
        // Fervent realms close their ears a little to what comes from abroad.
        let ears = |from: &Pulpit, to: &Pulpit| {
            if from.owner != to.owner && zeal[to.owner] {
                0.5
            } else {
                1.0
            }
        };
        for (i, from) in towns.iter().enumerate() {
            let Some(creed) = from.says.and_then(|f| self.faiths.creed(f)) else {
                continue;
            };
            let f = creed.faith.index();
            let voice = from.voice * if zeal[from.owner] { 4.0 / 3.0 } else { 1.0 };
            if voice <= 0.0 {
                continue;
            }
            let (at_home, over_the_hill) = match (creed.asks(Tenet::WanderingFeet), creed.asks(Tenet::DeepRoots)) {
                (true, true) => (1.125, 0.4),
                (true, false) => (0.75, 1.0),
                (false, true) => (1.5, 0.4),
                _ => (1.0, 1.0),
            };
            heard[i][f] += voice * at_home;
            let reach = if from.far { FAR_EARSHOT } else { EARSHOT };
            for (k, to) in towns.iter().enumerate() {
                let d = from.at.dist(to.at);
                if k != i && d < reach {
                    heard[k][f] += voice * over_the_hill * NEIGHBOURLY * (1.0 - d / reach) * ears(from, to);
                }
            }
        }
        // Traders talk.
        let mut told: Vec<Shares> = vec![Shares::default(); towns.len()];
        for r in self.routes.iter() {
            let town = |id: BuildingId| {
                let b = self.buildings.get(id.0)?;
                towns.binary_search_by_key(&b.town.0, |t| t.id).ok()
            };
            let (Some(a), Some(b)) = (town(r.from), town(r.to)) else {
                continue;
            };
            for (from, to) in [(a, b), (b, a)] {
                let Some(creed) = towns[from].says.and_then(|f| self.faiths.creed(f)) else {
                    continue;
                };
                let far = if creed.asks(Tenet::WanderingFeet) { 2.0 } else { 1.0 };
                let v = (ROUTE + towns[from].voice * ROUTE_SHARE) * far * ears(&towns[from], &towns[to]);
                if a != b {
                    let t = &mut told[to][creed.faith.index()];
                    *t = (*t + v).min(ROUTES_MOST);
                }
            }
        }
        for (i, t) in towns.iter().enumerate() {
            let mut voices = heard[i];
            for (v, t) in voices.iter_mut().zip(told[i]) {
                *v += t;
            }
            let Some(flock) = self.faiths.flocks.get_mut(&t.id) else {
                continue;
            };
            let before = flock.keeps;
            flock.listen(voices);
            let now = flock.keeps;
            if now != before {
                self.converted(t, before, now);
            }
        }
    }

    /// A town has changed its mind.
    fn converted(&mut self, t: &Pulpit, before: Option<Faith>, now: Option<Faith>) {
        self.civs[t.owner].mods_dirty = true;
        let owner = CivId(t.owner as u16);
        let id = BuildingId(t.id);
        let (place, at) = (self.hall_name(id), self.buildings.get(t.id).map(|b| b.at));
        let Some(faith) = now else {
            let text = say!("{place} no longer sings the same song at the same time.", place);
            self.tell(owner, NoticeKind::Info, text, at);
            return;
        };
        let (name, saying) = (faith.word(), known(faith.def().saying, &[]));
        let text = if before.is_some() {
            say!(
                "{place} has changed its faith: {faith}. {saying}",
                place,
                faith = name,
                saying
            )
        } else {
            say!(
                "{place} has taken up a faith: {faith}. {saying}",
                place,
                faith = name,
                saying
            )
        };
        self.tell(owner, NoticeKind::Info, text, at);
        let keeper = self.faiths.creed(faith).and_then(|c| self.keeper(c));
        if let Some(k) = keeper.filter(|k| *k != owner && self.civs[usize::from(k.0)].met.contains(&owner.0)) {
            let text = say!(
                "A letter from {place}: they have taken up a new faith there, {faith}.",
                place,
                faith = faith.inside()
            );
            self.tell(k, NoticeKind::Good, text, at);
        }
    }

    /// Who believes what, and what they write home.
    fn count_flocks(&mut self, towns: &[Pulpit]) {
        let n = self.civs.len();
        let mut people: Vec<Shares> = vec![Shares::default(); n];
        let mut all = vec![0.0f32; n];
        for t in towns {
            let Some(flock) = self.faiths.flocks.get(&t.id) else {
                continue;
            };
            all[t.owner] += t.people;
            for (p, s) in people[t.owner].iter_mut().zip(flock.shares) {
                *p += s * t.people;
            }
        }
        self.faiths.main = (0..n)
            .map(|c| {
                let (i, most) = (people[c].iter().copied().enumerate()).max_by(|a, b| a.1.total_cmp(&b.1))?;
                (most > 0.0 && most >= all[c] * KEEP).then(|| Faith::ALL[i])
            })
            .collect();
        let mut letters = vec![Letters::default(); n];
        for creed in &self.faiths.creeds {
            let Some(k) = self.keeper(creed).map(|k| usize::from(k.0)) else {
                continue;
            };
            let f = creed.faith.index();
            let abroad: f32 = (0..n).filter(|c| *c != k).map(|c| people[c][f]).sum();
            letters[k].followers += abroad as u32;
            letters[k].towns += (towns.iter())
                .filter(|t| t.owner != k && self.faiths.kept_in(BuildingId(t.id)) == Some(creed.faith))
                .count() as u32;
        }
        for l in &mut letters {
            l.gold = (l.followers as f32 * LETTER_GOLD).min(LETTER_GOLD_MOST);
            l.culture = (l.followers as f32 * LETTER_CULTURE).min(LETTER_CULTURE_MOST);
        }
        self.faiths.letters = letters;
        self.forget_faiths(&people);
    }

    /// A faith whose founders are gone and that nobody follows any more is there to be founded again.
    fn forget_faiths(&mut self, people: &[Shares]) {
        let lost: Vec<Faith> = (self.faiths.creeds.iter())
            .filter(|c| self.civs[usize::from(c.founder.0)].fallen)
            .map(|c| c.faith)
            .filter(|f| !(self.faiths.flocks.values()).any(|k| k.keeps == Some(*f)))
            .filter(|f| people.iter().map(|p| p[f.index()]).sum::<f32>() < 5.0)
            .collect();
        for f in lost {
            self.faiths.creeds.retain(|c| c.faith != f);
            for k in self.faiths.flocks.values_mut() {
                k.shares[f.index()] = 0.0;
            }
            let text = say!(
                "A faith is no more: {faith}. The last who kept it have hung up the key. Somebody may find it.",
                faith = f.word()
            );
            self.chronicle(None, ChronicleKind::Faith, text);
        }
    }

    /// Whoever holds the place where a faith began. If that is no more, those who began it.
    pub(crate) fn keeper(&self, creed: &Creed) -> Option<CivId> {
        let cradle = self.buildings.get(creed.cradle.0).map(|b| b.owner);
        cradle.or_else(|| self.living(creed.founder).map(|_| creed.founder))
    }

    /// Culture it takes to found a faith now.
    fn faith_culture(&self) -> u32 {
        (FAITH_CULTURE + FAITH_CULTURE_MORE * self.faiths.creeds.len() as f32) as u32
    }

    /// The town whose shrine or temple a new faith would begin at: the one where most people live.
    /// Never one where another faith began: people there would go on singing the old song.
    fn birthplace(&self, c: usize) -> Result<BuildingId, CommandError> {
        let id = CivId(c as u16);
        let towns = &self.civs[c].life.towns;
        let holy = || {
            (self.buildings.iter())
                .filter(|b| {
                    b.owner == id && b.operating() && matches!(b.kind, BuildingKind::Shrine | BuildingKind::Temple)
                })
                .filter_map(|b| towns.get(&b.town.0).map(|t| (t.share, b.town)))
        };
        if holy().next().is_none() {
            return Err(Er::NeedsBuilding(BuildingKind::Shrine));
        }
        holy()
            .filter(|t| !self.faiths.creeds.iter().any(|k| k.cradle == t.1))
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|t| t.1)
            .ok_or(Er::CradleTaken)
    }

    /// What stands in the way of founding a faith, the fee aside.
    fn may_found(&self, c: usize) -> Result<BuildingId, CommandError> {
        if (self.faiths.creeds.iter()).any(|k| usize::from(k.founder.0) == c) {
            return Err(Er::HasFaith);
        }
        if self.faiths.creeds.len() >= Faith::COUNT {
            return Err(Er::NoFaithLeft);
        }
        let town = self.birthplace(c)?;
        let need = self.faith_culture();
        if (self.civs[c].culture as u32) < need {
            return Err(Er::NeedsCulture(need));
        }
        Ok(town)
    }

    pub(crate) fn found_faith(&mut self, c: usize, faith: Faith, tenets: [Tenet; TENETS]) -> Result<(), CommandError> {
        if tenets[0] == tenets[1] {
            return Err(Er::Invalid);
        }
        let town = self.may_found(c)?;
        if self.faiths.creed(faith).is_some() {
            return Err(Er::FaithTaken);
        }
        self.civs[c].pay(&[(Resource::Gold, FAITH_FEE)])?;
        let founder = CivId(c as u16);
        self.faiths.creeds.push(Creed {
            faith,
            tenets,
            founder,
            cradle: town,
        });
        let flock = self.faiths.flocks.entry(town.0).or_default();
        for s in &mut flock.shares {
            *s *= 1.0 - FOUNDED;
        }
        flock.shares[faith.index()] = FOUNDED;
        flock.keeps = Some(faith);
        self.civs[c].mods_dirty = true;
        self.civs[c].life.prestige += 10;
        let (place, name) = (self.hall_name(town), self.civs[c].name.clone());
        let text = say!(
            "{name} has founded a faith: {faith}. {saying}",
            name,
            faith = faith.word(),
            saying = known(faith.def().saying, &[])
        );
        self.notice(Audience::All, NoticeKind::Info, text, None);
        let at = self.buildings.get(town.0).map(|b| b.at);
        let text = say!(
            "The first service at {place} runs long, and nobody minds. Your shrines will do the rest.",
            place
        );
        self.tell(founder, NoticeKind::Good, text, at);
        self.chronicle(
            Some(founder),
            ChronicleKind::Faith,
            say!("{name} founded a faith: {faith}.", name, faith = faith.word()),
        );
        Ok(())
    }

    pub(crate) fn set_faith_stance(&mut self, c: usize, stance: FaithStance) -> Result<(), CommandError> {
        let now = self.tick;
        let life = &mut self.civs[c].life;
        if life.stance == stance {
            return Ok(());
        }
        if life.stance_until > now {
            return Err(Er::NotNow);
        }
        life.stance = stance;
        life.stance_until = now + u64::from(STANCE_SECS * TICKS_PER_SECOND);
        self.civs[c].mods_dirty = true;
        Ok(())
    }

    /// How a realm feels about the mix of beliefs at home: happiness.
    pub(crate) fn faith_mood(&self, c: usize) -> f32 {
        let Some(main) = self.faiths.main(c) else { return 0.0 };
        let mut shares = Shares::default();
        for (id, t) in &self.civs[c].life.towns {
            if let Some(k) = self.faiths.flocks.get(id) {
                for (s, v) in shares.iter_mut().zip(k.shares) {
                    *s += v * t.share;
                }
            }
        }
        let others = || (Faith::ALL.iter()).filter(|f| **f != main).map(|f| shares[f.index()]);
        match self.civs[c].life.stance {
            FaithStance::Tolerance => (others().filter(|s| *s >= 0.1).count() as f32 * 2.0).min(4.0),
            FaithStance::Fervour => -4.0 * others().sum::<f32>().min(1.0),
        }
    }

    /// What `you` believing what they do is worth in the eyes of `me`.
    pub(crate) fn faith_feeling(&self, me: CivId, you: CivId) -> f32 {
        let (a, b) = (usize::from(me.0), usize::from(you.0));
        let (Some(mine), Some(yours)) = (self.faiths.main(a), self.faiths.main(b)) else {
            return 0.0;
        };
        let fervent = self.fervent(b);
        if mine != yours {
            return if fervent { -10.0 } else { 0.0 };
        }
        let friends = self.faiths.creed(mine).is_some_and(|c| c.asks(Tenet::SwordsAtTheDoor));
        (10.0 + if fervent { 5.0 } else { 0.0 }) * if friends { 2.0 } else { 1.0 }
    }

    /// What followers abroad send home in one second.
    pub(crate) fn read_letters(&mut self, c: usize) {
        let l = self.faiths.letters(c);
        if l.followers == 0 {
            return;
        }
        let civ = &mut self.civs[c];
        civ.rates[Resource::Gold.index()] += l.gold;
        civ.gain(Resource::Gold, l.gold / 60.0);
        civ.culture_rate += l.culture;
        civ.culture += l.culture / 60.0;
    }

    // Pilgrims

    /// How many squads of pilgrims a realm can have on the road.
    pub(crate) fn pilgrim_limit(&self, civ: CivId) -> usize {
        (self.buildings.iter())
            .filter(|b| b.owner == civ && b.done && b.kind == BuildingKind::Temple)
            .count()
            * PILGRIMS_PER_TEMPLE
    }

    /// Pilgrims need no orders. Those with nothing else to do set out for a town in another realm.
    fn pilgrims_step(&mut self) {
        let ids: Vec<UnitId> = (self.units.iter())
            .filter(|u| u.kind == UnitKind::Pilgrim)
            .map(|u| u.id)
            .collect();
        for id in ids {
            let Some(i) = self.units.index(id.0) else { continue };
            let u = &self.units[i];
            let Some(civ) = u.owner else { continue };
            let host = (self.buildings.iter())
                .find(|b| {
                    b.is_town()
                        && b.done
                        && b.center().dist(u.pos) <= DOORSTEP
                        && b.owner != civ
                        && self.relation(civ, b.owner) != Relation::War
                })
                .map(|b| b.id);
            if let Some(town) = host {
                self.welcome(id, civ, town);
                continue;
            }
            // Whoever stands wedged between two houses is told to keep calm for ever, so the first try and the last do
            // not wait for that.
            let first = u.balked_until == 0;
            let last = !first && u.balked_until + PATIENCE < self.tick;
            let ready = first || last || self.tick >= u.calm_until;
            if ready && u.order == Order::Idle && u.path.is_empty() && u.want.is_none() {
                self.set_out(i, civ);
            }
        }
    }

    /// Picks a place worth walking to.
    fn set_out(&mut self, i: usize, civ: CivId) {
        let u = &self.units[i];
        let (who, pos, tried) = (u.mover(), u.pos, u.balked_until > 0);
        let c = usize::from(civ.0);
        if tried && u.balked_until + PATIENCE < self.tick {
            self.go_home(i, civ);
            return;
        }
        let faith = self.faiths.main(c);
        let cradle = faith.and_then(|f| self.faiths.creed(f)).map(|k| k.cradle);
        let now = self.tick;
        // One choir at a time.
        let bound: Vec<Pos> = (self.units.iter())
            .filter(|u| u.kind == UnitKind::Pilgrim && u.owner == Some(civ))
            .filter_map(|u| match u.order {
                Order::Move { to, .. } => Some(to),
                _ => None,
            })
            .collect();
        let mut places: Vec<(f32, u32, Pos)> = (self.civs[c].life.cloak.seen.keys())
            .filter_map(|id| self.buildings.get(*id))
            .filter(|b| b.is_town() && b.done && b.owner != civ && self.relation(civ, b.owner) != Relation::War)
            .filter_map(|b| {
                let d = b.center().dist(pos);
                let door = self.doorstep(who, pos, b)?;
                if d > LONG_WALK || !self.linked(who, pos.tile(), door.tile()) {
                    return None;
                }
                let flock = self.faiths.flocks.get(&b.id.0);
                let quiet = flock.is_none_or(|f| f.visited == 0 || f.visited + 6 * MINUTE < now);
                let news = flock.is_none_or(|f| f.keeps != faith);
                let worth = 30.0 - (d - 45.0).abs() * 0.5
                    + if Some(b.id) == cradle { 40.0 } else { 0.0 }
                    + if quiet { 30.0 } else { 0.0 }
                    - if bound.iter().any(|p| p.dist(door) < 4.0) {
                        25.0
                    } else {
                        0.0
                    }
                    + if news { 8.0 } else { 0.0 };
                Some((worth, b.id.0, door))
            })
            .collect();
        places.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        self.units[i].calm_until = now + 30 * u64::from(TICKS_PER_SECOND);
        if !tried {
            self.units[i].balked_until = now;
        }
        // If the best place could not be reached, try the next one.
        let turn = if tried { (now / MINUTE) as usize } else { 0 };
        let Some(&(_, _, to)) = places.get(turn % places.len().clamp(1, 3)) else {
            if tried {
                self.go_home(i, civ);
                return;
            }
            // Time enough to put them on a ship.
            self.units[i].calm_until = now + MINUTE;
            let text = say!(
                "Your pilgrims know of no town in another realm that they could walk to. They will wait a minute, and then go home."
            );
            self.tell(civ, NoticeKind::Info, text, Some(pos.tile()));
            return;
        };
        self.units[i].order = Order::Move { to, attack: false };
        self.send(i, to);
    }

    /// Where pilgrims from `pos` would stand to be let in: beside the hall, in front of it if there is room.
    fn doorstep(&self, who: naval::Mover, pos: Pos, b: &Building) -> Option<Pos> {
        let front = Pos::new(b.center().x, b.center().y + 2.6);
        let beside = (self.land.edge(b.at, b.size()))
            .filter(|t| self.step_cost(who, *t).is_some() && self.linked(who, pos.tile(), *t))
            .map(TilePos::center)
            .min_by(|a, b| a.dist(front).total_cmp(&b.dist(front)));
        // With every side built up, whatever is left within a shout.
        beside.or_else(|| {
            self.open_spot(who, front)
                .filter(|p| p.dist(b.center()) < DOORSTEP - 0.5)
        })
    }

    /// Pilgrims who found no way anywhere become citizens again, and give back the sandwiches.
    fn go_home(&mut self, i: usize, civ: CivId) {
        let (id, at) = (self.units[i].id, self.units[i].pos.tile());
        if let Some(u) = self.units.remove(id.0) {
            self.folk.end(&u, Fate::Dismissed, u.crew());
        }
        let text = say!("Your pilgrims have given up and gone home. The sandwiches are back in the pantry.");
        self.tell(civ, NoticeKind::Info, text, Some(at));
        let def = UnitKind::Pilgrim.def();
        let me = &mut self.civs[usize::from(civ.0)];
        me.pop += def.pop;
        me.refund(def.cost, 1.0);
    }

    /// Pilgrims have arrived: they are fed, they sing, and a little of what they believe stays behind.
    fn welcome(&mut self, unit: UnitId, civ: CivId, town: BuildingId) {
        let Some(b) = self.buildings.get(town.0) else { return };
        let (host, at, center) = (b.owner, b.at, b.center());
        let c = usize::from(civ.0);
        let faith = self.faiths.main(c);
        let creed = faith.and_then(|f| self.faiths.creed(f)).cloned();
        let far = self.capital(civ).map_or(0.0, |h| h.center().dist(center)).min(90.0);
        let now = self.tick;
        let zeal = self.fervent(usize::from(host.0));
        let flock = self.faiths.flocks.entry(town.0).or_default();
        let crowded = flock.visited > 0 && flock.visited + 4 * MINUTE > now;
        flock.visited = now;
        if let Some(k) = &creed {
            let push = 0.06
                * if k.asks(Tenet::WanderingFeet) { 2.0 } else { 1.0 }
                * if zeal { 0.5 } else { 1.0 }
                * if crowded { 0.5 } else { 1.0 };
            flock.shares[k.faith.index()] += push;
            flock.settle();
        }
        let holy = creed.is_some_and(|k| k.cradle == town);
        let times = if holy { 1.5 } else { 1.0 } * if crowded { 0.5 } else { 1.0 };
        let gold = ((14.0 + far * 0.4) * times * mult(self.civs[c].mods.trade)).round();
        let culture = ((10.0 + far * 0.25) * times).round();
        if let Some(u) = self.units.remove(unit.0) {
            self.folk.end(&u, Fate::Dismissed, u.crew());
        }
        self.civs[c].pop += UnitKind::Pilgrim.def().pop;
        self.civs[c].gain(Resource::Gold, gold);
        self.add_culture(c, culture);
        self.civs[usize::from(host.0)].gain(Resource::Gold, 5.0);
        self.shift_opinion(host, civ, 2.0);
        let fx = Fx::Coins {
            at: center,
            amount: gold as u32,
        };
        self.fx(center, fx);
        let place = self.hall_name(town);
        let text = match (holy, crowded) {
            (true, _) => say!(
                "Your pilgrims have been to {place}. They have seen where it all began, and bought the mug: +{gold} gold, +{culture} culture.",
                place,
                gold,
                culture
            ),
            (_, true) => say!(
                "Your pilgrims have been to {place}. The inns were full, and they slept in a boat: +{gold} gold, +{culture} culture.",
                place,
                gold,
                culture
            ),
            _ => say!(
                "Your pilgrims have been to {place}. They sang, were fed, and sang again: +{gold} gold, +{culture} culture.",
                place,
                gold,
                culture
            ),
        };
        self.tell(civ, NoticeKind::Good, text, Some(at));
        let text = say!(
            "Pilgrims from {name} have come to {place}, eaten well and paid for it.",
            name = self.civs[c].name,
            place
        );
        self.nag(host, Nag::Pilgrims, 240, NoticeKind::Info, text, Some(at));
    }

    // Views

    pub(crate) fn faith_view(&self, c: usize) -> FaithView {
        let me = CivId(c as u16);
        let civ = &self.civs[c];
        let left = |until: u64| until.saturating_sub(self.tick).min(u64::from(u32::MAX)) as u32;
        let known = |o: CivId| o == me || civ.met.contains(&o.0);
        let creeds = (self.faiths.creeds.iter())
            .map(|k| {
                let mut towns = 0;
                let mut followers = 0.0;
                for (id, flock) in &self.faiths.flocks {
                    towns += u16::from(flock.keeps == Some(k.faith));
                    if let Some(o) = self.buildings.get(*id).map(|b| &self.civs[usize::from(b.owner.0)]) {
                        let share = o.life.towns.get(id).map_or(0.0, |t| t.share);
                        followers += flock.shares[k.faith.index()] * share * o.pop as f32;
                    }
                }
                let cradle = self.buildings.get(k.cradle.0).filter(|b| known(b.owner));
                CreedView {
                    faith: k.faith,
                    tenets: k.tenets,
                    founder: k.founder,
                    keeper: self.keeper(k),
                    cradle: cradle.and_then(|b| b.name.clone()).unwrap_or_default(),
                    towns,
                    followers: followers as u32,
                }
            })
            .collect();
        let towns = (civ.life.towns.keys())
            .filter_map(|id| self.faiths.flocks.get(id).map(|f| (id, f)))
            .map(|(id, f)| FlockView {
                town: BuildingId(*id),
                keeps: f.keeps,
                shares: (ranked(&f.shares).into_iter())
                    .map(|(f, s)| (f, (s * 100.0).round() as u8))
                    .filter(|s| s.1 > 0)
                    .collect(),
                voices: (ranked(&f.voices).into_iter())
                    .map(|(f, v)| (f, (v * 10.0).round() / 10.0))
                    .collect(),
            })
            .collect();
        let l = self.faiths.letters(c);
        FaithView {
            creeds,
            towns,
            ours: self.faiths.main(c),
            founded: (self.faiths.creeds.iter()).find(|k| k.founder == me).map(|k| k.faith),
            stance: Some(civ.life.stance),
            stance_wait: left(civ.life.stance_until),
            need_culture: self.faith_culture(),
            fee: FAITH_FEE as u32,
            refusal: self.may_found(c).err(),
            abroad: l.followers,
            letters: (l.gold, l.culture),
        }
    }
}

/// Faiths with any share at all, largest first.
fn ranked(of: &Shares) -> Vec<(Faith, f32)> {
    let mut all: Vec<(Faith, f32)> = (Faith::ALL.iter().map(|f| (*f, of[f.index()])))
        .filter(|s| s.1 >= 0.005)
        .collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    all
}

impl Flock {
    /// One beat of drifting towards what is being said.
    fn listen(&mut self, voices: Shares) {
        let total: f32 = voices.iter().sum();
        for (s, v) in self.shares.iter_mut().zip(voices) {
            let goal = v / (total + DOUBT);
            let down = if total > 0.0 { LAPSE } else { FADE };
            *s = (*s + (goal - *s).clamp(-down, LEARN)).clamp(0.0, 1.0);
        }
        self.voices = voices;
        self.settle();
    }

    /// Nobody believes more than everything, and the town keeps what most of it follows.
    fn settle(&mut self) {
        let sum: f32 = self.shares.iter().sum();
        if sum > 1.0 {
            for s in &mut self.shares {
                *s /= sum;
            }
        }
        let best = (Faith::ALL.iter().copied()).reduce(|a, b| {
            if self.shares[b.index()] > self.shares[a.index()] {
                b
            } else {
                a
            }
        });
        let of = |f: Faith| self.shares[f.index()];
        self.keeps = match (self.keeps, best) {
            (Some(k), Some(b)) if of(b) >= KEEP && of(b) > of(k) + AHEAD => Some(b),
            (Some(k), _) if of(k) >= DROP => Some(k),
            (_, Some(b)) if of(b) >= KEEP => Some(b),
            _ => None,
        };
    }
}
