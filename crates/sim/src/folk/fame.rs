//! What makes the news: great and small events of a realm, seen by comparing it with how it was a moment ago. Also those
//! who become known through them, their stones, the feuds and friendships of families, and the dilemmas about people.

use super::places::Map;
use super::*;
use crate::mods::TempKind as T;
use Dilemma as D;
use hm_words::say;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
/// Between two people becoming known in the same realm.
const FAME_REST: u64 = 2 * MINUTE;
/// News kept for the next issue.
const NEWS_MOST: usize = 40;
/// Families this far apart have something to do with each other.
const EARSHOT: f32 = 9.0;

/// Something for the gazette. What each part means is up to the kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Item {
    pub what: News,
    pub who: String,
    pub other: String,
    pub thing: String,
    pub town: String,
    pub n: u32,
}

impl Item {
    pub fn new(what: News, who: &str, other: &str, thing: &str, town: &str, n: u32) -> Self {
        Self {
            what,
            who: who.into(),
            other: other.into(),
            thing: thing.into(),
            town: town.into(),
            n,
        }
    }
}

/// How a realm looked at the last look.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Seen {
    /// Nothing is news on the first day.
    pub ready: bool,
    pub age: u8,
    pub sites: u32,
    pub camps: u32,
    pub trades: u32,
    pub techs: u64,
    pub built: u128,
    pub wonders: Vec<BuildingKind>,
    pub wars: Vec<u16>,
    pub towns: Vec<(u32, String)>,
    pub governors: Vec<(u32, String)>,
    pub kept: Vec<(u32, Faith)>,
    pub taxes: Option<TaxRate>,
    pub hungry: bool,
    pub sick: bool,
    pub broke: bool,
    pub raided: u64,
    pub crowd: u32,
    pub feasting: bool,
    /// Tools made since the beginning.
    pub tools: f32,
    /// The latest kinds of building to open, and on which day.
    pub fresh: Vec<(BuildingKind, u32)>,
    /// The effects of the famous have changed.
    pub stirred: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Stone {
    pub id: u32,
    pub name: Name,
    pub look: u8,
    pub age: u8,
    pub at: TilePos,
    pub statue: bool,
    pub fame: Option<Fame>,
    /// If it was a hero.
    pub calling: Option<Calling>,
    /// Which words were chosen.
    pub words: u8,
    pub fell: bool,
    pub tick: u64,
}

impl Stone {
    /// Whether it is the same one, wherever it stands. Somebody can have a statue and a grave.
    pub fn is(&self, o: &Stone) -> bool {
        (self.id, self.statue) == (o.id, o.statue)
    }
}

/// A friendship or a feud between the households of two people.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Bond {
    pub heads: [u32; 2],
    pub feud: bool,
    pub cause: u8,
    pub since: u64,
}

impl Register {
    pub(super) fn report(&mut self, i: Item) {
        // The same thing twice is not news.
        if self.news.contains(&i) {
            return;
        }
        self.news.push(i);
        if self.news.len() > NEWS_MOST {
            let least = (0..self.news.len()).min_by_key(|k| self.news[*k].what.weight());
            self.news.remove(least.unwrap_or(0));
        }
    }
    /// The household somebody belongs to: everyone under the same roof.
    pub(super) fn under_roof(&self, home: u32) -> impl Iterator<Item = &Person> {
        self.people.iter().filter(move |p| home > 0 && p.home == home)
    }
    pub(super) fn holder(&self, f: Fame) -> Option<u32> {
        self.famous.iter().find(|x| x.1 == f).map(|x| x.0)
    }
}

impl Sim {
    /// Makes somebody known for something, unless somebody else has only just become known.
    pub(super) fn honour(&self, c: usize, id: u32, fame: Fame, thing: &str, d: &mut Desk) -> bool {
        let known = d.r.famous.iter().any(|f| f.0 == id && f.1 == fame) || d.r.holder(fame).is_some();
        // A child in a basket does not wait for its turn.
        let too_soon = d.now < d.r.next_fame && fame != Fame::Foundling;
        if known || too_soon || d.r.famous.len() >= FAMOUS_MOST {
            return false;
        }
        let day = d.day;
        let Some(p) = d.r.get(id) else { return false };
        let (name, age, home) = (p.name.text(), p.age(day), p.home);
        d.r.famous.push((id, fame, day.max(0) as u32));
        d.r.next_fame = d.now + FAME_REST;
        d.r.seen.stirred = true;
        let keep = PAGES_KNOWN;
        if let Some(p) = d.r.get_mut(id) {
            // The basket is the first page of that story already.
            if fame != Fame::Foundling {
                p.write(Chapter::Famed, day, fame.index() as u32, keep);
            }
        }
        let n = age.to_string();
        let text = fill(fame.def().news, &[("name", &name), ("n", &n), ("thing", thing)]);
        let at = self.buildings.get(home).map(|b| b.at).or(self.capital(CivId(c as u16)));
        d.book.push(text.clone());
        d.out.push((NoticeKind::Good, text, at));
        d.news(News::Famous, &name, "", &fame.word(), "", age);
        true
    }

    /// A stone with a few words, if there is somewhere to put it.
    pub(super) fn lay_to_rest(&self, c: usize, p: &Person, fame: Option<Fame>, fell: bool, d: &mut Desk) {
        let age = p.age(d.day);
        if let Some(f) = fame {
            let text = p.name.text();
            d.news(News::FamousDied, &text, "", &f.word(), "", age);
            let (n, k) = (age.to_string(), mix(p.id, 31) as usize % BOOK_DIED.len());
            let of = [("name", text.as_str()), ("thing", &f.word()), ("n", n.as_str())];
            d.book.push(fill(BOOK_DIED[k], &of));
        }
        let near = self.resting_ground(c, p.home);
        self.set_stone(c, p, fame, fell, false, near, d);
    }

