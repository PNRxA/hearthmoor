//! The people behind the population.
//!
//! The economy counts citizens and settles how many live in each house, work in each workshop and march with each squad.
//! Those numbers stay the only authority. Here every one of them is somebody: a few bytes with a name, a birthday, a home,
//! a job, a family and a handful of pages about what has happened to them. Every few seconds each realm's register is
//! brought back in line with the numbers, which is when people are born, arrive, move, marry, change jobs and die.
//! Whatever can be worked out from a number and the state of the world is not kept: looks, temperament, how long somebody
//! will live, what they believe and what they think.
//!
//! | module | job |
//! |---|---|
//! | `years` | births, arrivals, weddings, funerals |
//! | `places` | who lives and works where, and who marches |
//! | `fame` | what makes the news, notables, stones, feuds and dilemmas about people |
//! | `mind` | thoughts |
//! | `paper` | the gazette |
//! | `look` | what players get to see |
//! | `road` | heroes, as far as they are people like others |
//!
//! Dice are rolled with a generator of its own, so that nothing here changes the rest of the world by accident. The only
//! things that reach outside are the small effects of notables, the governors and agents some of them become, and the
//! dilemmas about them.

use crate::rng::Rng;
use crate::*;

mod fame;
mod look;
mod mind;
mod paper;
mod places;
mod road;
mod years;

#[cfg(test)]
mod tests;

pub(crate) use fame::{Bond, Item, Office, Seen, Stone, Volunteer};
pub(crate) use road::Ending;

/// Ticks between two looks at the register of a realm.
const BEAT: u64 = 4 * ECON_TICKS;
const DAYS_PER_BIRTHDAY: i32 = (TICKS_PER_BIRTHDAY / TICKS_PER_DAY) as i32;
/// Pages kept of an ordinary life, and of one that somebody follows.
const PAGES: usize = 6;
const PAGES_KNOWN: usize = 14;

/// A name in one number: places in the tables of `hm-content`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Name(u32);

impl Name {
    fn new(culture: Culture, woman: bool, given: u8, family: u8) -> Self {
        Self(u32::from(family) | u32::from(given) << 8 | u32::from(woman) << 16 | (culture.index() as u32) << 17)
    }
    fn culture(self) -> Culture {
        Culture::from_index((self.0 >> 17) as usize).unwrap_or(Culture::Aldermoor)
    }
    fn woman(self) -> bool {
        self.0 >> 16 & 1 == 1
    }
    fn family_name(self) -> &'static str {
        let all = self.culture().names().families;
        all[(self.0 & 255) as usize % all.len()]
    }
    /// Same family name, whoever they are.
    fn same_family(self, o: Self) -> bool {
        (self.0 & 255, self.0 >> 17) == (o.0 & 255, o.0 >> 17)
    }
    fn text(self) -> String {
        let n = self.culture().names();
        let given = if self.woman() { n.women } else { n.men };
        let given = given[(self.0 >> 8 & 255) as usize % given.len()];
        [given, " ", self.family_name()].concat()
    }
}

/// What somebody does all day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Duty {
    #[default]
    Free,
    /// At this building.
    Work(u32),
    /// With this squad, and not at home.
    March(u32),
    Govern,
    /// Nobody knows.
    Errands,
    /// A hero of the realm, wherever they are. They keep their bed at home.
    Hero,
}

/// One entry in the story of a life. What `with` means depends on the chapter: a name, a building, a unit or a fame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Page {
    pub what: Chapter,
    pub day: u32,
    pub with: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Person {
    pub id: u32,
    pub name: Name,
    /// Index into [`LOOKS`].
    pub look: u8,
    /// Day of birth, before the beginning of the world for most.
    pub born: i32,
    /// The building they live in, 0 for none.
    pub home: u32,
    pub duty: Duty,
    /// 0 for none.
    pub partner: u32,
    pub parents: [u32; 2],
    pub tale: Vec<Page>,
}

/// Repeatable dice for whatever is not worth keeping.
fn mix(a: u32, b: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca77) ^ 0x1656_67b1;
    x = (x ^ x >> 15).wrapping_mul(0xc2b2_ae3d);
    x = (x ^ x >> 13).wrapping_mul(0x27d4_eb2f);
    x ^ x >> 16
}
/// 0..1
fn mixf(a: u32, b: u32) -> f32 {
    (mix(a, b) >> 8) as f32 / (1u32 << 24) as f32
}

