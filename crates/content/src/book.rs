//! What mods and players' own scenarios make of the tables: a [`Book`] of definitions for one world.
//!
//! The book that is open belongs to the thread, because a world runs on one thread. The server opens it on the thread of its game
//! loop, the client on the main thread while it is connected. Two worlds in one process, on two threads or taking turns on one, never
//! see each other's book. Books are never changed once they are on the shelf, and never thrown away, so what `def()` returns may
//! be kept for ever. That is why there is a [`BUDGET`].

use crate::{
    BuildingDef, BuildingKind, Culture, Dilemma, DilemmaDef, Effect, NameDef, Scenario, ScenarioDef, Tale, UnitDef,
    UnitKind,
};
use std::{
    cell::Cell,
    collections::BTreeMap,
    marker::PhantomData,
    sync::{Mutex, PoisonError},
};

/// A hash of everything a book was made from. [`PLAIN`] is the game as it comes.
pub type Fingerprint = [u8; 32];
pub const PLAIN: Fingerprint = [0; 32];

/// Bytes that all books of one run of the game may take up together.
pub const BUDGET: usize = 64 * 1024 * 1024;

/// A passing state of the realm that a story may bring about.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    /// As it appears among the reasons for happiness.
    pub name: &'static str,
    pub effects: &'static [Effect],
}

/// Every definition that can differ between worlds, indexed by kind, spare places included.
pub struct Book {
    pub fingerprint: Fingerprint,
    pub buildings: Vec<(&'static str, BuildingDef)>,
    pub units: Vec<(&'static str, UnitDef)>,
    pub dilemmas: Vec<(&'static str, DilemmaDef)>,
    pub scenarios: Vec<(&'static str, ScenarioDef)>,
    /// By [`Dilemma::spare_index`]: when added stories come up, and what their answers do.
    pub tales: Vec<Tale>,
    /// Stories of the game that are not told here.
    pub untold: Vec<Dilemma>,
    pub moods: Vec<Mood>,
    /// By culture.
    pub names: Vec<NameDef>,
    pub towns: Vec<&'static [&'static str]>,
    /// How many spare places are in use. They are filled from the first on.
    pub added_buildings: usize,
    pub added_units: usize,
    /// By added building: computer realms put up one for every so many citizens. 0 is never.
    pub wanted: Vec<u32>,
}

impl Book {
    /// The game as it comes, to start from.
    pub fn plain() -> Self {
        Self {
            fingerprint: PLAIN,
            buildings: BuildingKind::every().map(|k| (k.usual_name(), *k.usual())).collect(),
            units: UnitKind::every().map(|k| (k.usual_name(), *k.usual())).collect(),
            dilemmas: Dilemma::every().map(|k| (k.usual_name(), *k.usual())).collect(),
            scenarios: Scenario::every().map(|k| (k.usual_name(), *k.usual())).collect(),
            tales: Vec::new(),
            untold: Vec::new(),
            moods: Vec::new(),
            names: Culture::ALL.iter().map(|c| *c.usual_names()).collect(),
            towns: Culture::ALL.iter().map(|c| c.def().town_names).collect(),
            added_buildings: 0,
            added_units: 0,
            wanted: Vec::new(),
        }
    }
    fn complete(&self) -> bool {
        self.buildings.len() == BuildingKind::COUNT
            && self.units.len() == UnitKind::COUNT
            && self.dilemmas.len() == Dilemma::COUNT
            && self.scenarios.len() == Scenario::COUNT
            && self.names.len() == Culture::COUNT
            && self.towns.len() == Culture::COUNT
            && self.tales.len() <= Dilemma::SPARE.len()
            && self.added_buildings <= BuildingKind::SPARE.len()
            && self.added_units <= UnitKind::SPARE.len()
    }
}

struct Shelf {
    books: BTreeMap<Fingerprint, &'static Book>,
    used: usize,
}

static SHELF: Mutex<Shelf> = Mutex::new(Shelf {
    books: BTreeMap::new(),
    used: 0,
});

thread_local! {
    static OPEN: Cell<Option<&'static Book>> = const { Cell::new(None) };
}

/// The shelf is full.
#[derive(Debug, PartialEq, Eq)]
pub struct Full;

/// A finished book with this fingerprint.
pub fn find(fingerprint: &Fingerprint) -> Option<&'static Book> {
    let shelf = SHELF.lock().unwrap_or_else(PoisonError::into_inner);
    shelf.books.get(fingerprint).copied()
}

/// Whether another book of about `bytes` still fits. Ask before the texts in it are made to last.
pub fn has_room(bytes: usize) -> bool {
    let shelf = SHELF.lock().unwrap_or_else(PoisonError::into_inner);
    shelf.used.saturating_add(bytes) <= BUDGET
}

/// Puts a finished book on the shelf for good. `bytes` is about what it takes up, its texts included.
/// If there is one with this fingerprint already, that one is returned.
pub fn shelve(book: Book, bytes: usize) -> Result<&'static Book, Full> {
    assert!(book.complete(), "a book has an entry for every kind");
    let mut shelf = SHELF.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(b) = shelf.books.get(&book.fingerprint) {
        return Ok(b);
    }
    if shelf.used.saturating_add(bytes) > BUDGET {
        return Err(Full);
    }
    let book: &'static Book = Box::leak(Box::new(book));
    shelf.used += bytes;
    shelf.books.insert(book.fingerprint, book);
    Ok(book)
}

/// The book that is open on this thread. `None` is the game as it comes.
#[inline]
pub fn open() -> Option<&'static Book> {
    OPEN.get()
}

