//! Dilemmas that remember: tales with a sequel, tales about neighbours and governors, and the festivals of the year.

use crate::life::About;
use crate::mods::TempKind as T;
use crate::*;
use Dilemma as D;
use Resource::*;
use hm_words::{num, say, sentences};

const DAY: u64 = TICKS_PER_DAY;
const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
/// Between an answer and a sequel or festival that is due.
const BREATH: u64 = 90 * TICKS_PER_SECOND as u64;
/// A dilemma does not come back while it is among this many of the latest.
const FRESH: usize = 11;

/// Only ever raised by an earlier answer.
fn is_sequel(d: D) -> bool {
    matches!(
        d,
        D::FoundlingGrown | D::RightfulOwner | D::DebtRepaid | D::WeddingOak | D::SameRope
    ) || d.is_wild()
        || d.tale().is_some_and(|t| t.sequel)
}

/// What an answer leads to, and after how many minutes.
fn sequel(d: D, option: u8) -> Option<(D, u64)> {
    match (d, option) {
        // As long as it takes to grow up here.
        (D::Foundling, 0) => Some((D::FoundlingGrown, 66)),
        (D::MerchantOffer, 0) => Some((D::RightfulOwner, 11)),
        (D::Refugees, 0) => Some((D::DebtRepaid, 16)),
        (D::OldTree, 0) => Some((D::WeddingOak, 19)),
        (D::BanditToll, 0) => Some((D::SameRope, 9)),
        _ => None,
    }
}

fn festival_of(s: Season) -> D {
    match s {
        Season::Spring => D::BlossomFair,
        Season::Summer => D::MidsummerFires,
        Season::Autumn => D::HarvestHome,
        Season::Winter => D::WinterLights,
    }
}

impl Sim {
    /// A sequel that is due or the festival of the year, which do not wait for their turn.
    pub(crate) fn next_story(&mut self, c: usize) -> Option<D> {
        let now = self.tick;
        // Room to breathe after the last one.
        let last = self.civs[c].life.last_story;
        if last > 0 && now < last + BREATH {
            return None;
        }
        if let Some(i) = self.civs[c].life.sequels.iter().position(|s| s.1 <= now) {
            let (d, _) = self.civs[c].life.sequels.remove(i);
            if self.story_fits(c, d) {
                return Some(d);
            }
        }
        // Which season a realm celebrates changes from year to year.
        let year = (now / TICKS_PER_YEAR) as u32 + 1;
        let civ = &self.civs[c];
        let day = now % TICKS_PER_SEASON / DAY;
        let turn = (c as u32 * 5 + year * 3 + civ.culture_kind.index() as u32) % 4;
        let season = self.season();
        let late = season.index() as u32 > turn;
        let due = season.index() as u32 == turn && day >= 1 || late;
        if civ.life.feast_year < year && due && civ.pop >= 16 {
            self.civs[c].life.feast_year = year;
            if festival_of(season).is_untold() {
                return None;
            }
            return Some(festival_of(season));
        }
        None
    }