impl Person {
    fn age(&self, day: i32) -> u32 {
        ((day - self.born) / DAYS_PER_BIRTHDAY).max(0) as u32
    }
    fn grown(&self, day: i32) -> bool {
        self.age(day) >= GROWN_UP
    }
    pub fn nature(&self) -> Nature {
        Nature::ALL[mix(self.id, 1) as usize % Nature::COUNT]
    }
    /// How old they will get if nothing happens to them.
    fn span(&self) -> u32 {
        58 + (mixf(self.id, 2) * 22.0 + mixf(self.id, 3) * 20.0) as u32
    }
    fn away(&self) -> bool {
        matches!(self.duty, Duty::March(_))
    }
    /// Those who have something better to do than what the numbers ask for.
    fn in_office(&self) -> bool {
        matches!(self.duty, Duty::Govern | Duty::Errands | Duty::Hero)
    }
    /// What they were called to, if they are or were a hero.
    pub fn calling(&self) -> Option<Calling> {
        self.page(Chapter::TookToRoad)
            .and_then(|p| Calling::from_index(p.with as usize))
    }
    fn single(&self) -> bool {
        self.partner == 0
    }
    /// Close family, whatever the direction.
    fn kin_of(&self, o: &Person) -> bool {
        self.partner == o.id
            || self.parents.contains(&o.id)
            || o.parents.contains(&self.id)
            || (self.parents.iter()).any(|p| *p != 0 && o.parents.contains(p))
    }
    fn write(&mut self, what: Chapter, day: i32, with: u32, keep: usize) {
        self.tale.push(Page {
            what,
            day: day.max(0) as u32,
            with,
        });
        if self.tale.len() > keep {
            // How it began always stays. Of the rest, the oldest of what matters least goes.
            let i = (1..self.tale.len() - 1).min_by_key(|i| (gravity(self.tale[*i].what), *i));
            self.tale.remove(i.unwrap_or(0));
        }
    }
    fn page(&self, what: Chapter) -> Option<&Page> {
        self.tale.iter().rev().find(|p| p.what == what)
    }
    fn wrote_since(&self, what: Chapter, day: i32) -> bool {
        self.page(what).is_some_and(|p| p.day as i32 >= day)
    }
}

/// How much a page means in the long run.
fn gravity(c: Chapter) -> u8 {
    use Chapter::*;
    match c {
        Feasted | HelpsOut | SawWonder => 0,
        Moved | TookWork | MadeFriends | SavedRow | Turned => 1,
        MovedUp | FellOut | MadeUp | Sick | Hungry | HadChild => 2,
        CameHome | Enlisted | Wounded | BurntOut | LostParent | Captured | Settled => 3,
        // The calling of a hero is read from it as long as they live, and on their stone.
        TookToRoad => 5,
        _ => 4,
    }
}

/// Numbers for the bottom of the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Tally {
    pub born: u16,
    pub wed: u16,
    pub died: u16,
    pub came: u16,
}

/// A squad as the register knows it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Squad {
    pub kind: UnitKind,
    /// Lowest strength since it was last whole, and as of the last look.
    pub worst: f32,
    pub hp: f32,
}

/// How a squad came to its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Fate {
    Fell,
    /// Sent home, or gone without asking.
    Dismissed,
    /// Its people live in a town of their own now.
    Settled,
}

/// A squad that is no more, noted down as it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Ended {
    pub unit: u32,
    pub fate: Fate,
    /// How many of its people the economy counts as citizens again.
    pub back: u32,
}

/// Everybody in one realm, and what is said about them.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Register {
    /// Sorted by id.
    pub people: Vec<Person>,
    /// Homes as of the last look, with their tier.
    pub houses: BTreeMap<u32, u8>,
    pub squads: BTreeMap<u32, Squad>,
    /// Squads that have come to an end since the last look.
    pub ended: Vec<Ended>,
    /// Living notables: who, what for, and since which day.
    pub famous: Vec<(u32, Fame, u32)>,
    pub next_fame: u64,
    pub stones: Vec<Stone>,
    /// Stones anywhere, as this realm last saw them.
    pub met: Vec<Stone>,
    /// Those whose lives the ruler follows.
    pub pins: Vec<u32>,
    pub bonds: Vec<Bond>,
    pub next_bond: u64,
    pub seen: Seen,
    /// Buildings that were destroyed rather than taken down since the last look.
    pub ruined: Vec<u32>,
    /// A child in a basket is waiting for a place in the register: 1 at the hall, 2 with a family.
    pub basket: u8,
    pub news: Vec<Item>,
    pub tally: Tally,
    /// Which wording was used last, by table.
    pub said: BTreeMap<u8, u8>,
    pub masthead: Option<u8>,
    pub issue: u16,
    pub gazettes: Vec<GazetteView>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Folk {
    pub rng: Rng,
    pub next: u32,
    /// By realm.
    pub realms: Vec<Register>,
}