    #[allow(clippy::too_many_arguments)]
    fn set_stone(
        &self,
        c: usize,
        p: &Person,
        fame: Option<Fame>,
        fell: bool,
        statue: bool,
        near: Option<Pos>,
        d: &mut Desk,
    ) {
        let Some(at) = near.and_then(|n| self.plot(c, n, statue, &d.r.stones)) else {
            return;
        };
        if d.r.stones.len() >= STONES_MOST {
            // Moss grows over the oldest. Statues last.
            let i = d.r.stones.iter().position(|s| !s.statue).unwrap_or(0);
            d.r.stones.remove(i);
        }
        let calling = p.calling();
        let table = words(fame, calling, fell, statue);
        d.r.stones.push(Stone {
            id: p.id,
            name: p.name,
            look: p.look,
            age: p.age(d.day).min(255) as u8,
            at,
            statue,
            fame,
            calling,
            words: (mix(p.id, 9) as usize % table.len()) as u8,
            fell,
            tick: d.now,
        });
    }

    /// Beside the nearest place of worship, or failing that the hall.
    fn resting_ground(&self, c: usize, home: u32) -> Option<Pos> {
        let civ = CivId(c as u16);
        let from = (self.buildings.get(home).map(|b| b.center())).or_else(|| self.capital(civ).map(TilePos::center))?;
        let mine = || self.buildings.iter().filter(|b| b.owner == civ && b.done);
        let nearest = |f: &dyn Fn(&&Building) -> bool| {
            mine()
                .filter(f)
                .min_by(|a, b| a.center().dist(from).total_cmp(&b.center().dist(from)))
                .map(Building::center)
        };
        nearest(&|b| is_holy(b.kind) && b.center().dist(from) < 30.0).or_else(|| nearest(&|b| b.is_town()))
    }

    /// Open ground for a stone. Graves keep a little distance from the door and lie in rows; statues like company.
    fn plot(&self, c: usize, near: Pos, statue: bool, taken: &[Stone]) -> Option<TilePos> {
        let civ = CivId(c as u16);
        let from = if statue { 1.5 } else { 2.2 };
        let mut spots: Vec<TilePos> = self
            .land
            .disc(near, 9.0)
            .filter(|p| p.center().dist(near) > from && self.stands_free(civ, *p))
            .filter(|p| !taken.iter().any(|s| s.at == *p))
            .collect();
        // Nobody would find it behind a roof.
        let hidden = |p: &TilePos| {
            let below = |n: u16| {
                self.land
                    .building_at(TilePos::new(p.x, p.y.saturating_add(n)))
                    .is_some()
            };
            i32::from(below(1)) * 24 + i32::from(below(2)) * 12
        };
        spots.sort_by_key(|p| {
            let way = (p.center().dist(near) * 4.0) as i32 + hidden(p);
            // Every other tile, so that one can walk between them. A statue would rather be in front of the hall.
            let row = if statue {
                i32::from(p.center().y < near.y + 1.0) * 10
            } else {
                i32::from(p.x % 2 == 1 || p.y % 2 == 1) * 6
            };
            (way + row, p.y, p.x)
        });
        spots.first().copied()
    }

    fn stands_free(&self, civ: CivId, p: TilePos) -> bool {
        let t = self.tile(p);
        t.owner == Some(civ)
            && !t.road
            && t.feature == Feature::None
            && t.terrain.move_cost().is_some()
            && self.land.building_at(p).is_none()
    }