/// Which book is open on this thread.
pub fn fingerprint() -> Fingerprint {
    open().map_or(PLAIN, |b| b.fingerprint)
}

/// Opens a book on this thread, or closes the one that is open.
pub fn turn_to(book: Option<&'static Book>) {
    OPEN.set(book);
}

/// Opens a book until the returned bookmark is dropped, which goes back to the one before.
#[must_use]
pub fn borrow(book: Option<&'static Book>) -> Bookmark {
    Bookmark {
        before: OPEN.replace(book),
        _here: PhantomData,
    }
}

pub struct Bookmark {
    before: Option<&'static Book>,
    /// It means nothing on another thread.
    _here: PhantomData<*const ()>,
}

impl Drop for Bookmark {
    fn drop(&mut self) {
        OPEN.set(self.before);
    }
}

impl BuildingKind {
    /// Every kind there is in this world.
    pub fn in_play() -> impl DoubleEndedIterator<Item = Self> + Clone {
        let added = open().map_or(0, |b| b.added_buildings);
        Self::ALL.iter().chain(&Self::SPARE[..added]).copied()
    }
    /// For added ones: how many citizens a computer realm has for each of these. 0 is never.
    pub fn wanted(self) -> u32 {
        let i = self.spare_index();
        i.zip(open()).and_then(|(i, b)| b.wanted.get(i).copied()).unwrap_or(0)
    }
    /// False for a spare place that nobody has filled.
    pub fn exists(self) -> bool {
        (self.spare_index()).is_none_or(|i| open().is_some_and(|b| i < b.added_buildings))
    }
}

impl UnitKind {
    /// Every kind there is in this world.
    pub fn in_play() -> impl DoubleEndedIterator<Item = Self> + Clone {
        let added = open().map_or(0, |b| b.added_units);
        Self::ALL.iter().chain(&Self::SPARE[..added]).copied()
    }
    pub fn exists(self) -> bool {
        (self.spare_index()).is_none_or(|i| open().is_some_and(|b| i < b.added_units))
    }
}

impl Dilemma {
    /// Every story there is in this world, those that are not told included.
    pub fn in_play() -> impl DoubleEndedIterator<Item = Self> + Clone {
        let added = open().map_or(0, |b| b.tales.len());
        Self::ALL.iter().chain(&Self::SPARE[..added]).copied()
    }
    pub fn exists(self) -> bool {
        self.spare_index().is_none_or(|_| self.tale().is_some())
    }
    /// For added stories: when they come up and what their answers do.
    pub fn tale(self) -> Option<&'static Tale> {
        open()?.tales.get(self.spare_index()?)
    }
    /// Whether a mod has taken it out.
    pub fn is_untold(self) -> bool {
        open().is_some_and(|b| b.untold.contains(&self))
    }
}