/// Something to tell the ruler once the books are closed.
type Word = (NoticeKind, String, Option<TilePos>);

/// What one look at a realm works with: the register taken out of the world, dice, and the date.
struct Desk<'a> {
    r: Register,
    rng: Rng,
    next: &'a mut u32,
    day: i32,
    now: u64,
    out: Vec<Word>,
    /// Lines for the chronicle.
    book: Vec<String>,
}

impl Folk {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed ^ 0x666f_6c6b),
            next: 1,
            realms: Vec::new(),
        }
    }
    /// Whether everything that is looked up by order is in order.
    pub fn check(&self, civs: usize) -> bool {
        let sorted = |r: &Register| r.people.is_sorted_by_key(|p| p.id) && r.people.iter().all(|p| !p.tale.is_empty());
        self.realms.len() <= civs && self.realms.iter().all(sorted)
    }
    pub fn realm(&self, c: usize) -> Option<&Register> {
        self.realms.get(c)
    }
    /// A building was lost to fire or force.
    pub fn lose(&mut self, owner: CivId, id: BuildingId) {
        if let Some(r) = self.realms.get_mut(usize::from(owner.0)) {
            r.ruined.push(id.0);
        }
    }
    /// A squad is no more, nor is anybody aboard. `back` of them are citizens again.
    pub fn end(&mut self, u: &Unit, fate: Fate, mut back: u32) {
        let Some(r) = u.owner.and_then(|o| self.realms.get_mut(usize::from(o.0))) else {
            return;
        };
        let mut all = u.crew();
        for s in std::iter::once(u).chain(&u.cargo) {
            let crew = s.def().pop;
            if crew > 0 {
                // To each squad its share.
                let n = (back * crew).div_ceil(all).min(back);
                r.ended.push(Ended {
                    unit: s.id.0,
                    fate,
                    back: n,
                });
                (back, all) = (back - n, all - crew);
            }
        }
    }
    /// Something has been made. Only tools are counted.
    pub fn made(&mut self, c: usize, goods: &[Amount]) {
        for (_, n) in goods.iter().filter(|g| g.0 == Resource::Tools) {
            if let Some(r) = self.realms.get_mut(c) {
                r.seen.tools += n;
            }
        }
    }
    /// What the famous do for their realm.
    pub fn effects(&self, c: usize) -> impl Iterator<Item = Effect> + '_ {
        let famous = self.realms.get(c).into_iter().flat_map(|r| &r.famous);
        famous
            .take(FAMOUS_AT_WORK)
            .flat_map(|f| f.1.def().effects.iter().copied())
    }
}

impl Register {
    pub fn index(&self, id: u32) -> Option<usize> {
        self.people.binary_search_by_key(&id, |p| p.id).ok()
    }
    pub fn get(&self, id: u32) -> Option<&Person> {
        self.index(id).map(|i| &self.people[i])
    }
    fn get_mut(&mut self, id: u32) -> Option<&mut Person> {
        self.index(id).map(|i| &mut self.people[i])
    }
    fn admit(&mut self, p: Person) {
        match self.people.binary_search_by_key(&p.id, |q| q.id) {
            Ok(_) => {}
            Err(i) => self.people.insert(i, p),
        }
    }
    pub fn is_famous(&self, id: u32) -> bool {
        self.famous.iter().any(|f| f.0 == id)
    }
    fn pages(&self, id: u32) -> usize {
        let hero = self.get(id).is_some_and(|p| p.duty == Duty::Hero);
        if hero || self.is_famous(id) || self.pins.contains(&id) {
            PAGES_KNOWN
        } else {
            PAGES
        }
    }
    /// The next wording from a table, never the one used last.
    fn turn(&mut self, table: u8, n: usize, dice: u32) -> usize {
        let last = self.said.get(&table).map(|v| usize::from(*v));
        let i = match last {
            Some(l) if n > 1 => {
                let k = dice as usize % (n - 1);
                if k >= l { k + 1 } else { k }
            }
            _ => dice as usize % n.max(1),
        };
        self.said.insert(table, i as u8);
        i
    }
}

