//! What a mod may say about buildings, units, stories and people, and how that becomes a definition. The ranges here are the promise
//! that no mod can break the arithmetic of the world.

use crate::{
    limits,
    read::{Page, Pen},
};
use hm_content::*;
use hm_words::say;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

/// What the ids in a file stand for, beyond those of the game.
#[derive(Clone, Default)]
pub struct Names {
    pub buildings: BTreeMap<String, BuildingKind>,
    pub units: BTreeMap<String, UnitKind>,
    pub stories: BTreeMap<String, Dilemma>,
    pub moods: BTreeMap<String, u16>,
    /// Units that some building trains.
    pub trained: RefCell<BTreeSet<UnitKind>>,
}

impl Names {
    pub fn building(&self, id: &str) -> Option<BuildingKind> {
        let own = self.buildings.get(id).copied();
        own.or_else(|| BuildingKind::from_id(id).filter(|k| !k.is_spare()))
    }
    pub fn unit(&self, id: &str) -> Option<UnitKind> {
        let own = self.units.get(id).copied();
        own.or_else(|| UnitKind::from_id(id).filter(|k| !k.is_spare()))
    }
    pub fn building_ids(&self) -> Vec<&str> {
        let own = self.buildings.keys().map(String::as_str);
        own.chain(BuildingKind::ALL.iter().map(|k| k.id())).collect()
    }
    fn soldiers(&self) -> Vec<&str> {
        let own = self.units.keys().map(String::as_str);
        own.chain(UnitKind::ALL.iter().filter(|k| is_soldier(**k)).map(|k| k.id()))
            .collect()
    }
}

fn is_soldier(k: UnitKind) -> bool {
    let d = k.usual();
    k.is_spare() || d.trainable && !matches!(d.class, UnitClass::Civilian | UnitClass::Ship)
}

pub fn ids<K: Copy + 'static>(all: &'static [K], id: impl Fn(K) -> &'static str) -> Vec<&'static str> {
    all.iter().map(|k| id(*k)).collect()
}
pub fn techs() -> Vec<&'static str> {
    ids(Tech::ALL, Tech::id)
}

// -- buildings --

/// Buildings with rules of their own that nothing else can stand in for, or that are drawn in many ways.
pub fn many_faces(k: BuildingKind) -> bool {
    use BuildingKind as B;
    matches!(k, B::House | B::Wall | B::Gate | B::Farm | B::TownCenter)
}

/// What both new and changed buildings can say.
fn common(p: &Page, d: &mut BuildingDef, pen: &Pen) {
    if let Some(t) = p.text("about", limits::TEXT) {
        d.desc = pen.text(t);
    }
    if let Some(c) = p.goods("cost", 2000.0) {
        d.cost = pen.list(c);
    }
    let set = |to: &mut f32, key, least, most| {
        if let Some(n) = p.num(key, least, most) {
            *to = n;
        }
    };
    set(&mut d.build_secs, "build_seconds", 1.0, 20_000.0);
    set(&mut d.hp, "strength", 10.0, 20_000.0);
    set(&mut d.upkeep, "upkeep", 0.0, 100.0);
    set(&mut d.knowledge, "knowledge", 0.0, 200.0);
    set(&mut d.culture, "culture", 0.0, 200.0);
    set(&mut d.storage, "storage", 0.0, 5000.0);
    if let Some(t) = p.pick("tech", Tech::from_id, &techs()) {
        d.tech = Some(t);
    }
}

fn recipe(p: &Page, pen: &Pen) -> Option<(Vec<Amount>, Vec<Amount>, Recipe)> {
    let r = p.page("recipe")?;
    r.needs("makes");
    r.needs("seconds");
    let uses = r.goods("uses", 500.0).unwrap_or_default();
    let makes = r.goods("makes", 500.0).unwrap_or_default();
    let secs = r.num("seconds", 1.0, 600.0).unwrap_or(1.0);
    if makes.is_empty() || makes.iter().any(|m| m.1 <= 0.0) {
        r.wrong("makes", say!("A recipe has to make something."));
    }
    r.done();
    let recipe = Recipe {
        inputs: pen.list(uses.clone()),
        outputs: pen.list(makes.clone()),
        secs,
    };
    Some((uses, makes, recipe))
}