    /// Compares the realm with what it was a few seconds ago.
    pub(super) fn watch(&self, c: usize, map: &Map, d: &mut Desk) {
        let civ = &self.civs[c];
        let id = CivId(c as u16);
        let day = d.day;
        let mut s = std::mem::take(&mut d.r.seen);
        let first = !std::mem::replace(&mut s.ready, true);
        let home = self.capital(id);
        let town = self.towns_first(c).unwrap_or_default();

        let towns: Vec<(u32, String)> = (self.buildings.iter())
            .filter(|b| b.owner == id && b.is_town() && b.done)
            .map(|b| (b.id.0, b.name.clone().unwrap_or_default()))
            .collect();
        let wars: Vec<u16> = (0..self.civs.len() as u16)
            .filter(|o| usize::from(*o) != c && self.relation(id, CivId(*o)) == Relation::War)
            .collect();
        let wonders: Vec<BuildingKind> = self.wonders_of(id).map(|w| w.0).collect();
        let governors: Vec<(u32, String)> = civ
            .life
            .governors
            .iter()
            .map(|g| (g.id, g.name().to_string()))
            .collect();
        let kept: Vec<(u32, Faith)> = (towns.iter())
            .filter_map(|t| Some((t.0, self.faiths.kept_in(BuildingId(t.0))?)))
            .collect();
        let sick = civ.temp(T::Sickness).is_some();
        let hungry = if s.hungry { civ.hungry > 0 } else { civ.hungry > 40 };
        let broke = if s.broke { civ.broke > 0 } else { civ.broke > 40 };
        let name_of = |o: u16| self.civs[usize::from(o)].name.clone();

        if first {
            d.news(News::Founded, "", "", "", &town, 0);
            s.crowd = civ.pop / 50;
        } else {
            // Towns that change hands are reported by `folk_captured`.
            for t in towns.iter().filter(|t| !s.towns.iter().any(|o| o.0 == t.0)) {
                d.news(News::NewTown, "", "", "", &t.1, 0);
            }
            for o in wars.iter().filter(|o| !s.wars.contains(o)) {
                d.r.report(Item::new(News::War, "", &name_of(*o), "", "", 0));
            }
            for o in s.wars.iter().filter(|o| !wars.contains(o)) {
                if self.living(CivId(*o)).is_some() {
                    d.r.report(Item::new(News::Peace, "", &name_of(*o), "", "", 0));
                }
            }
            for w in wonders.iter().filter(|w| !s.wonders.contains(w)) {
                d.news(News::Wonder, "", "", &w.word(), &town, 0);
                s.fresh.push((*w, day.max(0) as u32));
                let hands = self.pick(d, |p, sim| p.duty == Duty::Free && sim.is_adult(p, day));
                if let Some(who) = hands {
                    self.honour(c, who, Fame::LastStone, &w.word(), d);
                }
                for _ in 0..3 {
                    if let Some(p) = self.pick(d, |p, sim| !p.away() && sim.is_adult(p, day)) {
                        d.write(p, Chapter::SawWonder, 0);
                    }
                }
            }
            if civ.age.index() as u8 > s.age {
                d.news(News::NewAge, "", "", &civ.age.word(), "", 0);
                let shelves = [BuildingKind::Library, BuildingKind::University];
                if let Some(who) = self.at_work(map, d, &shelves) {
                    self.honour(c, who, Fame::FirstScholar, &civ.age.word(), d);
                }
            }
            let new = civ.tech_mask & !s.techs;
            if let Some(t) = Tech::ALL.iter().find(|t| new >> t.index() & 1 == 1) {
                d.news(News::Learnt, "", "", &t.word(), "", 0);
            }
            for k in BuildingKind::in_play().filter(|k| (civ.built & !s.built) >> k.index() & 1 == 1) {
                if !k.is_wonder() && !matches!(k, BuildingKind::Wall | BuildingKind::Gate | BuildingKind::TownCenter) {
                    let there = (self.buildings.iter()).rfind(|b| b.owner == id && b.kind == k && b.done);
                    let town = there.map_or_else(|| town.clone(), |b| self.hall_name(b.town));
                    d.news(News::NewBuilding, "", "", &k.word(), &town, 0);
                    s.fresh.push((k, day.max(0) as u32));
                }
            }
            for g in governors.iter().filter(|g| !s.governors.iter().any(|o| o.0 == g.0)) {
                let post = civ.life.governors.iter().find(|x| x.id == g.0).and_then(|x| x.town);
                let post = post.map_or_else(|| town.clone(), |t| self.hall_name(t));
                d.news(News::GovernorCame, &g.1, "", "", &post, 0);
            }
            for g in s.governors.iter().filter(|g| !governors.iter().any(|o| o.0 == g.0)) {
                d.news(News::GovernorWent, &g.1, "", "", "", 0);
            }
            for k in kept.iter().filter(|k| !s.kept.contains(k)) {
                let name = self.hall_name(BuildingId(k.0));
                let cradle = self.faiths.creed(k.1).is_some_and(|f| f.cradle.0 == k.0);
                let what = if cradle { News::FaithFounded } else { News::FaithArrived };
                d.news(what, "", "", &k.1.word(), &name, 0);
                if cradle && let Some(p) = self.pick(d, |p, sim| !p.away() && sim.is_adult(p, day)) {
                    d.write(p, Chapter::Turned, 0);
                }
            }
            if let Some(old) = s.taxes.filter(|t| *t != civ.taxes) {
                let up = civ.taxes.index() > old.index();
                d.news(if up { News::TaxesUp } else { News::TaxesDown }, "", "", "", "", 0);
            }
            if hungry && !s.hungry {
                d.news(News::HungerCame, "", "", "", "", 0);
            }
            if !hungry && s.hungry {
                d.news(News::HungerWent, "", "", "", "", 0);
                let kitchens = [
                    BuildingKind::Farm,
                    BuildingKind::Fishery,
                    BuildingKind::Forager,
                    BuildingKind::Market,
                ];
                if let Some(who) = self.at_work(map, d, &kitchens) {
                    self.honour(c, who, Fame::FedTheTown, "", d);
                }
                self.all_remember(d, Chapter::Hungry, 0.25);
            }
            if sick && !s.sick {
                d.news(News::SicknessCame, "", "", "", "", 0);
            }
            if !sick && s.sick {
                d.news(News::SicknessWent, "", "", "", "", 0);
                if let Some(who) = self.at_work(map, d, &[BuildingKind::Healer, BuildingKind::Bathhouse]) {
                    self.honour(c, who, Fame::SickbedSaint, "", d);
                }
                self.all_remember(d, Chapter::Sick, 0.12);
            }
            if broke && !s.broke {
                d.news(News::Broke, "", "", "", "", 0);
            }
            if civ.explored_sites > s.sites {
                d.news(News::RuinsFound, "", "", "", "", 0);
                // Children get everywhere, and come back with mud on them.
                let young = self.pick(d, |p, _| (6..GROWN_UP).contains(&p.age(day)) && !p.away());
                if let Some(who) = young
                    && d.rng.chance(0.4)
                {
                    self.honour(c, who, Fame::FoundTheRuins, "", d);
                }
            }
            if civ.camps_cleared > s.camps {
                d.news(News::CampGone, "", "", "", "", 0);
                let fresh = (self.units.iter())
                    .filter(|u| u.owner == Some(id) && u.kind.is_military())
                    .max_by_key(|u| (u.last_fight, u.id))
                    .map(|u| u.id.0);
                if let Some(who) = fresh.and_then(|u| self.pick(d, |p, _| p.duty == Duty::March(u))) {
                    self.honour(c, who, Fame::CampBreaker, "", d);
                }
            }
            if civ.trades / 18 > s.trades / 18 {
                let road = (map.squads.iter())
                    .filter(|s| s.kind.trades())
                    .map(|s| s.id)
                    .max_by_key(|i| mix(*i, 3));
                if let Some(who) = road.and_then(|u| self.pick(d, |p, _| p.duty == Duty::March(u))) {
                    self.honour(c, who, Fame::LongRoad, "", d);
                }
            }
            let feast = civ.life.feast.map(|f| f.0.word());
            if let Some(what) = feast.as_ref().filter(|_| !s.feasting) {
                d.news(News::Festival, "", "", what, "", 0);
            }
            s.feasting = feast.is_some();
            let crowd = civ.pop / 50;
            if crowd > s.crowd {
                s.crowd = crowd;
                d.news(News::Milestone, "", "", "", "", crowd * 50);
            }
            let hit = (self.buildings.iter())
                .filter(|b| b.owner == id && b.last_hit > 0)
                .map(|b| b.last_hit)
                .max()
                .unwrap_or(0);
            if hit > s.raided + 2 * MINUTE {
                // Not while at war: then it has another name.
                if wars.is_empty() {
                    d.news(News::Raid, "", "", "", "", 0);
                }
                s.raided = hit;
            }
            let since = self.tick.saturating_sub(BEAT);
            let wild = (self.annals.events.iter().rev())
                .take_while(|e| e.tick > since)
                .filter(|e| e.kind == ChronicleKind::Wild && e.civ == Some(id));
            for e in wild {
                d.news(News::Wild, "", "", &e.text, "", 0);
            }
            for r in &d.r.ruined.clone() {
                // A burnt house has a page in every story from under its roof already.
                if d.r.houses.contains_key(r) {
                    d.news(News::Burnt, "", "", &BuildingKind::House.word(), &town, 0);
                }
            }
        }
        s.fresh.retain(|f| f.1 as i32 >= day - 4);
        s.fresh.truncate(8);
        (s.age, s.sites, s.camps, s.trades) =
            (civ.age.index() as u8, civ.explored_sites, civ.camps_cleared, civ.trades);
        (s.techs, s.built, s.taxes) = (civ.tech_mask, civ.built, Some(civ.taxes));
        (s.towns, s.wars, s.wonders, s.governors, s.kept) = (towns, wars, wonders, governors, kept);
        (s.hungry, s.sick, s.broke) = (hungry, sick, broke);
        // Set by `honour` in the meantime.
        s.stirred |= d.r.seen.stirred;
        d.r.seen = s;

        self.squads_step(c, map, d);
        self.quiet_fame(c, map, d);
        self.tend_stones(c, home, d);
    }