impl Desk<'_> {
    /// Adds a page to somebody's story, and tells the ruler if they follow it.
    fn write(&mut self, id: u32, what: Chapter, with: u32) {
        let (day, keep) = (self.day, self.r.pages(id));
        let Some(p) = self.r.get_mut(id) else { return };
        p.write(what, day, with, keep);
        if self.r.pins.contains(&id) {
            let Some(p) = self.r.get(id) else { return };
            let last = p.tale.len() - 1;
            let what = look::page_text(p, last);
            let text = fill(PIN_NEWS, &[("name", &p.name.text()), ("what", &what)]);
            self.out.push((NoticeKind::Info, text, None));
        }
    }
    fn news(&mut self, what: News, who: &str, other: &str, thing: &str, town: &str, n: u32) {
        self.r.report(Item::new(what, who, other, thing, town, n));
    }
}

impl Sim {
    pub(crate) fn folk_step(&mut self) {
        while self.folk.realms.len() < self.civs.len() {
            self.folk.realms.push(Register::default());
        }
        for c in 0..self.civs.len() {
            // Between two seconds of the economy, which is when its numbers agree with each other.
            if (self.tick + c as u64 * 7).is_multiple_of(BEAT) {
                self.tend(c);
            }
        }
    }

    pub(crate) fn day(&self) -> i32 {
        (self.tick / TICKS_PER_DAY) as i32
    }

    /// Brings the register of a realm in line with the world.
    fn tend(&mut self, c: usize) {
        if self.civs[c].fallen {
            let r = &mut self.folk.realms[c];
            if !r.people.is_empty() {
                // They have taken to the roads. The stones stay.
                *r = Register {
                    stones: std::mem::take(&mut r.stones),
                    ..Register::default()
                };
            }
            return;
        }
        let map = self.survey(c);
        let mut next = self.folk.next;
        let mut d = Desk {
            r: std::mem::take(&mut self.folk.realms[c]),
            rng: self.folk.rng.clone(),
            next: &mut next,
            day: self.day(),
            now: self.tick,
            out: Vec::new(),
            book: Vec::new(),
        };
        self.headcount(c, &map, &mut d);
        self.house(&map, &mut d);
        self.employ(c, &map, &mut d);
        self.watch(c, &map, &mut d);
        self.note_stones(c, &mut d);
        self.mingle(c, &map, &mut d);
        if self.tick / TICKS_PER_SEASON != (self.tick - self.tick.min(BEAT)) / TICKS_PER_SEASON {
            self.press(c, &mut d);
        }
        let Desk { r, rng, out, book, .. } = d;
        self.folk.realms[c] = r;
        self.folk.rng = rng;
        self.folk.next = next;
        self.civs[c].mods_dirty |= std::mem::take(&mut self.folk.realms[c].seen.stirred);
        for (kind, text, at) in out {
            self.tell(CivId(c as u16), kind, text, at);
        }
        self.enter(c, book);
        self.vacate(c);
    }

    /// Writes about people into the chronicle, if somebody is there to read it. Nobody else ever sees these lines.
    fn enter(&mut self, c: usize, book: Vec<String>) {
        if self.civs[c].controller != Controller::Ai {
            for line in book {
                self.chronicle(Some(CivId(c as u16)), ChronicleKind::People, line);
            }
        }
    }

    pub(crate) fn follow(&mut self, c: usize, id: PersonId, on: bool) -> Result<(), CommandError> {
        let r = self.folk.realms.get_mut(c).ok_or(CommandError::Gone)?;
        r.pins.retain(|p| *p != id.0);
        if !on {
            return Ok(());
        }
        if r.get(id.0).is_none() {
            return Err(CommandError::Gone);
        }
        if r.pins.len() >= PINS_MOST {
            return Err(CommandError::LimitReached);
        }
        r.pins.push(id.0);
        Ok(())
    }
}