    /// Whether a dilemma can come up by itself now, or its sequel still makes sense.
    pub(crate) fn story_fits(&self, c: usize, d: D) -> bool {
        if d.is_untold() {
            return false;
        }
        let civ = &self.civs[c];
        let id = CivId(c as u16);
        if let Some(t) = d.tale() {
            return self.ready_for(c, t.when);
        }
        let owns = |f: &dyn Fn(&Building) -> bool| self.buildings.iter().any(|b| b.owner == id && b.done && f(b));
        let season = self.season();
        match d {
            D::FoundlingGrown | D::DebtRepaid => true,
            D::RightfulOwner => civ.has(Tools) >= 1.0 || civ.has(Gold) >= 60.0,
            D::WeddingOak => season != Season::Winter,
            D::SameRope => self.cfg.raiders && civ.protected_until <= self.tick,
            D::Foundling => civ.pop > 20 && civ.happiness > 40.0,
            D::TwinInventors => civ.age >= Age::Bronze && owns(&|b| b.def().category == BuildCategory::Industry),
            D::BearInMarket => season != Season::Winter && owns(&|b| b.kind == BuildingKind::Market),
            D::LongTailedStar => civ.age >= Age::Iron,
            D::SitDown => owns(&|b| matches!(b.kind, BuildingKind::Quarry | BuildingKind::Mine)) && civ.pop > 30,
            D::FrostFair => season == Season::Winter,
            D::LowWells => season == Season::Summer && owns(&|b| b.kind == BuildingKind::Well),
            D::GoatBorder => self.neighbours(c).next().is_some(),
            D::GiftThatEats => civ.age >= Age::Iron && self.neighbours(c).next().is_some(),
            D::Prisoner => self.enemy(c).is_some(),
            D::LongList => self.enemy(c).is_some() && civ.weariness > 150,
            D::TwoChairs => civ.life.governors.len() >= 2,
            D::MissingSilver => civ.life.governors.iter().any(|g| g.town.is_some()),
            D::MillersThumb => {
                civ.age >= Age::Bronze && owns(&|b| matches!(b.kind, BuildingKind::Windmill | BuildingKind::Farm))
            }
            D::SingingWell => owns(&|b| b.kind == BuildingKind::Well),
            D::Wolves => season == Season::Winter && civ.pop > 20,
            D::Pamphlets => civ.age >= Age::Crown,
            D::PaintersBill => civ.age >= Age::Iron,
            D::TwoHymns => self
                .faith_view(c)
                .towns
                .iter()
                .any(|t| t.shares.iter().filter(|s| s.1 >= 12).count() > 1),
            D::FortyPilgrims => {
                let holy = owns(&|b| matches!(b.kind, BuildingKind::Shrine | BuildingKind::Temple));
                civ.pop > 25 && holy && !self.faiths.creeds.is_empty()
            }
            D::HonestSpy => civ.age >= Age::Iron && self.neighbours(c).next().is_some(),
            D::LooseTalk => owns(&|b| b.kind == BuildingKind::Tavern) && self.neighbours(c).next().is_some(),
            D::TwoFences | D::AcrossTheFence | D::EmptyPlinth | D::LongestMemory => self.folk_dilemma_fits(c, d),
            d if d.is_wild() => self.wild_story_fits(c, d),
            _ => false,
        }
    }

    /// Whether it is this dilemma's turn: not a sequel or a festival, and not told lately.
    pub(crate) fn its_turn(&self, c: usize, d: D) -> bool {
        !is_sequel(d) && d.feast().is_none() && !self.civs[c].life.recent.contains(&d)
    }

    /// Whether the bandits took their last payment and opened an inn.
    pub(crate) fn bandits_retired(&self, c: usize) -> bool {
        self.civs[c].life.answers.get(&(D::SameRope.index() as u8)) == Some(&0)
    }