    fn towns_first(&self, c: usize) -> Option<String> {
        let id = CivId(c as u16);
        (self.buildings.iter())
            .find(|b| b.owner == id && b.is_town())
            .and_then(|b| b.name.clone())
    }

    fn is_adult(&self, p: &Person, day: i32) -> bool {
        (GROWN_UP..ELDERLY + 12).contains(&p.age(day))
    }

    /// Anybody who fits.
    fn pick(&self, d: &mut Desk, fits: impl Fn(&Person, &Sim) -> bool) -> Option<u32> {
        let all: Vec<u32> = d.r.people.iter().filter(|p| fits(p, self)).map(|p| p.id).collect();
        (!all.is_empty()).then(|| all[d.rng.below(all.len())])
    }

    /// Whoever has done one of these jobs the longest.
    fn at_work(&self, map: &Map, d: &Desk, kinds: &[BuildingKind]) -> Option<u32> {
        let day = d.day;
        (d.r.people.iter())
            .filter(|p| p.grown(day) && !d.r.is_famous(p.id))
            .filter(|p| match p.duty {
                Duty::Work(id) => map.shop(id).is_some_and(|s| kinds.contains(&map.shops[s].kind)),
                _ => false,
            })
            .min_by_key(|p| (p.page(Chapter::TookWork).map_or(0, |t| t.day), p.id))
            .map(|p| p.id)
    }

    /// Something everybody went through, though not everybody talks about it.
    fn all_remember(&self, d: &mut Desk, what: Chapter, share: f32) {
        let day = d.day;
        let told: Vec<u32> = (d.r.people.iter())
            .filter(|p| p.age(day) >= 8 && !p.wrote_since(what, day - 12) && mixf(p.id, day as u32) < share)
            .map(|p| p.id)
            .collect();
        for id in told {
            d.write(id, what, 0);
        }
    }

    /// Wounds, and those who carry them.
    fn squads_step(&self, c: usize, map: &Map, d: &mut Desk) {
        for m in &map.squads {
            let s = d.r.squads.entry(m.id).or_insert(Squad {
                kind: m.kind,
                worst: m.hp,
                hp: m.hp,
            });
            s.hp = m.hp;
            let before = s.worst;
            s.worst = if m.hp > 0.95 { m.hp } else { s.worst.min(m.hp) };
            // One bad moment is one wound, however long it goes on.
            if !(before >= 0.5 && s.worst < 0.5) || !m.kind.is_military() {
                continue;
            }
            let Some(id) = self.pick(d, |p, _| p.duty == Duty::March(m.id)) else {
                continue;
            };
            let scars =
                d.r.get(id)
                    .map_or(0, |p| p.tale.iter().filter(|t| t.what == Chapter::Wounded).count());
            d.write(id, Chapter::Wounded, 0);
            if scars >= 1 {
                self.honour(c, id, Fame::TwiceWounded, "", d);
            }
        }
    }