/// Name, definition, the building it is most like, and how many citizens a computer realm has for each.
pub fn new_building(p: &Page, names: &Names, pen: &Pen) -> (&'static str, BuildingDef, BuildingKind, u32) {
    let mut d = BASE;
    let name = pen.text(p.needs_text("name", limits::NAME));
    p.needs("about");
    p.needs("cost");
    common(p, &mut d, pen);
    let kinds: Vec<_> = BuildCategory::ALL
        .iter()
        .filter(|c| **c != BuildCategory::Wonder)
        .map(|c| c.id())
        .collect();
    let find = |s: &str| BuildCategory::from_id(s).filter(|c| *c != BuildCategory::Wonder);
    d.category = p.pick("category", find, &kinds).unwrap_or(BuildCategory::Civic);
    p.needs("category");
    d.size = p.whole("size", 1, 3).unwrap_or(2);
    d.workers = p.whole("workers", 0, 30).unwrap_or(0);
    d.limit = p.whole("limit", 0, 99).unwrap_or(0);
    d.recipe = recipe(p, pen).map(|r| r.2);
    if d.recipe.is_some() && d.workers == 0 {
        p.wrong(
            "workers",
            say!("A building with a recipe needs somebody to work in it."),
        );
    }
    if let Some(s) = p.picks(
        "services",
        Service::COUNT,
        Service::from_id,
        &ids(Service::ALL, Service::id),
    ) {
        d.services = pen.list(s);
        d.radius = p.num("radius", 2.0, 20.0).unwrap_or(9.0);
    }
    if let Some(s) = p.page("near") {
        let kinds: Vec<_> = Feature::ALL
            .iter()
            .filter(|f| f.yields().is_some())
            .map(|f| f.id())
            .collect();
        let find = |s: &str| Feature::from_id(s).filter(|f| f.yields().is_some());
        let features = s.picks("any_of", kinds.len(), find, &kinds).unwrap_or_default();
        if features.is_empty() {
            s.wrong(
                "any_of",
                say!("This has to name at least one thing that the building has to be near."),
            );
        }
        let radius = s.whole("radius", 1, 8).unwrap_or(4);
        let ideal = s.whole("ideal", 1, 60).unwrap_or(8);
        s.done();
        d.site = Site::Near {
            features: pen.list(features),
            radius,
            ideal,
        };
    }
    match (p.flag("on_shore"), p.flag("on_fields")) {
        (false, false) => {}
        _ if !matches!(d.site, Site::Any) => p.wrong("near", say!("A building can have only one kind of site.")),
        (true, true) => p.wrong("on_shore", say!("A building can have only one kind of site.")),
        (true, false) => d.site = Site::Shore,
        (false, true) => d.site = Site::Fertile,
    }
    if matches!(d.site, Site::Near { .. } | Site::Fertile) && d.recipe.is_none() {
        p.wrong(
            "recipe",
            say!("A building that lives off the land needs a recipe that says what it brings home."),
        );
    }
    if let Some(t) = p.picks(
        "trains",
        limits::UNITS * 2,
        |s| names.unit(s).filter(|k| is_soldier(*k)),
        &names.soldiers(),
    ) {
        names.trained.borrow_mut().extend(&t);
        d.trains = pen.list(t);
    }
    let alike = |s: &str| BuildingKind::from_id(s).filter(|k| !k.is_spare() && !many_faces(*k) && !k.is_wonder());
    let kinds: Vec<_> = BuildingKind::ALL
        .iter()
        .map(|k| k.id())
        .filter(|k| alike(k).is_some())
        .collect();
    p.needs("looks_like");
    let akin = p.pick("looks_like", alike, &kinds).unwrap_or(BuildingKind::Storehouse);
    if !p.has("picture") && p.has("looks_like") && akin.usual().size != d.size {
        let what = say!(
            "This building of the game covers {n} by {n} tiles. The new one has to be of the same size, or have a picture of its own.",
            n = akin.usual().size
        );
        p.wrong("looks_like", what);
    }
    let wanted = p.whole("citizens_for_each", 5, 1000).unwrap_or(0);
    (name, d, akin, wanted)
}