    fn neighbours(&self, c: usize) -> impl Iterator<Item = CivId> + '_ {
        let me = CivId(c as u16);
        (self.civs[c].met.iter().map(|o| CivId(*o)))
            .filter(move |o| *o != me && self.living(*o).is_some() && self.relation(me, *o) != Relation::War)
    }
    fn enemy(&self, c: usize) -> Option<CivId> {
        let me = CivId(c as u16);
        (0..self.civs.len() as u16)
            .map(CivId)
            .find(|o| *o != me && self.living(*o).is_some() && self.relation(me, *o) == Relation::War)
    }

    /// Settles who a new dilemma is about, and remembers that it was told.
    pub(crate) fn cast(&mut self, c: usize, d: D) {
        let mut about = About::default();
        match d {
            D::GoatBorder | D::GiftThatEats | D::HonestSpy | D::LooseTalk => {
                let all: Vec<CivId> = self.neighbours(c).collect();
                if !all.is_empty() {
                    about.realm = Some(all[self.rng.below(all.len())]);
                }
            }
            D::Prisoner | D::LongList => about.realm = self.enemy(c),
            D::TwoChairs => {
                // In order of service.
                about.governors = self.civs[c].life.governors.iter().take(2).map(|g| g.id).collect();
            }
            D::MissingSilver => {
                let all: Vec<u32> = (self.civs[c].life.governors.iter())
                    .filter(|g| g.town.is_some())
                    .map(|g| g.id)
                    .collect();
                if !all.is_empty() {
                    about.governors.push(all[self.rng.below(all.len())]);
                }
            }
            _ => {}
        }
        about.people = self.folk_cast(c, d);
        let life = &mut self.civs[c].life;
        life.about = about;
        life.last_story = self.tick;
        life.recent.push(d);
        if life.recent.len() > FRESH {
            life.recent.remove(0);
        }
    }

    pub(crate) fn about_text(&self, c: usize) -> String {
        let civ = &self.civs[c];
        if civ.dilemma.is_none() {
            return String::new();
        }
        let realm = civ.life.about.realm.and_then(|r| self.civs.get(usize::from(r.0)));
        let mut names: Vec<String> = realm.iter().map(|r| r.name.clone()).collect();
        names.extend(
            civ.life
                .about
                .governors
                .iter()
                .filter_map(|id| self.governor_name(c, *id)),
        );
        let people = &civ.life.about.people;
        names.extend(people.iter().filter_map(|id| self.person_name(c, *id)));
        hm_words::words(&names)
    }

    fn governor_name(&self, c: usize, id: u32) -> Option<String> {
        let all = &self.civs[c].life.governors;
        all.iter().find(|g| g.id == id).map(|g| g.name().to_string())
    }

    fn please(&mut self, c: usize, id: u32, by: f32) {
        if let Some(g) = self.civs[c].life.governors.iter_mut().find(|g| g.id == id) {
            g.loyalty = (g.loyalty + by).clamp(0.0, 100.0);
        }
    }

    /// Writes an answer down, and what may come of it.
    pub(crate) fn remember(&mut self, c: usize, d: D, option: u8) {
        let now = self.tick;
        let life = &mut self.civs[c].life;
        life.answers.insert(d.index() as u8, option);
        life.last_story = now;
        if let Some((next, mins)) = sequel(d, option) {
            life.sequels.retain(|s| s.0 != next);
            if !next.is_untold() {
                life.sequels.push((next, now + mins * MINUTE));
            }
        }
    }

    /// The outcome of the newer dilemmas, in words. Any price has been paid by now.
    pub(crate) fn story(&mut self, c: usize, d: D, option: u8) -> String {
        let now = self.tick;
        let id = CivId(c as u16);
        let about = std::mem::take(&mut self.civs[c].life.about);
        let feel = |sim: &mut Self, k: T, days: u64| sim.civs[c].set_temp(k, now + days * DAY);
        match (d, option) {
            (D::Foundling, 0) => {
                feel(self, T::HallChild, 2);
                say!("The clerk has been sick on, twice, and is smiling. The child stays.")
            }
            (D::Foundling, _) => {
                feel(self, T::HallChild, 1);
                say!("The cooper and the weaver take the child home. They bring the spoon back, to be fair.")
            }
            (D::FoundlingGrown, 0) => {
                self.add_knowledge(c, 120.0);
                say!("Three years of study in one winter, and a list of corrections for the teachers: +120 knowledge.")
            }
            (D::FoundlingGrown, 1) => {
                self.recruits(c, 1);
                say!("The child from the basket now leads a squad. They have painted a spoon on their shields.")
            }
            (D::FoundlingGrown, _) => {
                self.add_culture(c, 60.0);
                say!("To sit on the hall steps, it turns out, and tell anyone who stops how it all began: +60 culture.")
            }
            (D::TwinInventors, 0) => {
                feel(self, T::CarefulCrank, 3);
                say!("The careful crank turns quietly in every workshop. The loud inventor has moved next door to it.")
            }
            (D::TwinInventors, 1) => {
                if self.rng.chance(0.5) {
                    self.civs[c].gain(Tools, 25.0);
                    say!("It works! Nobody is more surprised than the inventor: +25 tools.")
                } else {
                    let spent = self.civs[c].take(Wood, 30.0);
                    say!(
                        "The crank left through the roof at noon. Mending it took {spent} wood.",
                        spent = num(spent, 0)
                    )
                }
            }
            (D::TwinInventors, _) => {
                self.add_knowledge(c, 30.0);
                say!("They share a bench, a crank and a silence. Notes are being taken: +30 knowledge.")
            }
            (D::RightfulOwner, 0) => {
                for o in self.neighbours(c).collect::<Vec<_>>() {
                    self.shift_opinion(o, id, 6.0);
                }
                say!("She counts them, nods, and tells everyone on the way home that you are honest.")
            }
            (D::RightfulOwner, 1) => say!("She bites the coins, shakes your hand and shows the smiths a better grip."),
            (D::RightfulOwner, _) => {
                feel(self, T::Initials, 2);
                say!("Files are heard late into the night. Everyone knows. Nobody says it.")
            }
            (D::DebtRepaid, 0) => {
                self.civs[c].gain(Food, 140.0);
                say!("Sack after sack, stacked by people who once had none: +140 food.")
            }
            (D::DebtRepaid, 1) => {
                self.civs[c].gain(Wood, 100.0);
                self.civs[c].gain(Stone, 60.0);
                say!("They know what a wall is worth. The yard is full by evening: +100 wood, +60 stone.")
            }
            (D::DebtRepaid, _) => {
                self.add_culture(c, 60.0);
                say!("The songs are sad for three verses and then very much not: +60 culture.")
            }
            (D::WeddingOak, 0) => {
                feel(self, T::OakWedding, 2);
                say!("They dance until the oak drops acorns on them. This is held to be lucky.")
            }
            (D::WeddingOak, _) => {
                feel(self, T::Lanterns, 2);
                say!("Forty lanterns in one tree. It is seen from three villages, and envied from two.")
            }
            (D::SameRope, 0) => say!("The rope comes down for good. They have saved up and are opening an inn."),
            (D::SameRope, 1) => {
                self.recruits(c, 2);
                say!("They know every hiding place on the road, having used them. Two squads join you.")
            }
            (D::SameRope, _) => {
                self.bandits(c);
                say!("The rope is cut. The feelings of the bandits are hurt, and they are on their way to say so.")
            }
            (D::BearInMarket, 0) => {
                feel(self, T::MarketBear, 2);
                say!("The bear eats, belches and goes. The stall now sells honey with a picture of a bear on it.")
            }
            (D::BearInMarket, 1) => {
                self.civs[c].gain(Food, 90.0);
                feel(self, T::BearMissed, 2);
                say!("It is over quickly. There is stew for everyone, and not much talk over it: +90 food.")
            }
            (D::BearInMarket, _) => {
                feel(self, T::ShutStalls, 1);
                say!("The market is shut on account of bear. The bear is very comfortable.")
            }
            (D::LongTailedStar, 0) => {
                self.add_knowledge(c, 110.0);
                say!("It is ice and dust, say the scholars, and very far away. Nobody buys a bag: +110 knowledge.")
            }
            (D::LongTailedStar, 1) => {
                self.add_culture(c, 70.0);
                say!("Songs are written and a cheese is named after it: +70 culture.")
            }
            (D::LongTailedStar, _) => {
                feel(self, T::BadOmen, 2);
                say!("In the absence of an answer, people have made one up. It is not a good one.")
            }
            (D::SitDown, 0) => {
                feel(self, T::FairPay, 2);
                say!("The picks are up again by noon, and swung with something like affection.")
            }
            (D::SitDown, 1) => {
                feel(self, T::ShortDays, 2);
                say!("They go home while it is light. Some of them had forgotten the colour of the door.")
            }
            (D::SitDown, _) => {
                feel(self, T::Grumbling, 2);
                say!("They stand up, slowly, and look at you for slightly too long.")
            }
            (D::FrostFair, 0) => {
                feel(self, T::IceFair, 2);
                say!("Roast chestnuts, a bear on skates and a wedding by accident. The ice holds.")
            }
            (D::FrostFair, 1) => {
                self.civs[c].gain(Food, 110.0);
                say!("Rows of people sit on buckets and stare at holes. It works: +110 food.")
            }
            (D::FrostFair, _) => say!("Signs go up. The children read them carefully, on their way to the ice."),
            (D::LowWells, 0) => {
                feel(self, T::DeepWells, 3);
                say!("Six yards further down the water is cold, clear and a little smug.")
            }
            (D::LowWells, 1) => {
                feel(self, T::Rationing, 2);
                say!("Every bucket is counted. The turnips have been told to manage.")
            }
            (D::LowWells, _) => {
                feel(self, T::Thirst, 2);
                say!("Everyone looks at the sky. The sky looks back.")
            }
            (D::GoatBorder, 0) => {
                self.shift_about(&about, id, 12.0);
                say!("The goat goes home in a ribbon, which it eats. The envoy writes you a poem.")
            }
            (D::GoatBorder, 1) => {
                self.civs[c].gain(Food, 40.0);
                self.shift_about(&about, id, -10.0);
                say!("Cheese, mostly. Across the border they have begun to count their goats loudly: +40 food.")
            }
            (D::GoatBorder, _) => {
                if self.rng.chance(0.5) {
                    self.civs[c].gain(Food, 40.0);
                    say!("The goat thinks about it for an hour and lies down on your side: +40 food.")
                } else {
                    self.shift_about(&about, id, 5.0);
                    say!("The goat walks home with great dignity. Both sides applaud.")
                }
            }
            (D::GiftThatEats, 0) => {
                self.add_culture(c, 90.0);
                self.shift_about(&about, id, 8.0);
                say!("The elephant likes its house, and people like the elephant: +90 culture.")
            }
            (D::GiftThatEats, 1) => {
                self.shift_about(&about, id, -8.0);
                let others: Vec<CivId> = self.neighbours(c).filter(|o| Some(*o) != about.realm).collect();
                match others.first() {
                    Some(o) => {
                        self.shift_opinion(*o, id, 10.0);
                        let name = &self.civs[usize::from(o.0)].name;
                        say!(
                            "{name} is overwhelmed, in several senses. The elephant is becoming well travelled.",
                            name
                        )
                    }
                    None => say!(
                        "It is led over the hill at dawn. By dusk it is back, and has brought a friend. Both leave when the hay runs out."
                    ),
                }
            }
            (D::GiftThatEats, _) => {
                self.civs[c].gain(Gold, 120.0);
                self.shift_about(&about, id, -12.0);
                say!("It is hard to sell an elephant quietly. It is hard to do anything with one quietly: +120 gold.")
            }
            (D::Prisoner, 0) => {
                self.civs[c].gain(Gold, 100.0);
                say!("They pay at once, and seem to have expected a higher figure: +100 gold.")
            }
            (D::Prisoner, 1) => {
                if let Some(at) = about.realm.and_then(|r| self.capital(r)) {
                    self.reveal(c, at.center(), 22.0);
                }
                say!("Over the second egg the officer corrects your map, out of professional pride.")
            }
            (D::Prisoner, _) => {
                self.civs[c].weariness /= 2;
                self.shift_about(&about, id, 8.0);
                say!("The officer is seen off with a loaf. The next day the arrows fly a little higher.")
            }
            (D::LongList, 0) => {
                self.add_culture(c, 60.0);
                self.civs[c].weariness /= 2;
                say!("Every name is cut deep enough to be found by hand: +60 culture.")
            }
            (D::LongList, 1) => {
                feel(self, T::LookedAfter, 2);
                say!("Nobody at those tables will go short. It does not mend it. It is noticed.")
            }
            (D::LongList, _) => {
                feel(self, T::Mourning, 2);
                say!("You say a few words. They are the right ones, and there are too few of them.")
            }
            (D::TwoChairs, 2) => {
                let friends = self.rng.chance(0.5);
                for g in &about.governors {
                    self.please(c, *g, if friends { 15.0 } else { -10.0 });
                }
                if friends {
                    say!("By the cheese they are finishing each other's sentences, and correcting them.")
                } else {
                    say!("The soup is on the ceiling. Opinions differ on who put it there.")
                }
            }
            (D::TwoChairs, o) => {
                for (i, g) in about.governors.iter().enumerate() {
                    self.please(c, *g, if i == usize::from(o) { 20.0 } else { -18.0 });
                }
                let winner = about.governors.get(usize::from(o));
                match winner.and_then(|g| self.governor_name(c, *g)) {
                    Some(name) => say!("{name} is gracious in victory, and hums.", name),
                    None => say!("By the time you decide, one of them has gone home."),
                }
            }
            (D::MissingSilver, 0) => {
                let who = about.governors.first().copied();
                let name = who
                    .and_then(|g| self.governor_name(c, g))
                    .unwrap_or_else(|| say!("The governor"));
                if self.rng.chance(0.65) {
                    self.civs[c].gain(Gold, 90.0);
                    if let Some(g) = who {
                        self.please(c, g, -5.0);
                    }
                    say!(
                        "It was the cat. There is a nest behind the ledgers: +90 gold. {name} would like an apology.",
                        name
                    )
                } else {
                    if let Some(g) = who {
                        self.farewell(c, g, true);
                    }
                    say!(
                        "It was not the cat. {name} has left by a window, without the cat.",
                        name
                    )
                }
            }
            (D::MissingSilver, _) => {
                if let Some(g) = about.governors.first() {
                    self.please(c, *g, 20.0);
                }
                feel(self, T::PoorCat, 1);
                say!("The cat is found guilty in its absence. The cat attends the verdict and yawns.")
            }
            (D::MillersThumb, 0) => {
                self.civs[c].gain(Gold, 90.0);
                feel(self, T::SlowMill, 1);
                say!("The fine is paid in small coins, one at a time. The flour is slower too: +90 gold.")
            }
            (D::MillersThumb, 1) => {
                feel(self, T::HonestScales, 2);
                say!("A queue forms. Some are owed a pound, one is owed a loaf from before the flood.")
            }
            (D::MillersThumb, _) => {
                feel(self, T::HeavyThumb, 2);
                say!("It is a fine ceiling. The loaves stay small.")
            }
            (D::SingingWell, 0) => {
                self.civs[c].gain(Gold, 80.0);
                feel(self, T::WellTolls, 1);
                say!("Two coppers to listen, three for silence: +80 gold.")
            }
            (D::SingingWell, _) => {
                self.add_culture(c, 50.0);
                say!("On warm nights people bring chairs. Somebody has started on the harmony: +50 culture.")
            }
            (D::Wolves, 0) => {
                feel(self, T::RoadFires, 2);
                say!("A line of fires from gate to gate. The wolves watch it as well, and seem to enjoy it.")
            }
            (D::Wolves, 1) => {
                if self.rng.chance(0.5) {
                    self.civs[c].gain(Food, 80.0);
                    say!("They met the wolves, and also a great many deer: +80 food.")
                } else {
                    let civ = &mut self.civs[c];
                    civ.pop -= 2.min(civ.pop.saturating_sub(4));
                    say!("Two did not come back. The wolves have moved on to the next valley.")
                }
            }
            (D::Wolves, _) => {
                feel(self, T::BarredDoors, 2);
                say!("The doors hold. Nobody sleeps, least of all the sheep.")
            }
            (D::Pamphlets, 0) => {
                feel(self, T::FreePress, 3);
                say!("Everyone is reading, arguing and looking at your hat.")
            }
            (D::Pamphlets, 1) => {
                self.add_culture(c, 120.0);
                say!("The press prints poetry now. The author of the pamphlets turns out to rhyme: +120 culture.")
            }
            (D::Pamphlets, _) => {
                feel(self, T::BurntPaper, 2);
                say!("It burns well. The second edition is out by morning.")
            }
            (D::PaintersBill, 0) => {
                self.add_culture(c, 110.0);
                say!("It hangs in the hall, and its eyes follow people who owe taxes: +110 culture.")
            }
            (D::PaintersBill, 1) => {
                self.add_culture(c, 40.0);
                feel(self, T::SmallNose, 2);
                say!("The new nose is charming, and belongs to somebody else entirely: +40 culture.")
            }
            (D::PaintersBill, _) => say!("The painter hangs it outside the tavern. The likeness is widely praised."),
            (D::TwoHymns, 0) => {
                feel(self, T::TwoPorches, 2);
                say!("Two doors, two choirs, one roof. They have started complimenting each other's cakes.")
            }
            (D::TwoHymns, 1) => {
                if self.rng.chance(0.5) {
                    self.add_culture(c, 80.0);
                    say!("It should have been dreadful. People wept, and asked for it again: +80 culture.")
                } else {
                    feel(self, T::Headache, 1);
                    say!("It was exactly as dreadful as it sounds. The organist has gone to live by the sea.")
                }
            }
            (D::TwoHymns, _) => {
                feel(self, T::Headache, 1);
                say!("Heads. Tails would like to see the coin.")
            }
            (D::FortyPilgrims, 0) => {
                self.add_culture(c, 70.0);
                say!("They sing for it. The kettle has never been so moved: +70 culture.")
            }
            (D::FortyPilgrims, 1) => {
                self.civs[c].gain(Gold, 50.0);
                say!("Forty bowls at a fair price, and one at an unfair one: +50 gold.")
            }
            (D::FortyPilgrims, _) => say!("They thank you warmly and set off, all forty, to the north."),
            (D::HonestSpy, 0) => {
                self.add_knowledge(c, 110.0);
                say!("They start on the archives, know where everything is already, and label it: +110 knowledge.")
            }
            (D::HonestSpy, 1) => {
                self.shift_about(&about, id, 10.0);
                say!("The letter is very polite. So is the answer, which arrives with a cheese.")
            }
            (D::HonestSpy, _) => say!("All present. There is one spoon too many."),
            (D::LooseTalk, 0) => {
                if let Some(at) = about.realm.and_then(|r| self.capital(r)) {
                    self.reveal(c, at.center(), 20.0);
                }
                say!("The landlord hears a great deal, and draws you a map of it on a beer mat.")
            }
            (D::LooseTalk, 1) => {
                self.add_culture(c, 50.0);
                say!("Tickets are being sold for the jetty. The monster has a name, and a waistcoat: +50 culture.")
            }
            (D::LooseTalk, _) => {
                feel(self, T::Whispering, 1);
                say!("Everyone whispers. It is much louder, and now the tavern has to guess.")
            }
            (d, option) if d.feast().is_some() => self.hold_feast(c, d, option),
            (D::TwoFences | D::AcrossTheFence | D::EmptyPlinth | D::LongestMemory, o) => {
                self.folk_story(c, d, o, &about.people)
            }
            (d, option) if d.is_wild() => self.wild_story(c, d, option),
            _ => say!("Time passes."),
        }
    }

    fn shift_about(&mut self, about: &About, me: CivId, by: f32) {
        if let Some(o) = about.realm {
            self.shift_opinion(o, me, by);
        }
    }

    /// Squads of militia at the capital.
    fn recruits(&mut self, c: usize, n: usize) {
        let id = CivId(c as u16);
        let Some(home) = self.capital(id).map(TilePos::center) else {
            return;
        };
        for _ in 0..n {
            let door = Pos::new(home.x, home.y + 2.5);
            let spot = self.open_spot(Some(id), door).unwrap_or(door);
            self.add_unit(UnitKind::Militia, Some(id), spot);
        }
    }

    /// The festival of a season, large, small or not at all. The streets stay decorated while it lasts.
    fn hold_feast(&mut self, c: usize, d: D, option: u8) -> String {
        let now = self.tick;
        if option > 1 {
            return say!("The year goes by without it. Somebody has hung up one ribbon anyway.");
        }
        let grand = option == 0;
        let (kind, big, small) = match d {
            D::BlossomFair => (
                T::BlossomFair,
                say!("Petals in the ale, petals in the ledgers. Two engagements and one duel, with cakes."),
                say!("Blankets on the grass, ants in the pie. A good day."),
            ),
            D::MidsummerFires => (
                T::MidsummerFires,
                say!("Every hill has its fire. From the hall it looks as if the stars had come to visit."),
                say!("One fire, a fiddle, and people jumping over it who should know better."),
            ),
            D::HarvestHome => (
                T::HarvestHome,
                say!("One table from gate to gate. The scarecrow sits at the head and is toasted often."),
                say!("A basket on every step. Nobody knows who left them. Everybody knows."),
            ),
            _ => (
                T::WinterLights,
                say!("The longest night of the year, and nobody can find the dark."),
                say!("Soup, seven carols and an eighth nobody can quite remember."),
            ),
        };
        let until = now + if grand { 3 } else { 2 } * DAY;
        let civ = &mut self.civs[c];
        civ.set_temp(if grand { kind } else { T::SmallFeast }, until);
        civ.life.feast = Some((d, until));
        civ.life.prestige += if grand { 6 } else { 2 };
        if grand {
            let entry = say!(
                "{name} held a festival: {festival}.",
                name = self.civs[c].name,
                festival = d.word()
            );
            self.chronicle(Some(CivId(c as u16)), ChronicleKind::Feast, entry);
        }
        let text = if grand { big } else { small };
        match self.folk_feast(c) {
            Some(line) => sentences(&[text, line]),
            None => text,
        }
    }
}