    /// What people become known for without anything happening.
    fn quiet_fame(&self, c: usize, map: &Map, d: &mut Desk) {
        if d.now < d.r.next_fame || d.r.people.len() < 24 {
            return;
        }
        let day = d.day;
        if d.r.holder(Fame::Eldest).is_none() {
            let oldest =
                d.r.people
                    .iter()
                    .filter(|p| !p.away())
                    .max_by_key(|p| (p.age(day), p.id));
            if let Some(id) = oldest.filter(|p| p.age(day) >= 72).map(|p| p.id) {
                self.honour(c, id, Fame::Eldest, "", d);
                return;
            }
        }
        if d.r.holder(Fame::HundredthTool).is_none()
            && d.r.seen.tools >= 100.0
            && let Some(id) = self.at_work(map, d, &[BuildingKind::Toolsmith])
        {
            // The next one is known for the next hundred, once this one is gone.
            if self.honour(c, id, Fame::HundredthTool, "", d) {
                d.r.seen.tools = 0.0;
            }
            return;
        }
        if d.r.holder(Fame::FullHouse).is_none() {
            let mut kids: BTreeMap<u32, u32> = BTreeMap::new();
            for p in &d.r.people {
                for q in p.parents.iter().filter(|q| **q > 0) {
                    *kids.entry(*q).or_default() += 1;
                }
            }
            let most = (kids.iter())
                .find(|(q, n)| **n >= 6 && d.r.get(**q).is_some())
                .map(|k| *k.0);
            if let Some(id) = most {
                self.honour(c, id, Fame::FullHouse, "", d);
                return;
            }
        }
        if d.r.holder(Fame::VoiceOfFaith).is_none() && !d.r.seen.kept.is_empty() && d.rng.chance(0.02) {
            let door = [BuildingKind::Temple, BuildingKind::GrandCathedral, BuildingKind::Shrine];
            if let Some(id) = self.at_work(map, d, &door) {
                self.honour(c, id, Fame::VoiceOfFaith, "", d);
                return;
            }
        }
        if d.r.holder(Fame::LifeOfTheFeast).is_none() {
            let danced = |p: &Person| p.tale.iter().filter(|t| t.what == Chapter::Feasted).count();
            let merry = d.r.people.iter().find(|p| p.grown(day) && danced(p) >= 2).map(|p| p.id);
            if let Some(id) = merry {
                self.honour(c, id, Fame::LifeOfTheFeast, "", d);
            }
        }
    }

    /// Whether a realm knows what stands on a tile right now.
    pub(super) fn in_view(&self, c: usize, p: TilePos) -> bool {
        let civ = CivId(c as u16);
        self.can_see(civ, p) || self.tile(p).owner == Some(civ)
    }

    /// Remembers every stone in view, ours or not, as it stands now.
    pub(super) fn note_stones(&self, c: usize, d: &mut Desk) {
        let all = self.folk.realms.iter().flat_map(|r| &r.stones).chain(&d.r.stones);
        let now: Vec<Stone> = all.filter(|s| self.in_view(c, s.at)).cloned().collect();
        // Where one stood and stands no longer, it is forgotten.
        (d.r.met).retain(|s| !self.in_view(c, s.at) && !now.iter().any(|n| n.is(s)));
        d.r.met.extend(now);
    }

    /// Stones make way for roads and houses, and find another place nearby.
    fn tend_stones(&self, c: usize, home: Option<TilePos>, d: &mut Desk) {
        let civ = CivId(c as u16);
        for i in 0..d.r.stones.len() {
            let s = &d.r.stones[i];
            let t = self.tile(s.at);
            // In a town that was lost they stand where they stood.
            let here = t.owner.is_some_and(|o| o != civ) && self.land.building_at(s.at).is_none() && !t.road;
            if here || self.stands_free(civ, s.at) {
                continue;
            }
            let (near, statue) = (s.at.center(), s.statue);
            let to = (self.plot(c, near, statue, &d.r.stones))
                .or_else(|| home.and_then(|h| self.plot(c, h.center(), statue, &d.r.stones)));
            if let Some(to) = to {
                d.r.stones[i].at = to;
            }
        }
    }

    // --- families ---------------------------------------------------------------------------------------------------

    /// Weddings, quarrels and pies over the fence.
    pub(super) fn mingle(&self, c: usize, map: &Map, d: &mut Desk) {
        self.matchmake(d);
        if d.now < d.r.next_bond || map.homes.len() < 4 {
            return;
        }
        d.r.next_bond = d.now + (d.rng.range(0.6, 1.6) * MINUTE as f32) as u64;
        let feuds = d.r.bonds.iter().filter(|b| b.feud).count();
        // Time heals, now and then with help.
        if feuds > 0 && d.rng.chance(0.18) {
            let old: Vec<usize> = (0..d.r.bonds.len())
                .filter(|i| d.r.bonds[*i].feud && d.now > d.r.bonds[*i].since + 12 * MINUTE)
                .collect();
            if !old.is_empty() {
                let i = old[d.rng.below(old.len())];
                let heads = d.r.bonds[i].heads;
                self.reconcile(i, d);
                self.credit_peace(c, heads, d);
                return;
            }
        }
        if d.r.bonds.len() >= (map.homes.len() / 3).min(24) {
            return;
        }
        let day = d.day;
        let h = d.rng.below(map.homes.len());
        let near: Vec<usize> = (0..map.homes.len())
            .filter(|o| *o != h && map.homes[*o].at.dist(map.homes[h].at) < EARSHOT)
            .filter(|o| !map.homes[*o].hall)
            .collect();
        if near.is_empty() || map.homes[h].hall {
            return;
        }
        let o = near[d.rng.below(near.len())];
        let head = |home: u32| {
            d.r.under_roof(home)
                .filter(|p| p.grown(day))
                .max_by_key(|p| (!p.single(), p.age(day), p.id))
        };
        let (Some(a), Some(b)) = (head(map.homes[h].id), head(map.homes[o].id)) else {
            return;
        };
        let busy = |id: u32| d.r.bonds.iter().filter(|b| b.heads.contains(&id)).count() >= 2;
        if a.kin_of(b) || busy(a.id) || busy(b.id) || a.name.same_family(b.name) {
            return;
        }
        if d.r
            .bonds
            .iter()
            .any(|x| x.heads.contains(&a.id) && x.heads.contains(&b.id))
        {
            return;
        }
        // Some people only ever make friends.
        let sour = |p: &Person| {
            matches!(
                p.nature(),
                Nature::Prickly | Nature::Stubborn | Nature::Proud | Nature::Nosy
            )
        };
        let odds = 0.3 + 0.2 * f32::from(u8::from(sour(a)) + u8::from(sour(b)));
        let (a, an, b, bn) = (a.id, a.name, b.id, b.name);
        let feud = d.rng.chance(odds) && feuds < 6;
        let causes = if feud { FEUD_CAUSES } else { FRIEND_CAUSES };
        let cause = d.rng.below(causes.len());
        d.r.bonds.push(Bond {
            heads: [a, b],
            feud,
            cause: cause as u8,
            since: d.now,
        });
        let what = if feud { Chapter::FellOut } else { Chapter::MadeFriends };
        d.write(a, what, bn.0);
        d.write(b, what, an.0);
        if feud {
            d.news(News::Quarrel, an.family_name(), bn.family_name(), causes[cause], "", 0);
        }
    }