pub fn changed_building(
    p: &Page,
    kind: BuildingKind,
    (name, d): &mut (&'static str, BuildingDef),
    names: &Names,
    pen: &Pen,
) {
    if let Some(t) = p.text("name", limits::NAME) {
        *name = pen.text(t);
    }
    let old = kind.usual();
    common(p, d, pen);
    if old.tech.is_none() && p.has("tech") {
        p.wrong(
            "tech",
            say!("Everybody can build this from the start, and has to be able to."),
        );
    }
    if let Some(n) = p.whole("workers", 1, 30) {
        if old.workers == 0 {
            p.wrong(
                "workers",
                say!("Nobody works in this building, and that cannot be changed."),
            );
        }
        d.workers = n;
    }
    if let Some(n) = p.whole("limit", 1, 99) {
        if kind.is_wonder() || kind == BuildingKind::TownCenter {
            p.wrong("limit", say!("How many there can be of this cannot be changed."));
        }
        d.limit = n;
    }
    if let Some((uses, makes, r)) = recipe(p, pen) {
        let same = |a: &[Amount], b: Cost| a.len() == b.len() && b.iter().all(|x| a.iter().any(|y| y.0 == x.0));
        match old.recipe {
            // The first of the goods it makes is the one the game asks about, so the order stays.
            Some(o) if same(&uses, o.inputs) && same(&makes, o.outputs) => {
                let in_order = |new: Vec<Amount>, old: Cost| {
                    let find = |r| new.iter().find(|n| n.0 == r).copied();
                    pen.list(old.iter().filter_map(|o| find(o.0)).collect())
                };
                d.recipe = Some(Recipe {
                    inputs: in_order(uses, o.inputs),
                    outputs: in_order(makes, o.outputs),
                    secs: r.secs,
                });
            }
            Some(_) => p.wrong(
                "recipe",
                say!("The amounts and the time can be changed, but the goods have to stay the same ones."),
            ),
            None => p.wrong(
                "recipe",
                say!("This building makes nothing, and that cannot be changed."),
            ),
        }
    }
    let own: Vec<&str> = names.units.keys().map(String::as_str).collect();
    if let Some(t) = p.picks("trains_also", limits::UNITS, |s| names.units.get(s).copied(), &own) {
        if old.trains.is_empty() || kind == BuildingKind::Shipyard {
            p.wrong(
                "trains_also",
                say!("No soldiers are trained in this building, and that cannot be changed."),
            );
        }
        names.trained.borrow_mut().extend(&t);
        let mut all = d.trains.to_vec();
        all.extend(t);
        d.trains = pen.list(all);
    }
}

// -- units --

fn unit_numbers(p: &Page, d: &mut UnitDef, pen: &Pen) {
    if let Some(t) = p.text("about", limits::TEXT) {
        d.desc = pen.text(t);
    }
    if let Some(c) = p.goods("cost", 2000.0) {
        d.cost = pen.list(c);
    }
    let set = |to: &mut f32, key, least, most| {
        if let Some(n) = p.num(key, least, most) {
            *to = n;
        }
    };
    set(&mut d.train_secs, "train_seconds", 1.0, 600.0);
    set(&mut d.hp, "health", 10.0, 3000.0);
    set(&mut d.attack, "attack", 0.0, 300.0);
    set(&mut d.armor, "armour", 0.0, 50.0);
    set(&mut d.range, "range", 1.0, 12.0);
    set(&mut d.attack_secs, "attack_seconds", 0.3, 20.0);
    set(&mut d.speed, "speed", 0.4, 5.0);
    set(&mut d.vision, "vision", 2.0, 16.0);
    set(&mut d.upkeep, "upkeep", 0.0, 50.0);
    if let Some(n) = p.whole("people", 1, 10) {
        d.pop = n;
    }
    if let Some(t) = p.pick("tech", Tech::from_id, &techs()) {
        d.tech = Some(t);
    }
}

pub fn new_unit(p: &Page, pen: &Pen) -> (&'static str, UnitDef, UnitKind) {
    let known: Vec<_> = UnitKind::ALL
        .iter()
        .filter(|k| is_soldier(**k))
        .map(|k| k.id())
        .collect();
    let find = |s: &str| UnitKind::from_id(s).filter(|k| !k.is_spare() && is_soldier(*k));
    p.needs("looks_like");
    let like = p.pick("looks_like", find, &known).unwrap_or(UnitKind::Militia);
    // Whatever is not said is as it is with the one it looks like, class and number of figures included.
    let mut d = *like.usual();
    d.tech = None;
    let name = pen.text(p.needs_text("name", limits::NAME));
    p.needs("about");
    p.needs("cost");
    unit_numbers(p, &mut d, pen);
    (name, d, like)
}

pub fn changed_unit(p: &Page, (name, d): &mut (&'static str, UnitDef), pen: &Pen) {
    if let Some(t) = p.text("name", limits::NAME) {
        *name = pen.text(t);
    }
    let old = *d;
    unit_numbers(p, d, pen);
    if old.tech.is_none() && p.has("tech") {
        p.wrong(
            "tech",
            say!("Everybody can train this from the start, and has to be able to."),
        );
    }
    if matches!(old.class, UnitClass::Civilian | UnitClass::Ship)
        && (old.attack == 0.0 && p.has("attack") || old.range == 0.0 && p.has("range"))
    {
        p.wrong("attack", say!("This unit does not fight, and that cannot be changed."));
    }
}

// -- moods, stories and what they do --

pub fn never() -> String {
    say!("This has to say when it happens, such as { after_minutes = 5 }.")
}
pub fn nothing() -> String {
    say!("Nothing happens here. It needs a text, or something under \"then\", or both.")
}

/// Whether this can come from nothing but the lack of a mod that would know some name.
pub fn may_need_a_mod(p: &crate::read::Problem) -> bool {
    hm_words::english(&p.what).starts_with(crate::read::UNKNOWN) || p.what == never() || p.what == nothing()
}

type MakeEffect = fn(f32) -> Effect;
/// Id, what it makes, and how large it may be. Those that are not points are percentages.
const EFFECTS: [(&str, MakeEffect, bool); 20] = [
    ("food", Effect::FoodOutput, false),
    ("gathering", Effect::GatherOutput, false),
    ("industry", Effect::IndustryOutput, false),
    ("gold", Effect::GoldIncome, false),
    ("knowledge", Effect::Knowledge, false),
    ("culture", Effect::Culture, false),
    ("happiness", Effect::Happiness, true),
    ("health", Effect::Health, true),
    ("growth", Effect::PopGrowth, false),
    ("house_capacity", Effect::HouseCapacity, false),
    ("storage", Effect::Storage, false),
    ("build_speed", Effect::BuildSpeed, false),
    ("attack", Effect::UnitAttack, false),
    ("unit_health", Effect::UnitHp, false),
    ("unit_speed", Effect::UnitSpeed, false),
    ("train_speed", Effect::TrainSpeed, false),
    ("building_strength", Effect::BuildingHp, false),
    ("trade", Effect::TradeIncome, false),
    ("upkeep", Effect::Upkeep, false),
    ("preparedness", Effect::Prepared, false),
];

pub fn effect_ids() -> Vec<&'static str> {
    EFFECTS.iter().map(|e| e.0).collect()
}

/// `[mood.merry]`
pub fn moods(p: &Page, names: &mut Names, book: &mut Book, pen: &Pen) {
    for (id, m) in p.named("mood", limits::MOODS) {
        let name = pen.text(m.needs_text("name", limits::NAME));
        let mut effects = Vec::new();
        m.needs("effects");
        if let Some(e) = m.page("effects") {
            for (id, make, points) in EFFECTS {
                if let Some(n) = e.num(id, -50.0, 50.0) {
                    effects.push(make(if points { n } else { n / 100.0 }));
                }
            }
            e.done();
        }
        m.done();
        if book.moods.len() < limits::MOODS {
            names.moods.insert(id.into(), book.moods.len() as u16);
            book.moods.push(Mood {
                name,
                effects: pen.list(effects),
            });
        } else {
            p.wrong(
                "mood",
                say!("There may be {most} moods in one world.", most = limits::MOODS),
            );
        }
    }
}

/// Everything under `when`. All of it has to be so.
pub fn triggers(p: &Page, names: &Names) -> Vec<Trigger> {
    let mut out = Vec::new();
    let Some(w) = p.page("when") else { return out };
    let mut add = |t: Option<Trigger>| out.extend(t);
    add(w.num("after_minutes", 0.0, 600.0).map(Trigger::After));
    add(w.whole("people_at_least", 0, 5000).map(Trigger::PeopleAtLeast));
    add(w.whole("people_at_most", 0, 5000).map(Trigger::PeopleAtMost));
    w.goods("has", 100_000.0)
        .iter()
        .flatten()
        .for_each(|g| add(Some(Trigger::Has(g.0, g.1))));
    w.goods("lacks", 100_000.0)
        .iter()
        .flatten()
        .for_each(|g| add(Some(Trigger::Lacks(g.0, g.1))));
    let owned = w.counts("owns", 200, |s| names.building(s), &names.building_ids());
    owned.iter().flatten().for_each(|b| add(Some(Trigger::Owns(b.0, b.1))));
    add(w.whole("troops_at_least", 1, 200).map(Trigger::Troops));
    add(w.pick("age", Age::from_id, &ids(Age::ALL, Age::id)).map(Trigger::Age));
    let known = w.picks("knows", 8, Tech::from_id, &techs());
    known.iter().flatten().for_each(|t| add(Some(Trigger::Knows(*t))));
    add(w
        .pick("season", Season::from_id, &ids(Season::ALL, Season::id))
        .map(Trigger::Season));
    add(w.num("happiness_at_least", 0.0, 100.0).map(Trigger::HappinessAtLeast));
    add(w.num("happiness_at_most", 0.0, 100.0).map(Trigger::HappinessAtMost));
    add(w.has("at_war").then(|| Trigger::AtWar(w.flag("at_war"))));
    add(w
        .has("has_met_others")
        .then(|| Trigger::HasMet(w.flag("has_met_others"))));
    add(w.whole("camps_cleared", 1, 100).map(Trigger::CampsCleared));
    add(w.whole("sites_explored", 1, 100).map(Trigger::SitesExplored));
    add(w.whole("tally_at_least", 1, 1_000_000).map(Trigger::TallyAtLeast));
    w.done();
    out
}

/// Everything under `key`, in the order of this list and not of the file.
pub fn outcomes(p: &Page, key: &'static str, names: &Names, ending: bool, chance: bool, pen: &Pen) -> Vec<Outcome> {
    let mut out = Vec::new();
    let Some(t) = p.page(key) else { return out };
    let mut add = |o: Option<Outcome>| out.extend(o);
    t.goods("gives", 5000.0)
        .iter()
        .flatten()
        .for_each(|g| add(Some(Outcome::Goods(g.0, g.1))));
    t.goods("takes", 5000.0)
        .iter()
        .flatten()
        .for_each(|g| add(Some(Outcome::Goods(g.0, -g.1))));
    add(t.whole("people_come", 1, 50).map(|n| Outcome::People(n as i32)));
    add(t.whole("people_leave", 1, 50).map(|n| Outcome::People(-(n as i32))));
    if let Some(m) = t.page("mood") {
        let known: Vec<&str> = names.moods.keys().map(String::as_str).collect();
        m.needs("id");
        m.needs("minutes");
        let id = m.pick("id", |s| names.moods.get(s).copied(), &known);
        let minutes = m.num("minutes", 0.5, 240.0);
        add(id.zip(minutes).map(|(id, t)| Outcome::Mood(id, t)));
        m.done();
    }
    add(t.num("knowledge", 1.0, 2000.0).map(Outcome::Knowledge));
    add(t.num("culture", 1.0, 2000.0).map(Outcome::Culture));
    let learnt = t.picks("teaches", 4, Tech::from_id, &techs());
    learnt.iter().flatten().for_each(|k| add(Some(Outcome::Learn(*k))));
    add(t.num("reveals", 5.0, 120.0).map(Outcome::Reveal));
    add(t.whole("raiders", 1, 30).map(Outcome::Raid));
    let dangers = ids(Hazard::ALL, Hazard::id);
    add(t.pick("danger", Hazard::from_id, &dangers).map(Outcome::Danger));
    let troops = t.counts(
        "troops",
        10,
        |s| names.unit(s).filter(|k| is_soldier(*k)),
        &names.soldiers(),
    );
    troops.iter().flatten().for_each(|u| {
        names.trained.borrow_mut().insert(u.0);
        add(Some(Outcome::Troops(u.0, u.1)));
    });
    add(t
        .num("opinion", -50.0, 50.0)
        .filter(|n| *n != 0.0)
        .map(Outcome::Opinion));
    if let Some(l) = t.page("later") {
        let known: Vec<&str> = names.stories.keys().map(String::as_str).collect();
        l.needs("story");
        l.needs("minutes");
        let story = l.pick("story", |s| names.stories.get(s).copied(), &known);
        add(story
            .zip(l.num("minutes", 1.0, 240.0))
            .map(|(d, t)| Outcome::Later(d, t)));
        l.done();
    }
    if chance {
        if let Some(c) = t.page("chance") {
            c.needs("percent");
            c.needs("then");
            let percent = c.whole("percent", 1, 99).unwrap_or(50) as u8;
            let yes = outcomes(&c, "then", names, ending, false, pen);
            let no = outcomes(&c, "otherwise", names, ending, false, pen);
            c.done();
            add(Some(Outcome::Chance(percent, pen.list(yes), pen.list(no))));
        }
    } else if t.has("chance") {
        t.wrong("chance", say!("There cannot be a chance within a chance."));
    }
    if t.has("ends") {
        if !ending {
            t.wrong("ends", say!("Only a happening of a scenario can end it."));
        }
        let medal = |s: &str| {
            if s == "nothing" {
                Some(None)
            } else {
                Medal::from_id(s).map(Some)
            }
        };
        add(t
            .pick("ends", medal, &["nothing", "bronze", "silver", "gold"])
            .map(Outcome::End));
    }
    t.done();
    if out.len() > limits::OUTCOMES {
        p.wrong(
            key,
            say!(
                "Too much happens at once. There may be {most} outcomes.",
                most = limits::OUTCOMES
            ),
        );
    }
    out
}

/// Name, texts, what its answers do, and the story of the game whose picture it is told with.
pub fn story(p: &Page, names: &Names, book: &Book, pen: &Pen) -> (&'static str, DilemmaDef, Tale, Dilemma) {
    let name = pen.text(p.needs_text("name", limits::NAME));
    let text = pen.text(p.needs_text("text", limits::TEXT));
    let when = triggers(p, names);
    let sequel = p.flag("only_as_sequel");
    let akin = p.pick("looks_like", Dilemma::from_id, &ids(Dilemma::ALL, Dilemma::id));
    let pages = p.pages("answer", limits::ANSWERS);
    if pages.len() < 2 {
        p.wrong("answer", say!("A story needs at least two answers to choose from."));
    }
    let last = pages.len().saturating_sub(1);
    let (mut answers, mut options) = (Vec::new(), Vec::new());
    for (i, a) in pages.into_iter().enumerate() {
        let label = pen.text(a.needs_text("text", 44));
        let price = a.goods("price", 5000.0).unwrap_or_default();
        if i == last && !price.is_empty() {
            let what = say!("The last answer must not cost anything. It is what happens if nobody decides.");
            a.wrong("price", what);
        }
        let outcomes = outcomes(&a, "then", names, false, true, pen);
        let result = pen.text(a.needs_text("result", limits::TEXT));
        a.done();
        options.push((label, pen.text(describe(&price, &outcomes, book))));
        answers.push(Answer {
            price: pen.list(price),
            outcomes: pen.list(outcomes),
            result,
        });
    }
    let def = DilemmaDef {
        text,
        options: pen.list(options),
    };
    let tale = Tale {
        when: pen.list(when),
        sequel,
        answers: pen.list(answers),
    };
    (
        name,
        def,
        tale,
        akin.filter(|k| !k.is_spare()).unwrap_or(Dilemma::WanderingScholar),
    )
}

// -- people --

pub fn people(p: &Page, k: Culture, book: &mut Book, pen: &Pen) {
    let replace = p.flag("replace");
    let list = |key: &'static str, old: &mut &'static [&'static str], least: usize| {
        let Some(new) = p.texts(key, limits::NAMES, 24) else {
            return;
        };
        let n = new.len();
        let new = new.into_iter().map(|s| pen.text(s));
        let all: Vec<&'static str> = if replace {
            new.collect()
        } else {
            old.iter().copied().chain(new).collect()
        };
        if all.len() > limits::NAMES {
            let what = say!(
                "There would be {n} names in this list. There may be {most}.",
                n = all.len(),
                most = limits::NAMES
            );
            p.wrong(key, what);
        }
        if replace && n < least {
            p.wrong(
                key,
                say!("A list that replaces the old one needs at least {least} names.", least),
            );
        }
        *old = pen.list(all);
    };
    let names = &mut book.names[k.index()];
    list("women", &mut names.women, 12);
    list("men", &mut names.men, 12);
    list("families", &mut names.families, 12);
    list("towns", &mut book.towns[k.index()], 6);
}
