//! A guiding chain for newcomers, then an endless supply of ambitions.

use crate::*;
use BuildingKind as B;
use Resource::*;
use hm_words::{known, many, mark, say};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Goal {
    Build(BuildingKind),
    /// Forager's huts and fisheries both count.
    GatherFood,
    HouseTier(u8),
    People,
    Techs,
    Reach(Age),
    Sites,
    Camps,
    Trades,
    Routes,
    Towns,
    Stock(Resource),
    Culture,
    Soldiers,
    Allies,
    Ships,
    Islands,
    Heroes,
    Expeditions,
    Relics,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Ambition {
    pub goal: Goal,
    pub amount: u32,
    pub reward: (Resource, f32),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Goals {
    /// Only humans get guidance.
    pub active: bool,
    /// Tutorial steps already completed, as a bit mask.
    pub learned: u32,
    pub ambitions: Vec<Ambition>,
    /// Ambitions fulfilled so far.
    pub fulfilled: u32,
}

pub(crate) struct Lesson {
    id: &'static str,
    title: &'static str,
    hint: &'static str,
    pub goal: Goal,
    amount: u32,
    reward: (Resource, f32),
}

const fn lesson(
    id: &'static str,
    title: &'static str,
    hint: &'static str,
    goal: Goal,
    amount: u32,
    reward: (Resource, f32),
) -> Lesson {
    Lesson {
        id,
        title,
        hint,
        goal,
        amount,
        reward,
    }
}

pub(crate) const LESSONS: &[Lesson] = &[
    lesson(
        "first_lumber",
        mark!("Gather wood"),
        mark!("Build a Lumber Camp next to woodland. The more trees within reach, the faster it works."),
        Goal::Build(B::LumberCamp),
        1,
        (Wood, 40.0),
    ),
    lesson(
        "first_food",
        mark!("Something for the pot"),
        mark!("Build a Forager's Hut among trees and berry bushes, or a Fishery on the shore beside a shoal."),
        Goal::GatherFood,
        1,
        (Food, 50.0),
    ),
    lesson(
        "first_houses",
        mark!("A roof for everyone"),
        mark!("Build two Houses. Your people only grow in number while there are empty beds."),
        Goal::Build(B::House),
        2,
        (Wood, 50.0),
    ),
    lesson(
        "first_research",
        mark!("A bright idea"),
        mark!("Open the research tree and discover something. Agriculture feeds a growing town."),
        Goal::Techs,
        1,
        (Gold, 25.0),
    ),
    lesson(
        "first_water",
        mark!("Fresh water"),
        mark!("Dig a Well near your houses. Clean water keeps people healthy and helps huts become cottages."),
        Goal::Build(B::Well),
        1,
        (Stone, 30.0),
    ),
    lesson(
        "first_farm",
        mark!("Break new ground"),
        mark!("Research Agriculture and build a Farm on grass or, better still, meadow. Farms rest in winter."),
        Goal::Build(B::Farm),
        1,
        (Food, 80.0),
    ),
    lesson(
        "first_quarry",
        mark!("Set in stone"),
        mark!("Build a Quarry beside a stone outcrop. Wells, shrines and roads all need stone."),
        Goal::Build(B::Quarry),
        1,
        (Stone, 40.0),
    ),
    lesson(
        "first_faith",
        mark!("Give thanks"),
        mark!("Build a Shrine within reach of your houses. With water and faith nearby, a hut is ready to grow."),
        Goal::Build(B::Shrine),
        1,
        (Gold, 30.0),
    ),
    lesson(
        "first_cottage",
        mark!("Moving up"),
        mark!("Research Carpentry, saw some Planks at a Sawmill, and a hut with water and faith becomes a Cottage."),
        Goal::HouseTier(2),
        1,
        (Planks, 25.0),
    ),
    lesson(
        "first_sites",
        mark!("Beyond the hills"),
        mark!("Send your Scouts to ruins, shrines and huts in the wild, or let them explore on their own."),
        Goal::Sites,
        2,
        (Gold, 40.0),
    ),
    lesson(
        "first_thirty",
        mark!("A proper village"),
        mark!("Reach 30 citizens. Keep food coming in, beds free and spirits up."),
        Goal::People,
        30,
        (Food, 100.0),
    ),
    lesson(
        "first_hero",
        mark!("Somebody with good boots"),
        mark!(
            "Sooner or later somebody asks to take to the road for you. Open the page of heroes and take them into service."
        ),
        Goal::Heroes,
        1,
        (Gold, 30.0),
    ),
    lesson(
        "bronze_age",
        mark!("The Bronze Age"),
        mark!("Discover five technologies to enter the next age. Each age opens another policy slot."),
        Goal::Reach(Age::Bronze),
        1,
        (Tools, 10.0),
    ),
    lesson(
        "first_expedition",
        mark!("Gone to have a look"),
        mark!("Plan an expedition to a place on the map and see it through. Heroes ask you what to do along the way."),
        Goal::Expeditions,
        1,
        (Food, 80.0),
    ),
    lesson(
        "first_library",
        mark!("Written down"),
        mark!("Research Writing, then build a Library. It more than doubles how fast you learn."),
        Goal::Build(B::Library),
        1,
        (Gold, 50.0),
    ),
    lesson(
        "first_soldiers",
        mark!("Strong arms"),
        mark!(
            "Raiders test every young realm. Select your Town Hall and train two squads of Militia before they come."
        ),
        Goal::Soldiers,
        2,
        (Food, 80.0),
    ),
    lesson(
        "first_market",
        mark!("Open for business"),
        mark!("Research Trade and build a Market Square. It earns gold and lets you buy whatever you lack."),
        Goal::Build(B::Market),
        1,
        (Gold, 60.0),
    ),
    lesson(
        "first_route",
        mark!("The open road"),
        mark!("Train a Trade Caravan and give it a route between two towns, yours or a neighbour's."),
        Goal::Routes,
        1,
        (Gold, 80.0),
    ),
    lesson(
        "second_town",
        mark!("New horizons"),
        mark!("Train Settlers at your Town Hall, walk them beyond your borders and let them found a second town."),
        Goal::Towns,
        2,
        (Planks, 40.0),
    ),
    lesson(
        "first_tavern",
        mark!("Last orders"),
        mark!(
            "Research Brewing and open a Tavern. Entertainment lifts spirits, and a Townhouse will not do without it."
        ),
        Goal::Build(B::Tavern),
        1,
        (Ale, 20.0),
    ),
    lesson(
        "first_tools",
        mark!("Sharp and shiny"),
        mark!(
            "Bronze Working unlocks the Smelter and the Toolsmith. Ore becomes metal, metal becomes tools, and tools speed up all work."
        ),
        Goal::Build(B::Toolsmith),
        1,
        (Metal, 30.0),
    ),
    lesson(
        "iron_age",
        mark!("The Iron Age"),
        mark!("Discover thirteen technologies. Then the first wonders come within reach."),
        Goal::Reach(Age::Iron),
        1,
        (Gold, 120.0),
    ),
];

/// Open tutorial steps shown at once, and ambitions kept in play.
const SHOWN: usize = 3;

impl Sim {
    fn goal_progress(&self, c: usize, goal: Goal) -> u32 {
        let civ = &self.civs[c];
        let id = CivId(c as u16);
        let count = |f: &dyn Fn(&Building) -> bool| {
            (self.buildings.iter())
                .filter(|b| b.owner == id && b.done && f(b))
                .count() as u32
        };
        match goal {
            Goal::Build(k) => count(&|b| b.kind == k),
            Goal::GatherFood => count(&|b| matches!(b.kind, B::Forager | B::Fishery)),
            Goal::HouseTier(t) => count(&|b| b.kind == B::House && b.tier >= t),
            Goal::People => civ.pop,
            Goal::Techs => civ.tech_count(),
            Goal::Reach(a) => u32::from(civ.age >= a),
            Goal::Sites => civ.explored_sites,
            Goal::Camps => civ.camps_cleared,
            Goal::Trades => civ.trades,
            Goal::Routes => self.routes.iter().filter(|r| r.civ == id).count() as u32,
            Goal::Towns => count(&|b| b.is_town()),
            Goal::Stock(r) => civ.has(r) as u32,
            Goal::Culture => civ.culture as u32,
            Goal::Ships => (self.units.iter())
                .filter(|u| u.owner == Some(id) && u.kind.is_ship())
                .count() as u32,
            Goal::Islands => self.island_towns(id),
            Goal::Heroes => self.heroes_count(c),
            Goal::Expeditions => self.expeditions_done(c),
            Goal::Relics => self.relics_owned(c),
            Goal::Soldiers => (self.units.iter())
                .filter(|u| u.owner == Some(id) && u.kind.is_military())
                .count() as u32,
            Goal::Allies => (0..self.civs.len())
                .filter(|o| *o != c && self.relation(id, CivId(*o as u16)) == Relation::Allied)
                .count() as u32,
        }
    }

    /// Whether a goal can still be reached. Sites never come back, and there is only one of each wonder.
    fn achievable(&self, c: usize, goal: Goal, amount: u32) -> bool {
        let open = |camp: bool| {
            (self.pois.iter())
                .filter(|p| p.camp.is_some() == camp && p.spent.is_none())
                .count() as u32
        };
        match goal {
            Goal::Build(k) => {
                let taken = k.is_wonder()
                    && (self.buildings.iter()).any(|b| b.kind == k && b.done && usize::from(b.owner.0) != c);
                let ashore = !matches!(k, B::Dock | B::Shipyard) || self.has_coast(CivId(c as u16));
                !taken && ashore && k.def().tech.is_none_or(|t| t.def().age <= self.civs[c].age)
            }
            Goal::Sites => self.goal_progress(c, goal) + open(false) >= amount,
            Goal::Heroes | Goal::Expeditions | Goal::Relics => self.heroes_on(),
            Goal::Camps => self.cfg.raiders || self.goal_progress(c, goal) + open(true) >= amount,
            _ => true,
        }
    }

    /// Checks goals off and thinks up new ones.
    pub(crate) fn goals_step(&mut self, c: usize) {
        if !self.civs[c].goals.active {
            return;
        }
        let id = CivId(c as u16);
        let open: Vec<usize> = self.open_lessons(c).collect();
        for &i in &open {
            let l = &LESSONS[i];
            if self.goal_progress(c, l.goal) >= l.amount {
                self.civs[c].goals.learned |= 1 << i;
                self.grant(c, &known(l.title, &[]), l.reward);
            } else if matches!(l.goal, Goal::Sites | Goal::Heroes | Goal::Expeditions)
                && !self.achievable(c, l.goal, l.amount)
            {
                // Others searched everything first, or there are no heroes here; that must not hold up the rest.
                self.civs[c].goals.learned |= 1 << i;
            }
        }
        if !open.is_empty() {
            return;
        }
        for i in 0..self.civs[c].goals.ambitions.len() {
            let a = &self.civs[c].goals.ambitions[i];
            if self.goal_progress(c, a.goal) >= a.amount {
                let a = self.civs[c].goals.ambitions.remove(i);
                self.civs[c].goals.fulfilled += 1;
                self.grant(c, &title(&a), a.reward);
                break;
            }
        }
        // Realms change; an ambition that no longer makes sense is quietly dropped.
        let mut ambitions = std::mem::take(&mut self.civs[c].goals.ambitions);
        ambitions.retain(|a| self.achievable(c, a.goal, a.amount));
        self.civs[c].goals.ambitions = ambitions;
        while self.civs[c].goals.ambitions.len() < SHOWN {
            let Some(a) = self.invent(c) else { break };
            self.civs[c].goals.ambitions.push(a);
        }
        debug_assert!(self.living(id).is_some());
    }

    fn open_lessons(&self, c: usize) -> impl Iterator<Item = usize> + '_ {
        let done = self.civs[c].goals.learned;
        (0..LESSONS.len()).filter(move |i| done >> i & 1 == 0).take(SHOWN)
    }

    /// Whether an open tutorial step asks for this very building.
    pub(crate) fn about_to_learn(&self, c: usize, kind: BuildingKind) -> bool {
        self.civs[c].goals.active
            && self.open_lessons(c).any(|i| match LESSONS[i].goal {
                Goal::Build(k) => k == kind,
                Goal::GatherFood => matches!(kind, B::Forager | B::Fishery),
                _ => false,
            })
    }

    fn grant(&mut self, c: usize, title: &str, (r, n): (Resource, f32)) {
        self.civs[c].refund(&[(r, n)], 1.0);
        let text = say!("Goal reached: {title}. {reward}", title, reward = reward_text((r, n)));
        self.tell(CivId(c as u16), NoticeKind::Good, text, None);
    }

    /// Picks something worthwhile that is neither done nor already on the list.
    fn invent(&mut self, c: usize) -> Option<Ambition> {
        let age = self.civs[c].age.index() as u32;
        let now = |g| self.goal_progress(c, g);
        let step = |v: u32, by: u32| (v / by + 1) * by + if v % by > by / 2 { by } else { 0 };
        let mut pool: Vec<(Goal, u32)> = vec![
            (Goal::People, step(now(Goal::People), 25)),
            (Goal::Culture, step(now(Goal::Culture), 150 * (age + 1))),
            (Goal::Stock(Gold), step(now(Goal::Stock(Gold)), 250 * (age + 1))),
            (Goal::Trades, now(Goal::Trades) + 5),
            (Goal::Soldiers, now(Goal::Soldiers) + 3),
        ];
        if self.civs[c].tech_count() + 3 <= Tech::COUNT as u32 {
            pool.push((Goal::Techs, now(Goal::Techs) + 3));
        }
        if let Some(next) = Age::from_index(age as usize + 1) {
            pool.push((Goal::Reach(next), 1));
        }
        pool.push((Goal::Sites, now(Goal::Sites) + 2));
        if self.pois.iter().any(|p| p.camp.is_some() && p.spent.is_none()) && age >= 1 {
            pool.push((Goal::Camps, now(Goal::Camps) + 1));
        }
        if self.civs[c].knows(Tech::Wayfinding) && now(Goal::Towns) < 6 {
            pool.push((Goal::Towns, now(Goal::Towns) + 1));
        }
        if self.civs[c].knows(Tech::Trade) {
            pool.push((Goal::Routes, now(Goal::Routes) + 2));
        }
        if self.civs[c].knows(Tech::Sailing) && self.has_coast(CivId(c as u16)) {
            pool.push((Goal::Ships, now(Goal::Ships) + 3));
            if now(Goal::Islands) == 0 {
                pool.push((Goal::Islands, 1));
            }
        }
        if age >= 2 && self.civs[c].met.len() > 1 && now(Goal::Allies) == 0 {
            pool.push((Goal::Allies, 1));
        }
        if self.heroes_count(c) > 0 {
            pool.push((Goal::Expeditions, now(Goal::Expeditions) + 2));
            if now(Goal::Relics) < 8 {
                pool.push((Goal::Relics, now(Goal::Relics) + 1));
            }
        }
        for t in 2..=4u8 {
            // The next rung of the housing ladder within reach of this age.
            if u32::from(t) <= age + 2 {
                pool.push((Goal::HouseTier(t), now(Goal::HouseTier(t)) + 4));
            }
        }
        for k in B::in_play() {
            let def = k.def();
            let known = def.tech.is_none_or(|t| self.civs[c].knows(t));
            let fresh = self.civs[c].built >> k.index() & 1 == 0;
            // A levee is for those who have seen a river rise. The others make sense in any wild world.
            let sensible = k != B::Levee && (!k.is_wild() || self.wildness().is_some());
            if known && fresh && sensible && k != B::TownCenter {
                pool.push((Goal::Build(k), 1));
            }
        }
        let current: Vec<_> = (self.civs[c].goals.ambitions.iter())
            .map(|a| std::mem::discriminant(&a.goal))
            .collect();
        pool.retain(|(g, n)| !current.contains(&std::mem::discriminant(g)) && self.achievable(c, *g, *n));
        if pool.is_empty() {
            return None;
        }
        let (goal, amount) = pool[self.rng.below(pool.len())];
        let worth = 55.0
            * (age + 1) as f32
            * if matches!(goal, Goal::Build(k) if k.is_wonder()) {
                4.0
            } else {
                1.0
            };
        let goods: &[Resource] = match age {
            0 => &[Wood, Food, Stone, Gold],
            1 => &[Planks, Gold, Tools, Bricks],
            2 => &[Bricks, Gold, Tools, Cloth, Metal],
            _ => &[Gold, Tools, Metal, Cloth, Weapons, Ale],
        };
        let r = goods[self.rng.below(goods.len())];
        Some(Ambition {
            goal,
            amount,
            reward: (r, (worth / r.base_price() / 5.0).ceil() * 5.0),
        })
    }

    pub(crate) fn objective_views(&self, c: usize) -> Vec<ObjectiveView> {
        let goals = &self.civs[c].goals;
        if !goals.active {
            return Vec::new();
        }
        let lessons: Vec<ObjectiveView> = (self.open_lessons(c))
            .map(|i| {
                let l = &LESSONS[i];
                ObjectiveView {
                    id: l.id.into(),
                    title: known(l.title, &[]),
                    hint: known(l.hint, &[]),
                    progress: self.goal_progress(c, l.goal).min(l.amount),
                    goal: l.amount,
                    reward: reward_text(l.reward),
                }
            })
            .collect();
        if !lessons.is_empty() {
            return lessons;
        }
        (goals.ambitions.iter())
            .map(|a| ObjectiveView {
                id: goal_id(a.goal),
                title: title(a),
                hint: hint(a.goal),
                progress: self.goal_progress(c, a.goal).min(a.amount),
                goal: a.amount,
                reward: reward_text(a.reward),
            })
            .collect()
    }
}

fn reward_text((r, n): (Resource, f32)) -> String {
    r.change(n)
}

fn goal_id(g: Goal) -> String {
    match g {
        Goal::Build(k) => format!("build_{}", k.id()),
        Goal::GatherFood => "gather_food".into(),
        Goal::HouseTier(t) => format!("house_tier_{t}"),
        Goal::People => "people".into(),
        Goal::Techs => "techs".into(),
        Goal::Reach(a) => format!("reach_{}", a.id()),
        Goal::Sites => "sites".into(),
        Goal::Camps => "camps".into(),
        Goal::Trades => "trades".into(),
        Goal::Routes => "routes".into(),
        Goal::Towns => "towns".into(),
        Goal::Stock(r) => format!("stock_{}", r.id()),
        Goal::Culture => "culture".into(),
        Goal::Soldiers => "soldiers".into(),
        Goal::Allies => "allies".into(),
        Goal::Ships => "ships".into(),
        Goal::Islands => "islands".into(),
        Goal::Heroes => "heroes".into(),
        Goal::Expeditions => "expeditions".into(),
        Goal::Relics => "relics".into(),
    }
}

fn title(a: &Ambition) -> String {
    match a.goal {
        Goal::Build(k) if k.is_wonder() => say!("Raise a wonder: {wonder}", wonder = k.word()),
        Goal::Build(k) => say!("Build: {building}", building = k.word()),
        Goal::GatherFood => say!("Gather food"),
        Goal::HouseTier(t) => say!(
            "Houses of this kind or better: {house}",
            house = HOUSE_TIERS[usize::from(t) - 1].word()
        ),
        Goal::People => say!("Citizens"),
        Goal::Techs => say!("Discoveries"),
        Goal::Reach(age) => say!("Enter a new age: {age}", age = age.word()),
        Goal::Sites => say!("Search the wilds"),
        Goal::Camps => say!("Destroy a raider camp"),
        Goal::Trades => say!("Market deals"),
        Goal::Routes => say!("Running trade routes"),
        Goal::Towns => say!("Towns in the realm"),
        Goal::Stock(r) => say!("Save up: {goods}", goods = r.word()),
        Goal::Culture => say!("Gather culture"),
        Goal::Soldiers => say!("Squads in the army"),
        Goal::Allies => say!("Win an ally"),
        Goal::Ships => say!("Ships under your flag"),
        Goal::Islands => say!("Found a town on an island"),
        Goal::Heroes => say!("Heroes in your service"),
        Goal::Expeditions => say!("Expeditions brought home"),
        Goal::Relics => say!("Relics in the realm"),
    }
}

fn hint(g: Goal) -> String {
    match g {
        Goal::Build(k) => known(k.def().desc, &[]),
        Goal::GatherFood => say!("Foragers and fisheries work without any research."),
        Goal::HouseTier(t) => {
            let needs: Vec<_> = HOUSE_TIERS[usize::from(t) - 1].needs.iter().map(|s| s.word()).collect();
            say!(
                "Homes rise by themselves when they have: {needs}.",
                needs = many(&needs)
            )
        }
        Goal::People => say!("Free beds, full granaries and good spirits make a realm grow."),
        Goal::Techs => say!("Libraries and universities speed up research."),
        Goal::Reach(_) => say!("Every discovery brings the next age closer."),
        Goal::Sites => say!("Scouts can explore on their own. Ruins, shrines and huts hold surprises."),
        Goal::Camps => say!("Defeat the guards, then march soldiers into the camp."),
        Goal::Trades => say!("Buy what you lack and sell what overflows. Prices move with every deal."),
        Goal::Routes => say!("Longer routes and foreign partners pay better. Roads make caravans faster."),
        Goal::Towns => say!("Train Settlers and find a good spot outside your borders."),
        Goal::Stock(_) => say!("Taxes, markets and caravans fill the treasury."),
        Goal::Culture => say!("Shrines, monuments and theatres make culture, which pushes out your borders."),
        Goal::Soldiers => say!("Barracks, ranges and stables train soldiers. Mind the upkeep."),
        Goal::Allies => say!("Gifts, trade pacts and common enemies win friends."),
        Goal::Ships => say!("A Shipyard on the coast launches fishing boats, traders and warships."),
        Goal::Heroes => say!("One place opens with every age. Somebody will ask for it."),
        Goal::Expeditions => say!("Pick a place on the map, a party and what to pack, on the page of heroes."),
        Goal::Relics => say!("Old things turn up in ruins and caves, and further away. Allies may part with theirs."),
        Goal::Islands => {
            say!("Send Settlers aboard a Transport Cog. Islands are rich in stone, ore and gold, and nobody walks in.")
        }
    }
}