    /// A feud turns into its opposite.
    fn reconcile(&self, i: usize, d: &mut Desk) {
        let [a, b] = d.r.bonds[i].heads;
        d.r.bonds[i].feud = false;
        d.r.bonds[i].since = d.now;
        d.r.bonds[i].cause = (mix(a, b) as usize % FRIEND_CAUSES.len()) as u8;
        let name = |id: u32| d.r.get(id).map_or(Name::default(), |p| p.name);
        let (an, bn) = (name(a), name(b));
        d.write(a, Chapter::MadeUp, bn.0);
        d.write(b, Chapter::MadeUp, an.0);
        d.news(News::MadeUp, an.family_name(), bn.family_name(), "", "", 0);
    }

    /// Somebody who lives close by gets the thanks.
    fn credit_peace(&self, c: usize, heads: [u32; 2], d: &mut Desk) {
        let day = d.day;
        let gentle = |p: &Person| matches!(p.nature(), Nature::Gentle | Nature::Patient | Nature::Cheerful);
        let who = self.pick(d, |p, _| {
            p.age(day) >= 30 && p.home > 0 && !heads.contains(&p.id) && gentle(p)
        });
        if let Some(id) = who {
            self.honour(c, id, Fame::Peacemaker, "", d);
        }
    }

    // --- dilemmas ---------------------------------------------------------------------------------------------------

    /// Borrows the register of a realm for something that happens outside of its turn.
    pub(super) fn at_desk<R>(&mut self, c: usize, f: impl FnOnce(&Sim, &mut Desk) -> R) -> Option<R> {
        let r = std::mem::take(self.folk.realms.get_mut(c)?);
        let mut next = self.folk.next;
        let mut d = Desk {
            r,
            rng: self.folk.rng.clone(),
            next: &mut next,
            day: self.day(),
            now: self.tick,
            out: Vec::new(),
            book: Vec::new(),
        };
        let result = f(self, &mut d);
        let Desk { r, rng, out, book, .. } = d;
        self.folk.realms[c] = r;
        self.folk.rng = rng;
        self.folk.next = next;
        self.civs[c].mods_dirty = true;
        for (kind, text, at) in out {
            self.tell(CivId(c as u16), kind, text, at);
        }
        self.enter(c, book);
        Some(result)
    }

    /// Two who could marry, from families that are not speaking.
    fn star_crossed(&self, c: usize) -> Option<(usize, [u32; 2])> {
        let r = self.folk.realm(c)?;
        let day = self.day();
        let single = |home: u32| {
            r.under_roof(home)
                .find(|p| p.single() && (GROWN_UP + 2..45).contains(&p.age(day)))
        };
        (r.bonds.iter().enumerate()).filter(|(_, b)| b.feud).find_map(|(i, b)| {
            let [x, y] = b.heads.map(|h| r.get(h).map_or(0, |p| p.home));
            let (p, q) = (single(x)?, single(y)?);
            let near = p.age(day).abs_diff(q.age(day)) <= 12;
            (p.name.woman() != q.name.woman() && near && !p.kin_of(q)).then_some((i, [p.id, q.id]))
        })
    }

    /// Somebody the town could be proud of in stone.
    fn worthy(&self, c: usize) -> Option<u32> {
        let r = self.folk.realm(c)?;
        (r.famous.iter())
            .filter(|f| f.1 != Fame::Foundling && !r.stones.iter().any(|s| s.statue && s.id == f.0))
            .filter(|f| r.get(f.0).is_some_and(|p| !p.away()))
            .max_by_key(|f| (mix(f.0, 21), f.0))
            .map(|f| f.0)
    }

    pub(crate) fn folk_dilemma_fits(&self, c: usize, d: Dilemma) -> bool {
        let Some(r) = self.folk.realm(c) else { return false };
        match d {
            D::TwoFences => r.bonds.iter().any(|b| b.feud),
            D::AcrossTheFence => self.star_crossed(c).is_some(),
            D::EmptyPlinth => self.civs[c].pop >= 45 && self.worthy(c).is_some(),
            D::LongestMemory => r.holder(Fame::Eldest).is_some(),
            _ => false,
        }
    }