impl Scenario {
    /// Every scenario there is in this world: those of the game, and the one that somebody made, if it is played here.
    pub fn in_play() -> impl DoubleEndedIterator<Item = Self> + Clone {
        let added = open().is_some_and(|b| b.scenarios[Self::Added.index()].0 != Self::Added.usual_name());
        Self::every().filter(move |s| added || *s != Self::Added)
    }
}

impl Culture {
    /// Given names and family names in this world. Each list has at most 256 entries.
    pub fn names(self) -> &'static NameDef {
        match open() {
            Some(b) => &b.names[self.index()],
            None => self.usual_names(),
        }
    }
    /// What its towns are called.
    pub fn town_names(self) -> &'static [&'static str] {
        match open() {
            Some(b) => b.towns[self.index()],
            None => self.def().town_names,
        }
    }
}

/// A mood by its number in the open book. One that is not there does nothing.
pub fn mood(i: u16) -> Mood {
    const NONE: Mood = Mood {
        name: "A passing mood",
        effects: &[],
    };
    open()
        .and_then(|b| b.moods.get(usize::from(i)).copied())
        .unwrap_or(NONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(n: u8, hp: f32) -> &'static Book {
        let mut b = Book::plain();
        b.fingerprint = [n; 32];
        b.buildings[BuildingKind::House.index()].1.hp = hp;
        b.buildings[BuildingKind::Added1.index()].0 = "Bakery";
        b.added_buildings = 1;
        shelve(b, 1).unwrap()
    }

    #[test]
    fn a_plain_book_is_the_game_as_it_comes() {
        let b = Book::plain();
        assert!(b.complete());
        for k in BuildingKind::ALL {
            assert_eq!(b.buildings[k.index()].0, k.name());
            assert_eq!(format!("{:?}", b.buildings[k.index()].1), format!("{:?}", k.def()));
        }
        assert!(BuildingKind::in_play().eq(BuildingKind::ALL.iter().copied()));
        assert!(!BuildingKind::Added1.exists() && BuildingKind::Farm.exists());
        assert_eq!(
            BuildingKind::from_index(BuildingKind::Added8.index()),
            Some(BuildingKind::Added8)
        );
        assert_eq!(BuildingKind::from_index(BuildingKind::COUNT), None);
    }

    #[test]
    fn every_thread_has_its_own() {
        let usual = BuildingKind::House.def().hp;
        let (a, b) = (with(1, 111.0), with(2, 222.0));
        turn_to(Some(a));
        assert_eq!(BuildingKind::House.def().hp, 111.0);
        assert_eq!(
            (BuildingKind::Added1.name(), BuildingKind::Added1.exists()),
            ("Bakery", true)
        );
        std::thread::scope(|s| {
            s.spawn(|| {
                assert_eq!(BuildingKind::House.def().hp, usual);
                turn_to(Some(b));
                assert_eq!(BuildingKind::House.def().hp, 222.0);
            });
        });
        {
            let _b = borrow(Some(b));
            assert_eq!(BuildingKind::House.def().hp, 222.0);
        }
        assert_eq!(BuildingKind::House.def().hp, 111.0);
        turn_to(None);
        assert_eq!(BuildingKind::House.def().hp, usual);
    }

    #[test]
    fn the_shelf_keeps_the_first_and_has_an_end() {
        let first = with(3, 1.0);
        assert_eq!(with(3, 2.0).buildings[BuildingKind::House.index()].1.hp, 1.0);
        assert!(std::ptr::eq(find(&[3; 32]).unwrap(), first));
        assert!(!has_room(BUDGET + 1));
        let mut b = Book::plain();
        b.fingerprint = [4; 32];
        assert_eq!(shelve(b, BUDGET + 1).err(), Some(Full));
    }
}