/// What an option of the newer dilemmas costs up front. Matches the hints in the content tables.
pub(crate) fn price(d: D, option: u8) -> &'static [Amount] {
    match (d, option) {
        (D::Foundling, 0) => &[(Food, 20.0)],
        (D::FoundlingGrown, 0) => &[(Gold, 80.0)],
        (D::TwinInventors, 0) => &[(Gold, 50.0)],
        (D::RightfulOwner, 0) => &[(Tools, 20.0)],
        (D::RightfulOwner, 1) => &[(Gold, 60.0)],
        (D::WeddingOak, 0) => &[(Food, 60.0), (Gold, 30.0)],
        (D::SameRope, 0) => &[(Gold, 110.0)],
        (D::SameRope, 1) => &[(Gold, 70.0)],
        (D::BearInMarket, 0) => &[(Gold, 25.0)],
        (D::LongTailedStar, 0) => &[(Gold, 70.0)],
        (D::SitDown, 0) => &[(Gold, 90.0)],
        (D::FrostFair, 0) => &[(Gold, 50.0)],
        (D::LowWells, 0) => &[(Stone, 60.0)],
        (D::GoatBorder, 0) => &[(Gold, 15.0)],
        (D::GiftThatEats, 0) => &[(Wood, 80.0), (Food, 60.0)],
        (D::LongList, 0) => &[(Stone, 80.0)],
        (D::LongList, 1) => &[(Gold, 100.0)],
        (D::MissingSilver, 0) => &[(Gold, 30.0)],
        (D::MillersThumb, 1) => &[(Gold, 40.0)],
        (D::Wolves, 0) => &[(Wood, 60.0)],
        (D::Pamphlets, 1) => &[(Gold, 150.0)],
        (D::PaintersBill, 0) => &[(Gold, 120.0)],
        (D::PaintersBill, 1) => &[(Gold, 60.0)],
        (D::TwoHymns, 0) => &[(Wood, 60.0), (Gold, 40.0)],
        (D::FortyPilgrims, 0) => &[(Food, 70.0)],
        (D::FortyPilgrims, 1) => &[(Food, 30.0)],
        (D::HonestSpy, 0) => &[(Gold, 60.0)],
        (D::LooseTalk, 0) => &[(Gold, 50.0)],
        (D::TwoFences, 1) => &[(Stone, 50.0)],
        (D::AcrossTheFence, 0) => &[(Food, 60.0), (Gold, 20.0)],
        (D::EmptyPlinth, 0) => &[(Stone, 70.0), (Gold, 40.0)],
        (D::EmptyPlinth, 1) => &[(Wood, 30.0)],
        (D::LongestMemory, 0) => &[(Gold, 40.0)],
        (D::MudBill, 0) => &[(Gold, 40.0)],
        (D::GreenShoots, 0) => &[(Gold, 50.0)],
        (D::ColdHearths, 0) => &[(Wood, 90.0)],
        (D::ColdHearths, 1) => &[(Food, 40.0)],
        (D::DamAcrossTheStream, 1) => &[(Wood, 30.0)],
        (D::MeetStag, 1) => &[(Food, 120.0)],
        (D::MeetMoss, 1) => &[(Gold, 100.0)],
        (D::MeetWinter, 1) => &[(Food, 140.0)],
        (D::MeetAlderman, 1) => &[(Food, 160.0)],
        (D::MeetFathom, 1) => &[(Gold, 120.0)],
        (D::BlossomFair, 0) => &[(Gold, 80.0), (Food, 60.0)],
        (D::BlossomFair, 1) => &[(Food, 40.0)],
        (D::MidsummerFires, 0) => &[(Wood, 120.0), (Food, 40.0)],
        (D::MidsummerFires, 1) => &[(Wood, 50.0)],
        (D::HarvestHome, 0) => &[(Food, 150.0)],
        (D::HarvestHome, 1) => &[(Food, 70.0)],
        (D::WinterLights, 0) => &[(Gold, 100.0), (Wood, 30.0)],
        (D::WinterLights, 1) => &[(Food, 50.0)],
        _ => &[],
    }
}