    /// Whom of its people a dilemma is about.
    pub(crate) fn folk_cast(&self, c: usize, d: Dilemma) -> Vec<u32> {
        let Some(r) = self.folk.realm(c) else { return Vec::new() };
        match d {
            D::TwoFences => {
                let feud = r.bonds.iter().filter(|b| b.feud).max_by_key(|b| b.since);
                feud.map_or_else(Vec::new, |b| b.heads.to_vec())
            }
            D::AcrossTheFence => self.star_crossed(c).map_or_else(Vec::new, |x| x.1.to_vec()),
            D::EmptyPlinth => self.worthy(c).into_iter().collect(),
            D::LongestMemory => r.holder(Fame::Eldest).into_iter().collect(),
            D::FoundlingGrown => r.holder(Fame::Foundling).into_iter().collect(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn person_name(&self, c: usize, id: u32) -> Option<String> {
        self.folk.realm(c)?.get(id).map(|p| p.name.text())
    }

    /// Outcomes of the dilemmas about people. Any price has been paid.
    pub(crate) fn folk_story(&mut self, c: usize, d: Dilemma, option: u8, about: &[u32]) -> String {
        let until = |days: u64| self.tick + days * TICKS_PER_DAY;
        let (short, long) = (until(1), until(2));
        match (d, option) {
            (D::TwoFences, 0) => {
                self.civs[c].gain(Resource::Gold, 60.0);
                say!("One family keeps the ladder. The other has bought a taller one: +60 gold.")
            }
            (D::TwoFences, 1) => {
                self.settle_feud(c, about, true);
                self.civs[c].set_temp(T::SharedWall, long);
                say!("It takes both families four days. By the third they are arguing about somebody else.")
            }
            (D::TwoFences, _) => {
                self.civs[c].set_temp(T::ShortLadders, long);
                say!("The hall now has two ladders. The street has none, and several cats on roofs.")
            }
            (D::AcrossTheFence, 0 | 1) => {
                let wed = about.to_vec();
                self.settle_feud(c, about, false);
                self.at_desk(c, |sim, d| {
                    if let [a, b] = wed[..] {
                        sim.marry(a, b, d);
                    }
                });
                if option == 0 {
                    self.civs[c].set_temp(T::FenceWedding, long);
                    say!(
                        "The two families sit on two sides of the hall until the dancing. After that nobody can find the middle."
                    )
                } else {
                    self.add_culture(c, 20.0);
                    say!(
                        "Two witnesses, one cockerel and a very pink sky. The families find out at breakfast, and cry: +20 culture."
                    )
                }
            }
            (D::AcrossTheFence, _) => {
                self.civs[c].set_temp(T::ShortLadders, short);
                say!("They wait until Tuesday. Then there is a ladder at a window, and a note.")
            }
            (D::EmptyPlinth, 0) => {
                self.add_culture(c, 90.0);
                let who = about.first().copied().unwrap_or(0);
                let name = self.at_desk(c, |sim, d| sim.unveil(c, who, d)).flatten();
                match name {
                    Some(name) => {
                        say!(
                            "{name} is up there now, life size and a little over. The pigeons have been told: +90 culture.",
                            name
                        )
                    }
                    None => say!("The likeness is good. It is a likeness of the mason: +90 culture."),
                }
            }
            (D::EmptyPlinth, 1) => {
                self.civs[c].set_temp(T::NamedBench, long);
                say!("It faces west. There is somebody on it every evening, and usually somebody else waiting.")
            }
            (D::EmptyPlinth, _) => {
                say!(
                    "You say it at supper, in front of everybody. There is a silence, and then somebody has something in one eye."
                )
            }
            (D::LongestMemory, 0) => {
                self.add_knowledge(c, 100.0);
                say!(
                    "Eleven volumes. The scribe has asked for more ink and a cushion, and is not to be interrupted: +100 knowledge."
                )
            }
            (D::LongestMemory, 1) => {
                self.add_culture(c, 60.0);
                say!(
                    "They sit on the floor with their mouths open. By evening the whole street knows the bit about the pig: +60 culture."
                )
            }
            _ => say!("You get as far as the door by midnight. It was a very good bit about a pig, at that."),
        }
    }

    fn settle_feud(&mut self, c: usize, about: &[u32], thanks: bool) {
        let about = about.to_vec();
        self.at_desk(c, |sim, d| {
            let homes: Vec<u32> = about.iter().filter_map(|a| d.r.get(*a)).map(|p| p.home).collect();
            let theirs =
                |id: &u32| about.contains(id) || d.r.get(*id).is_some_and(|p| p.home > 0 && homes.contains(&p.home));
            let i = d.r.bonds.iter().position(|b| b.feud && b.heads.iter().all(theirs));
            if let Some(i) = i {
                let heads = d.r.bonds[i].heads;
                sim.reconcile(i, d);
                if thanks {
                    sim.credit_peace(c, heads, d);
                }
            }
        });
    }

    fn unveil(&self, c: usize, id: u32, d: &mut Desk) -> Option<String> {
        let p = d.r.get(id)?.clone();
        let fame = d.r.famous.iter().find(|f| f.0 == id).map(|f| f.1);
        let hall = self.buildings.get(p.home).map(|b| b.town);
        let near = hall.and_then(|h| self.buildings.get(h.0)).map(Building::center);
        let near = near.or_else(|| self.capital(CivId(c as u16)).map(TilePos::center));
        self.set_stone(c, &p, fame, false, true, near, d);
        d.write(id, Chapter::Honoured, 0);
        let name = p.name.text();
        let town = hall.map_or_else(|| self.towns_first(c).unwrap_or_default(), |h| self.hall_name(h));
        d.news(News::Statue, &name, "", "", &town, 0);
        let k = mix(id, 33) as usize % BOOK_STATUE.len();
        d.book.push(fill(BOOK_STATUE[k], &[("name", &name), ("town", &town)]));
        Some(name)
    }

    /// Called for every dilemma that has been answered, whoever it was about.
    pub(crate) fn folk_hears(&mut self, c: usize, d: Dilemma, option: u8) {
        let Some(r) = self.folk.realms.get_mut(c) else { return };
        match (d, option) {
            (D::Foundling, o) => r.basket = o + 1,
            (d, _) if d.feast().is_some() => {}
            _ => r.report(Item::new(News::Settled, "", "", &d.word(), "", 0)),
        }
    }

    /// Who made a festival worth going to. Returns a sentence about somebody famous, if one was there.
    pub(crate) fn folk_feast(&mut self, c: usize) -> Option<String> {
        self.at_desk(c, |sim, d| {
            let day = d.day;
            for _ in 0..3 {
                // Those who danced last time are first on the floor again.
                let regular = sim.pick(d, |p, _| {
                    !p.away() && p.page(Chapter::Feasted).is_some() && p.grown(day)
                });
                let anyone = sim.pick(d, |p, _| !p.away() && p.grown(day));
                let who = if d.rng.chance(0.4) { regular.or(anyone) } else { anyone };
                if let Some(id) = who
                    && !d.r.get(id).is_some_and(|p| p.wrote_since(Chapter::Feasted, day - 2))
                {
                    d.write(id, Chapter::Feasted, 0);
                }
            }
            let known: Vec<u32> = (d.r.famous.iter().map(|f| f.0))
                .filter(|f| d.r.get(*f).is_some_and(|p| !p.away() && p.age(day) >= 12))
                .collect();
            if known.is_empty() {
                return None;
            }
            let id = known[d.rng.below(known.len())];
            let dice = d.rng.u32();
            let k = d.r.turn(210, AT_THE_FEAST.len(), dice);
            let name = d.r.get(id)?.name.text();
            Some(fill(AT_THE_FEAST[k], &[("name", &name)]))
        })
        .flatten()
    }

    // --- offices ----------------------------------------------------------------------------------------------------

    /// One of our own who could take up an office, now and then: known, grown up and free to go.
    pub(crate) fn folk_volunteer(&mut self, c: usize, chance: f32) -> Option<Volunteer> {
        let taken: Vec<u32> = (self.civs[c].life.candidates.iter())
            .chain(&self.civs[c].life.governors)
            .filter_map(|g| g.own.as_ref().map(|o| o.id))
            // Nor somebody who is asking to be a hero just now.
            .chain(self.heroes.asking(c))
            .collect();
        self.at_desk(c, |sim, d| {
            let day = d.day;
            let known = |p: &Person| d.r.is_famous(p.id) || d.r.pins.contains(&p.id);
            let fit: Vec<u32> = (d.r.people.iter())
                .filter(|p| known(p) && (GROWN_UP + 3..ELDERLY + 8).contains(&p.age(day)))
                .filter(|p| matches!(p.duty, Duty::Free | Duty::Work(_)) && !taken.contains(&p.id))
                .map(|p| p.id)
                .collect();
            if fit.is_empty() || !d.rng.chance(chance) {
                return None;
            }
            let p = d.r.get(fit[d.rng.below(fit.len())])?;
            let _ = sim;
            Some(Volunteer {
                id: p.id,
                name: p.name.text(),
                face: look::face(p.look, p.age(day)),
            })
        })
        .flatten()
    }

    /// Clears up after those who are no longer in the register but were down for an office, or who have found something
    /// else to do while they waited for one.
    pub(crate) fn vacate(&mut self, c: usize) {
        let Some(r) = self.folk.realms.get(c) else { return };
        let gone = |o: &Option<Volunteer>| o.as_ref().is_some_and(|o| r.get(o.id).is_none());
        let life = &mut self.civs[c].life;
        let mut told: Vec<String> = Vec::new();
        // Somebody else has been waiting in the corridor, and under another name the agent's work goes on.
        let busy = |o: &Option<Volunteer>| {
            let p = o.as_ref().and_then(|o| r.get(o.id));
            p.is_some_and(|p| !matches!(p.duty, Duty::Free | Duty::Work(_)))
        };
        for g in (life.candidates.iter_mut()).filter(|g| gone(&g.own) || busy(&g.own)) {
            let old = g.name().to_string();
            g.own = None;
            told.push(fill(NO_LONGER_WAITING, &[("name", &old), ("other", g.name())]));
        }
        for a in life.cloak.agents.iter_mut().filter(|a| gone(&a.own)) {
            let old = a.name();
            a.own = None;
            told.push(fill(TOOK_OVER_ERRANDS, &[("name", &old), ("other", &a.name())]));
        }
        for text in told {
            self.tell(CivId(c as u16), NoticeKind::Info, text, None);
        }
    }

    /// Somebody of ours takes up an office, or gives it up again.
    pub(crate) fn folk_office(&mut self, c: usize, id: u32, office: Office) {
        self.at_desk(c, |sim, d| {
            let (duty, page) = match office {
                Office::Governor => (Duty::Govern, Chapter::TookOffice),
                Office::Agent => (Duty::Errands, Chapter::WentQuiet),
                Office::None => (Duty::Free, Chapter::LeftOffice),
                Office::Dead => {
                    sim.bury(c, id, super::years::End::Age, d);
                    // The numbers know nothing of it yet; somebody else will turn up.
                    return;
                }
            };
            if let Some(p) = d.r.get_mut(id) {
                p.duty = duty;
                d.write(id, page, 0);
            }
        });
    }
}

/// Somebody of ours who applies for an office.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Volunteer {
    pub id: u32,
    pub name: String,
    pub face: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Office {
    Governor,
    Agent,
    None,
    Dead,
}

/// What may be carved on a stone.
pub(super) fn words(fame: Option<Fame>, calling: Option<Calling>, fell: bool, statue: bool) -> &'static [&'static str] {
    match fame {
        _ if statue => PLINTHS,
        _ if calling.is_some() => HERO_STONES,
        // Whatever they were known for, this is how it ended.
        _ if fell => EPITAPHS_FALLEN,
        Some(f) => f.def().epitaphs,
        None => EPITAPHS,
    }
}
