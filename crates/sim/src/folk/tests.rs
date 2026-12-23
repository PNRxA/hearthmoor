use super::*;
use BuildingKind as B;
use hm_words::english;

const A: CivId = CivId(0);
const Z: CivId = CivId(1);

fn world(ai: u16, seed: u64) -> Sim {
    Sim::new(SimConfig {
        seed,
        width: 160,
        height: 160,
        ai_civs: ai,
        raiders: false,
        protection_ticks: 0,
        ..Default::default()
    })
}

fn realm(sim: &mut Sim, name: &str) -> CivId {
    sim.spawn_civ(CivSpec {
        name: name.into(),
        culture: Culture::Aldermoor,
        controller: Controller::Human,
    })
    .expect("room for one more")
}

fn run(sim: &mut Sim, secs: u32) {
    for _ in 0..secs * TICKS_PER_SECOND {
        sim.step();
    }
}

/// A village with houses, workshops and `pop` people who want for nothing.
fn village(pop: u32) -> Sim {
    let mut sim = world(0, 5);
    realm(&mut sim, "Ash");
    grow(&mut sim, A, pop);
    sim
}

fn grow(sim: &mut Sim, civ: CivId, pop: u32) {
    let c = usize::from(civ.0);
    sim.civs[c].stock = [4000.0; Resource::COUNT];
    sim.civs[c].next_dilemma = u64::MAX;
    for t in Tech::ALL {
        sim.learn(c, *t, true);
    }
    for k in [B::Farm, B::Farm, B::Forager, B::LumberCamp, B::Toolsmith, B::Library] {
        put(sim, civ, k);
    }
    while sim.civs[c].housing < pop {
        put(sim, civ, B::House);
        run(sim, 1);
    }
    sim.civs[c].pop = pop;
    run(sim, 9);
}

fn put(sim: &mut Sim, civ: CivId, kind: B) -> BuildingId {
    let home = sim.capital(civ).unwrap().center();
    let mut all: Vec<TilePos> = sim.land.disc(home, 24.0).collect();
    all.sort_by(|a, b| a.center().dist(home).total_cmp(&b.center().dist(home)));
    let at = all.into_iter().find(|p| sim.check_build(civ, kind, *p).is_ok());
    let id = sim.place(civ, kind, at.unwrap_or_else(|| panic!("no room for {kind:?}")));
    sim.finish(id, true);
    id
}

/// A squad of two, taken from the people.
fn militia(sim: &mut Sim) -> UnitId {
    let home = sim.capital(A).unwrap().center();
    let spot = sim.open_spot(Some(A), Pos::new(home.x, home.y + 3.0)).unwrap();
    sim.civs[0].pop -= 2;
    sim.add_unit(UnitKind::Militia, Some(A), spot)
}

/// Kills a squad in one blow. Near home, half of it limps back.
fn strike_down(sim: &mut Sim, squad: UnitId, near_home: bool) {
    if !near_home {
        let far = (sim.land.tiles.iter().position(|t| t.owner.is_none())).unwrap();
        let w = usize::from(sim.land.w);
        sim.units.get_mut(squad.0).unwrap().pos = TilePos::new((far % w) as u16, (far / w) as u16).center();
    }
    sim.kill_unit(squad, None);
}

fn marching(sim: &Sim, squad: UnitId) -> Vec<u32> {
    let all = sim.folk.realms[0].people.iter();
    all.filter(|p| p.duty == Duty::March(squad.0)).map(|p| p.id).collect()
}

/// Settles the numbers and looks at them, without a second passing in between.
fn look(sim: &mut Sim, c: usize) {
    sim.tend(c);
}

/// Every register agrees with the economy, and with itself.
fn sound(sim: &Sim) {
    for (c, civ) in sim.civs.iter().enumerate() {
        let r = &sim.folk.realms[c];
        if civ.fallen {
            assert!(r.people.is_empty());
            continue;
        }
        let map = sim.survey(c);
        let marching: usize = map.squads.iter().map(|s| s.crew).sum();
        let all = civ.pop as usize + map.drilling + marching;
        assert_eq!(r.people.len(), all, "{}: everybody is somebody", civ.name);
        assert!(r.people.is_sorted_by_key(|p| p.id));
        for h in &map.homes {
            let there = r.under_roof(h.id).count();
            assert!(there <= h.beds, "{there} in {} beds", h.beds);
        }
        let housed = r.people.iter().filter(|p| p.home > 0).count();
        let beds: usize = map.homes.iter().map(|h| h.beds).sum();
        assert_eq!(
            housed,
            beds.min(r.people.len() - marching),
            "nobody sleeps rough beside an empty bed"
        );
        for s in &map.shops {
            let there = r.people.iter().filter(|p| p.duty == Duty::Work(s.id)).count();
            assert!(s.waits || there == s.crew, "{there} of {} at the {:?}", s.crew, s.kind);
        }
        for s in &map.squads {
            let there = r.people.iter().filter(|p| p.duty == Duty::March(s.id)).count();
            assert_eq!(there, s.crew);
        }
        for p in &r.people {
            if p.partner > 0 {
                assert_eq!(r.get(p.partner).map(|q| q.partner), Some(p.id), "marriage takes two");
            }
            assert!(!p.tale.is_empty() && p.tale.len() <= PAGES_KNOWN);
            assert!(!p.away() || p.home == 0);
        }
        for id in r
            .pins
            .iter()
            .chain(r.famous.iter().map(|f| &f.0))
            .chain(r.bonds.iter().flat_map(|b| &b.heads))
        {
            assert!(r.get(*id).is_some());
        }
        assert!(r.famous.len() <= FAMOUS_MOST && r.stones.len() <= STONES_MOST);
    }
}

#[test]
fn everybody_in_the_numbers_is_somebody() {
    let mut sim = village(60);
    look(&mut sim, 0);
    sound(&sim);
    let r = &sim.folk.realms[0];
    assert!(r.people.iter().any(|p| !p.single()) && r.people.iter().any(|p| !p.grown(0)));
    let desk = sim.buildings.iter().find(|b| b.kind == B::Library).unwrap().id;
    let there = sim.folk_places(A, &[desk]);
    assert!(!there[0].people.is_empty(), "somebody copies the books");
    assert!(there[0].people.iter().all(|p| p.work == Some(desk)));
}

#[test]
fn the_numbers_have_the_last_word() {
    let mut sim = village(60);
    look(&mut sim, 0);
    let before: Vec<u32> = sim.folk.realms[0].people.iter().map(|p| p.id).collect();
    sim.civs[0].pop = 41;
    run(&mut sim, 8);
    look(&mut sim, 0);
    sound(&sim);
    let after: Vec<u32> = sim.folk.realms[0].people.iter().map(|p| p.id).collect();
    let kept = after.iter().filter(|p| before.contains(p)).count();
    assert!(kept * 10 >= after.len() * 9, "those who stay are the same people");
    sim.civs[0].pop = 60;
    run(&mut sim, 8);
    look(&mut sim, 0);
    sound(&sim);
}

#[test]
fn soldiers_leave_home_and_come_back() {
    let mut sim = village(50);
    let home = sim.capital(A).unwrap().center();
    let spot = sim.open_spot(Some(A), Pos::new(home.x, home.y + 3.0)).unwrap();
    sim.civs[0].pop -= 2;
    let squad = sim.add_unit(UnitKind::Militia, Some(A), spot);
    look(&mut sim, 0);
    sound(&sim);
    let of = |sim: &Sim| -> Vec<u32> {
        let r = &sim.folk.realms[0];
        (r.people.iter())
            .filter(|p| p.duty == Duty::March(squad.0))
            .map(|p| p.id)
            .collect()
    };
    let gone = of(&sim);
    assert_eq!(gone.len(), 2);
    let v = sim.person(A, PersonId(gone[0])).unwrap().detail.unwrap();
    assert!(
        v.unit == Some(squad) && v.home.is_none() && english(&v.job).contains("militia"),
        "{}",
        v.job
    );
    assert!(sim.disband(A, &[squad]).is_ok());
    run(&mut sim, 5);
    look(&mut sim, 0);
    let r = &sim.folk.realms[0];
    for id in gone {
        let p = r.get(id).expect("back among us");
        assert!(!p.away() && p.wrote_since(Chapter::CameHome, 0));
    }
    sound(&sim);
}

#[test]
fn the_fallen_are_mourned_and_buried() {
    let mut sim = village(50);
    let home = sim.capital(A).unwrap().center();
    let spot = sim.open_spot(Some(A), Pos::new(home.x, home.y + 3.0)).unwrap();
    sim.civs[0].pop -= 2;
    let squad = sim.add_unit(UnitKind::Militia, Some(A), spot);
    look(&mut sim, 0);
    let r = &mut sim.folk.realms[0];
    let hero = r.people.iter().find(|p| p.duty == Duty::March(squad.0)).unwrap().id;
    let child = r.people.iter().position(|p| !p.grown(0)).unwrap();
    r.people[child].parents = [hero, 0];
    let child = r.people[child].id;
    assert!(sim.follow(0, PersonId(hero), true).is_ok());
    sim.drain_events();
    // Cut down from full strength, far from home and between two looks at the register.
    strike_down(&mut sim, squad, false);
    look(&mut sim, 0);
    sound(&sim);
    let r = &sim.folk.realms[0];
    assert!(r.get(hero).is_none() && r.pins.is_empty());
    assert!(r.get(child).unwrap().page(Chapter::LostParent).is_some());
    assert_eq!(r.stones.len(), 1, "somebody the ruler followed gets a stone");
    let at = r.stones[0].at;
    assert!(sim.land.building_at(at).is_none() && sim.tile(at).owner == Some(A));
    let told = sim.drain_events().into_iter().any(|e| {
        matches!(e, SimEvent::Notice(Audience::Civ(A), n) if n.kind == NoticeKind::Danger && english(&n.text).contains("aged"))
    });
    assert!(told, "bad news is told, and kept for whoever is away");
}

#[test]
fn stones_make_way() {
    let mut sim = village(40);
    look(&mut sim, 0);
    let id = sim.folk.realms[0].people[3].id;
    sim.follow(0, PersonId(id), true).unwrap();
    sim.at_desk(0, |sim, d| sim.bury(0, id, super::years::End::Age, d));
    let at = sim.folk.realms[0].stones[0].at;
    sim.land.set_road(at, true);
    look(&mut sim, 0);
    let now = sim.folk.realms[0].stones[0].at;
    assert!(now != at && !sim.tile(now).road);
}

#[test]
fn families_grow_over_the_years() {
    let mut sim = village(120);
    let start: Vec<u32> = sim.folk.realms[0].people.iter().map(|p| p.id).collect();
    for _ in 0..70 * 12 {
        sim.civs[0].stock = [4000.0; Resource::COUNT];
        sim.civs[0].happiness = 80.0;
        run(&mut sim, 5);
    }
    look(&mut sim, 0);
    sound(&sim);
    let (r, day) = (&sim.folk.realms[0], sim.day());
    let born = r.people.iter().filter(|p| p.tale[0].what == Chapter::Born).count();
    let wed = r.people.iter().filter(|p| p.page(Chapter::Married).is_some()).count();
    assert!(born > 4 && wed > 6, "{born} born, {wed} married");
    assert!(start.iter().any(|p| r.get(*p).is_none()), "nobody lives for ever");
    let children = r.people.iter().filter(|p| !p.grown(day)).count();
    assert!(children * 100 < r.people.len() * 34, "{children} children");
    // Whoever is related knows about it.
    let child = r
        .people
        .iter()
        .find(|p| p.parents[0] > 0 && r.get(p.parents[0]).is_some())
        .unwrap();
    let v = sim.person(A, PersonId(child.id)).unwrap().detail.unwrap();
    assert!(v.kin.iter().any(|k| k.tie == Tie::Parent && k.id.0 == child.parents[0]));
}

#[test]
fn a_captured_town_takes_its_people_along() {
    let mut sim = village(50);
    let z = realm(&mut sim, "Zinc");
    grow(&mut sim, z, 40);
    sim.introduce(A, Z);
    look(&mut sim, 1);
    look(&mut sim, 0);
    let there: Vec<u32> = sim.folk.realms[1].people.iter().map(|p| p.id).collect();
    let hall = sim.buildings.iter().find(|b| b.owner == Z && b.is_town()).unwrap().id;
    let extra = put(&mut sim, A, B::House);
    assert!(extra.0 > 0);
    sim.take_town(hall, Some(A));
    // Whichever realm looks first.
    look(&mut sim, 0);
    run(&mut sim, 12);
    look(&mut sim, 0);
    sound(&sim);
    let r = &sim.folk.realms[0];
    let came = there.iter().filter_map(|p| r.get(*p)).collect::<Vec<_>>();
    assert!(
        came.len() * 10 >= there.len() * 5,
        "{} of {} came along",
        came.len(),
        there.len()
    );
    assert!(came.iter().all(|p| p.page(Chapter::Captured).is_some()));
    assert!(sim.folk.realms[1].people.is_empty(), "a fallen realm has nobody");
}

#[test]
fn strangers_see_faces_and_names_only() {
    let mut sim = village(40);
    let z = realm(&mut sim, "Zinc");
    grow(&mut sim, z, 30);
    look(&mut sim, 0);
    look(&mut sim, 1);
    let house = sim.buildings.iter().find(|b| b.owner == Z && b.residents > 0).unwrap();
    let (id, at) = (house.id, house.center());
    let who = PersonId(sim.folk.realms[1].under_roof(id.0).next().unwrap().id);
    if !sim.can_see(A, at.tile()) {
        assert!(sim.folk_places(A, &[id]).is_empty() && sim.person(A, who).is_none());
    }
    let spot = sim.open_spot(Some(A), at).unwrap();
    sim.add_unit(UnitKind::Scout, Some(A), spot);
    run(&mut sim, 2);
    let there = sim.folk_places(A, &[id]);
    assert!(!there[0].people.is_empty() && there[0].people.iter().all(|p| p.work.is_none() && p.home.is_none()));
    let v = sim.person(A, who).expect("in sight");
    assert!(v.detail.is_none() && v.civ == Z);
    assert!(sim.person(Z, who).unwrap().detail.is_some());
    let farm = sim
        .buildings
        .iter()
        .find(|b| b.owner == Z && b.kind == B::Farm)
        .unwrap()
        .id;
    assert!(
        sim.folk_places(A, &[farm]).is_empty(),
        "who works where is their business"
    );
    assert_eq!(sim.follow(0, who, true), Err(CommandError::Gone));
}

#[test]
fn a_ruler_follows_a_few() {
    let mut sim = village(40);
    look(&mut sim, 0);
    let all: Vec<u32> = sim.folk.realms[0].people.iter().map(|p| p.id).collect();
    for id in &all[..PINS_MOST] {
        assert!(sim.follow(0, PersonId(*id), true).is_ok());
    }
    let more = PersonId(all[PINS_MOST]);
    assert_eq!(sim.follow(0, more, true), Err(CommandError::LimitReached));
    // Again changes nothing, and leaving one makes room.
    assert!(sim.follow(0, PersonId(all[0]), true).is_ok());
    assert!(sim.follow(0, PersonId(all[1]), false).is_ok());
    assert!(sim.follow(0, more, true).is_ok());
    assert_eq!(sim.follow(0, PersonId(u32::MAX), true), Err(CommandError::Gone));
    sim.drain_events();
    let id = more.0;
    sim.at_desk(0, |_, d| d.write(id, Chapter::Feasted, 0));
    let name = sim.person_name(0, id).unwrap();
    let told = sim
        .drain_events()
        .into_iter()
        .any(|e| matches!(e, SimEvent::Notice(_, n) if english(&n.text).starts_with(&name)));
    assert!(told);
}

#[test]
fn thoughts_fit_the_times() {
    let mut sim = village(60);
    look(&mut sim, 0);
    sim.civs[0].hungry = 60;
    sim.civs[0].taxes = TaxRate::Harsh;
    let grown: Vec<Person> = (sim.folk.realms[0].people.iter())
        .filter(|p| p.grown(0))
        .cloned()
        .collect();
    let all: Vec<String> = grown.iter().map(|p| english(&sim.thought(0, p))).collect();
    let of = |c: Cue| all.iter().filter(|t| c.lines().contains(&t.as_str())).count();
    assert!(of(Cue::Hunger) * 5 > all.len(), "{} of {}", of(Cue::Hunger), all.len());
    assert!(of(Cue::HarshTaxes) > 2);
    assert!(all.iter().all(|t| !t.contains('{') && !t.is_empty()));
    // From day to day nobody repeats themselves.
    let p = &grown[0];
    let mut last = String::new();
    for day in 0..60 {
        sim.tick = day * TICKS_PER_DAY + 1;
        let now = sim.thought(0, p);
        assert_ne!(now, last, "day {day}");
        last = now;
    }
}

#[test]
fn the_foundling_grows_up() {
    let mut sim = village(60);
    look(&mut sim, 0);
    sim.folk_hears(0, Dilemma::Foundling, 0);
    sim.civs[0].pop += 1;
    look(&mut sim, 0);
    let r = &sim.folk.realms[0];
    let id = r.holder(Fame::Foundling).expect("in a basket");
    assert_eq!(r.get(id).unwrap().tale[0].what, Chapter::Basket);
    sim.civs[0].dilemma = Some((Dilemma::FoundlingGrown, u64::MAX));
    sim.cast(0, Dilemma::FoundlingGrown);
    assert_eq!(sim.about_text(0), sim.person_name(0, id).unwrap());
    // By the time the tale goes on, they are.
    sim.tick += 66 * 600;
    assert!(sim.folk.realms[0].get(id).unwrap().age(sim.day()) + 1 >= GROWN_UP);
}

#[test]
fn feuds_end_in_front_of_the_ruler() {
    let mut sim = village(70);
    look(&mut sim, 0);
    let day = sim.day();
    let r = &mut sim.folk.realms[0];
    let homes: Vec<u32> = r.houses.keys().copied().collect();
    let heads: Vec<u32> = (homes.iter())
        .filter_map(|h| r.under_roof(*h).find(|p| p.age(day) > 20).map(|p| p.id))
        .take(2)
        .collect();
    r.bonds = vec![Bond {
        heads: [heads[0], heads[1]],
        feud: true,
        cause: 0,
        since: 0,
    }];
    assert!(sim.folk_dilemma_fits(0, Dilemma::TwoFences));
    sim.civs[0].dilemma = Some((Dilemma::TwoFences, u64::MAX));
    sim.cast(0, Dilemma::TwoFences);
    assert!(english(&sim.about_text(0)).contains(" and "));
    sim.answer_dilemma(0, Dilemma::TwoFences, 1).unwrap();
    let r = &sim.folk.realms[0];
    assert!(!r.bonds[0].feud);
    assert!(r.get(heads[0]).unwrap().page(Chapter::MadeUp).is_some());

    // A wedding does it, too.
    let r = &mut sim.folk.realms[0];
    r.bonds[0].feud = true;
    let ages = [30, 31];
    for (k, id) in heads.iter().enumerate() {
        let p = r.get_mut(*id).unwrap();
        let old = p.partner;
        p.partner = 0;
        p.parents = [0; 2];
        p.born = day - ages[k] * DAYS_PER_BIRTHDAY;
        p.name = Name::new(Culture::Aldermoor, k == 0, k as u8, k as u8 * 9);
        if let Some(q) = r.get_mut(old) {
            q.partner = 0;
        }
    }
    let about = sim.folk_cast(0, Dilemma::AcrossTheFence);
    assert_eq!(about.len(), 2);
    sim.folk_story(0, Dilemma::AcrossTheFence, 1, &about);
    let r = &sim.folk.realms[0];
    assert_eq!(r.get(about[0]).unwrap().partner, about[1]);
    assert!(!r.bonds[0].feud);
}

#[test]
fn statues_and_famous_people() {
    let mut sim = village(60);
    look(&mut sim, 0);
    let who = sim.folk.realms[0].people.iter().find(|p| p.grown(0)).unwrap().id;
    (sim.folk.realms[0].famous, sim.folk.realms[0].next_fame) = (Vec::new(), 0);
    sim.folk.made(0, &[(Resource::Tools, 100.0)]);
    sim.at_desk(0, |sim, d| assert!(sim.honour(0, who, Fame::HundredthTool, "", d)));
    assert_eq!(sim.folk.effects(0).count(), 1);
    assert_eq!(sim.folk_cast(0, Dilemma::EmptyPlinth), [who]);
    let text = english(&sim.folk_story(0, Dilemma::EmptyPlinth, 0, &[who]));
    assert!(text.starts_with(&sim.person_name(0, who).unwrap()), "{text}");
    let v = sim.folk_view(A);
    assert!(v.stones.iter().any(|s| s.statue && s.ours && s.id.0 == who));
    assert!(v.notables[0].fame == [Fame::HundredthTool]);
    assert!(
        sim.folk_cast(0, Dilemma::EmptyPlinth).is_empty(),
        "one statue is enough"
    );
    let told = |sim: &Sim, civ| {
        let mut events = sim.chronicle_for(civ).events.into_iter();
        events.any(|e| e.kind == ChronicleKind::People)
    };
    let stranger = realm(&mut sim, "Stranger");
    sim.civs[usize::from(stranger.0)].met.insert(A.0);
    assert!(told(&sim, A) && !told(&sim, stranger), "strangers do not read about it");
}

#[test]
fn one_of_us_can_govern() {
    let mut sim = village(60);
    look(&mut sim, 0);
    let who = sim.folk.realms[0]
        .people
        .iter()
        .find(|p| (20..60).contains(&p.age(0)))
        .unwrap()
        .id;
    (sim.folk.realms[0].famous, sim.folk.realms[0].next_fame) = (Vec::new(), 0);
    sim.at_desk(0, |sim, d| assert!(sim.honour(0, who, Fame::LastStone, "it", d)));
    let own = (0..200)
        .find_map(|_| sim.folk_volunteer(0, 0.4))
        .expect("sooner or later");
    assert_eq!(own.id, who);
    sim.civs[0].life.next_candidates = 0;
    run(&mut sim, 2);
    let life = &mut sim.civs[0].life;
    assert_eq!(life.candidates.len(), 3);
    life.candidates[2].own = Some(own);
    let id = life.candidates[2].id;
    sim.hire_governor(0, 2).unwrap();
    assert_eq!(sim.folk.realms[0].get(who).unwrap().duty, Duty::Govern);
    let g = &sim.own(A).life.governors[0];
    assert!(g.name == sim.person_name(0, who).unwrap() && g.face >= 100);
    sim.dismiss_governor(0, id).unwrap();
    assert_eq!(sim.folk.realms[0].get(who).unwrap().duty, Duty::Free);
    look(&mut sim, 0);
    sound(&sim);
}

#[test]
fn the_gazette_comes_out_every_season() {
    let mut sim = village(60);
    for _ in 0..3 {
        sim.civs[0].stock = [4000.0; Resource::COUNT];
        run(&mut sim, (TICKS_PER_SEASON / 10) as u32);
    }
    let v = sim.folk_view(A);
    assert!((2..=4).contains(&v.gazettes.len()), "{}", v.gazettes.len());
    for g in &v.gazettes {
        assert!(!g.stories.is_empty() && g.ads.len() == 3 && !g.register.is_empty());
        let all = g
            .stories
            .iter()
            .flat_map(|s| [&s.0, &s.1])
            .chain(&g.small)
            .chain(&g.register)
            .chain(&g.ads);
        for line in all.chain([&g.letter, &g.weather, &g.name]) {
            let line = english(line);
            assert!(!line.contains('{') && !line.is_empty(), "{line}");
        }
    }
    assert!(v.gazettes[0].name == v.gazettes[1].name && v.gazettes[0].weather != v.gazettes[1].weather);
}

/// What it costs: a large realm of 900 people after a long life.
#[test]
fn a_city_fits_in_the_save() {
    let mut sim = village(60);
    sim.at_desk(0, |sim, d| {
        while d.r.people.len() < 900 {
            sim.newcomers(0, 6, true, d);
        }
        d.r.next_bond = 0;
    });
    // Everybody has a full book.
    let day = sim.day();
    for p in &mut sim.folk.realms[0].people {
        while p.tale.len() < PAGES {
            p.write(Chapter::Married, day, 0x3ffff, PAGES);
        }
    }
    let r = &sim.folk.realms[0];
    let bytes = postcard::to_stdvec(r).unwrap().len();
    assert!(bytes < 100_000, "{bytes} bytes for {} people", r.people.len());
    let copy = Sim::load(&sim.save()).expect("loads");
    assert_eq!(copy.folk.realms[0].people, sim.folk.realms[0].people);
}

/// Computer realms, wars and all: the register keeps up with whatever happens.
#[test]
fn registers_stay_sound_in_a_busy_world() {
    let mut sim = world(4, 9);
    for minute in 0..45 {
        run(&mut sim, 60);
        if minute % 5 == 0 {
            for c in 0..sim.civs.len() {
                look(&mut sim, c);
            }
            // Numbers may have moved between two looks, but not by much.
            for (c, civ) in sim.civs.iter().enumerate().filter(|c| !c.1.fallen) {
                let map = sim.survey(c);
                let all = civ.pop as usize + map.drilling + map.squads.iter().map(|s| s.crew).sum::<usize>();
                assert_eq!(sim.folk.realms[c].people.len(), all, "{} in minute {minute}", civ.name);
            }
        }
    }
    let famous = sim.folk.realms.iter().map(|r| r.famous.len()).sum::<usize>();
    assert!(famous > 3, "{famous} people of note in four realms");
}

#[test]
#[ignore = "a measurement"]
fn looking_after_sixteen_realms_costs_little() {
    let mut sim = Sim::new(SimConfig {
        seed: 3,
        ai_civs: 16,
        protection_ticks: 0,
        ..Default::default()
    });
    for minute in 1..=80 {
        let start = std::time::Instant::now();
        run(&mut sim, 60);
        let step = start.elapsed().as_secs_f64() / 600.0;
        if minute % 20 > 0 {
            continue;
        }
        let start = std::time::Instant::now();
        for _ in 0..10 {
            for c in 0..sim.civs.len() {
                look(&mut sim, c);
            }
        }
        let folk = start.elapsed().as_secs_f64() / 10.0 / BEAT as f64;
        let people: usize = sim.folk.realms.iter().map(|r| r.people.len()).sum();
        let most = sim.folk.realms.iter().max_by_key(|r| r.people.len()).unwrap();
        println!(
            "{minute} min: {people} people; a step takes {:.0} us, of which {:.0} us ({:.1}%) for them; {} people take {} bytes",
            step * 1e6,
            folk * 1e6,
            100.0 * folk / step,
            most.people.len(),
            postcard::to_stdvec(most).unwrap().len(),
        );
    }
}

#[test]
fn everybody_gets_old_wherever_they_are() {
    let mut sim = village(60);
    let squad = militia(&mut sim);
    look(&mut sim, 0);
    let soldier = marching(&sim, squad)[0];
    let agent = hire_own_agent(&mut sim);
    assert_eq!(sim.folk.realms[0].get(agent).unwrap().duty, Duty::Errands);
    let day = sim.day();
    for id in [soldier, agent] {
        let p = sim.folk.realms[0].get_mut(id).unwrap();
        p.born = day - (p.span() as i32 + 1) * DAYS_PER_BIRTHDAY;
    }
    sim.drain_events();
    for _ in 0..3 {
        look(&mut sim, 0);
    }
    sound(&sim);
    let r = &sim.folk.realms[0];
    assert!(r.get(soldier).is_none() && r.get(agent).is_none());
    assert!(r.famous.iter().all(|f| f.0 != agent));
    let agents = &sim.civs[0].life.cloak.agents;
    assert!(
        agents.len() == 1 && agents[0].own.is_none(),
        "somebody takes over the work"
    );
    let name = agents[0].name();
    assert!(
        notices(&mut sim, A).iter().any(|t| t.1.contains(&name)),
        "and the ruler hears who"
    );
}

/// Somebody famous who has taken up errands.
fn hire_own_agent(sim: &mut Sim) -> u32 {
    put(sim, A, B::Tavern);
    run(sim, 3);
    let who = known(sim, 0);
    sim.civs[0].age = Age::Crown;
    for _ in 0..80 {
        sim.civs[0].stock = [4000.0; Resource::COUNT];
        sim.civs[0].life.cloak.agents.clear();
        sim.hire_agent(0).expect("hired");
        if sim.civs[0].life.cloak.agents[0].own.is_some() {
            return who;
        }
    }
    panic!("nobody we know wants to be an agent");
}

/// A grown-up who lives in a house and whose life the ruler follows, and nobody else to choose from.
fn known(sim: &mut Sim, c: usize) -> u32 {
    let day = sim.day();
    let r = &mut sim.folk.realms[c];
    r.famous.clear();
    let fit = |p: &&Person| (20..50).contains(&p.age(day)) && p.home > 0 && !p.away();
    let who = r.people.iter().find(fit).unwrap().id;
    r.pins = vec![who];
    who
}

fn notices(sim: &mut Sim, civ: CivId) -> Vec<(NoticeKind, String)> {
    let all = sim.drain_events().into_iter();
    all.filter_map(|e| match e {
        SimEvent::Notice(Audience::Civ(c), n) if c == civ => Some((n.kind, english(&n.text))),
        _ => None,
    })
    .collect()
}

#[test]
fn a_capture_is_the_same_whoever_looks_first() {
    for (from, to) in [(Z, A), (A, Z)] {
        for loser_first in [false, true] {
            let mut sim = village(50);
            let z = realm(&mut sim, "Zinc");
            grow(&mut sim, z, 40);
            let (f, t) = (usize::from(from.0), usize::from(to.0));
            look(&mut sim, f);
            look(&mut sim, t);
            let r = &sim.folk.realms[f];
            let there: Vec<u32> = r.people.iter().filter(|p| p.home > 0).map(|p| p.id).collect();
            let hall = sim.buildings.iter().find(|b| b.owner == from && b.is_town()).unwrap();
            let (hall, town) = (hall.id, hall.name.clone().unwrap());
            sim.folk.realms[t].news.clear();
            sim.take_town(hall, Some(to));
            for c in if loser_first { [f, t] } else { [t, f] } {
                look(&mut sim, c);
            }
            sound(&sim);
            assert!(sim.civs[f].fallen);
            let r = &sim.folk.realms[t];
            let came = there.iter().filter(|p| r.get(**p).is_some()).count();
            assert!(came * 10 >= there.len() * 6, "{came} of {} came along", there.len());
            let news = |w: News| r.news.iter().find(|i| i.what == w);
            assert_eq!(news(News::TookTown).map(|i| &i.town), Some(&town));
            assert!(news(News::NewTown).is_none(), "nobody has founded it");
        }
    }
}

#[test]
fn a_ruler_hears_who_was_captured_and_keeps_the_governor() {
    let mut sim = village(50);
    let z = realm(&mut sim, "Zinc");
    grow(&mut sim, z, 40);
    look(&mut sim, 1);
    look(&mut sim, 0);
    // A second hall, so that the realm lives on.
    let home = sim.capital(Z).unwrap().center();
    let spot = (sim.land.disc(home, 60.0))
        .find(|p| {
            let free = |q: TilePos| sim.tile(q).owner.is_none() && sim.tile(q).terrain.move_cost().is_some();
            p.center().dist(home) > 26.0
                && sim
                    .land
                    .square(*p, 4)
                    .all(|q| free(q) && sim.land.building_at(q).is_none())
        })
        .unwrap();
    let new = sim.place(Z, B::TownCenter, spot);
    sim.finish(new, true);
    look(&mut sim, 1);

    let governor = known(&mut sim, 1);
    let own = (0..200).find_map(|_| sim.folk_volunteer(1, 0.4)).unwrap();
    sim.civs[1].life.next_candidates = 0;
    run(&mut sim, 2);
    sim.civs[1].life.candidates[2].own = Some(own);
    assert_eq!(sim.hire_governor(1, 2), Ok(()));
    let hall = (sim.buildings.iter())
        .find(|b| b.owner == Z && b.is_town() && b.id != new)
        .unwrap()
        .id;
    let r = &mut sim.folk.realms[1];
    // They live in the town that falls.
    r.get_mut(governor).unwrap().home = hall.0;
    let friend = r
        .people
        .iter()
        .find(|p| p.id != governor && p.home > 0 && p.duty != Duty::Govern);
    let friend = friend.unwrap().id;
    r.get_mut(friend).unwrap().home = hall.0;
    r.pins.push(friend);
    let name = r.get(friend).unwrap().name.text();
    sim.drain_events();
    sim.take_town(hall, Some(A));
    assert!(!sim.civs[1].fallen);
    assert!(sim.folk.realms[0].get(friend).is_some() && sim.folk.realms[1].pins == [governor]);
    let told = notices(&mut sim, Z);
    assert!(
        told.iter().any(|t| t.0 == NoticeKind::Warning && t.1.contains(&name)),
        "{told:?}"
    );
    // The other town has people of its own, or the governor would be the whole realm.
    sim.civs[1].pop += 8;
    look(&mut sim, 1);
    look(&mut sim, 0);
    sound(&sim);
    assert_eq!(
        sim.folk.realms[1].get(governor).unwrap().duty,
        Duty::Govern,
        "still ours"
    );
}

#[test]
fn the_dead_do_not_take_office() {
    let mut sim = village(60);
    look(&mut sim, 0);
    let who = known(&mut sim, 0);
    let own = (0..200).find_map(|_| sim.folk_volunteer(0, 0.4)).unwrap();
    let name = own.name.clone();
    sim.civs[0].life.next_candidates = 0;
    run(&mut sim, 2);
    sim.civs[0].life.candidates[2].own = Some(own);
    sim.at_desk(0, |sim, d| sim.bury(0, who, super::years::End::Age, d));
    let gold = sim.civs[0].has(Resource::Gold);
    assert_eq!(sim.hire_governor(0, 2), Err(CommandError::Gone));
    assert_eq!(sim.civs[0].has(Resource::Gold), gold, "and nobody pays for it");
    let all = &sim.civs[0].life.candidates;
    assert!(
        all.len() == 3 && all.iter().all(|g| g.name() != name),
        "somebody else is waiting"
    );
    assert_eq!(sim.hire_governor(0, 2), Ok(()));
}

#[test]
fn each_squad_has_a_fate_of_its_own() {
    let mut sim = village(60);
    let (lost, home) = (militia(&mut sim), militia(&mut sim));
    let settlers = {
        let at = sim.capital(A).unwrap().center();
        let spot = sim.open_spot(Some(A), Pos::new(at.x, at.y + 3.0)).unwrap();
        sim.civs[0].pop -= UnitKind::Settler.def().pop;
        sim.add_unit(UnitKind::Settler, Some(A), spot)
    };
    look(&mut sim, 0);
    let crews = [lost, home, settlers].map(|u| marching(&sim, u));
    // All within the same four seconds.
    strike_down(&mut sim, lost, false);
    assert!(sim.disband(A, &[home]).is_ok());
    let u = sim.units.remove(settlers.0).unwrap();
    sim.folk.end(&u, Fate::Settled, u.crew());
    sim.civs[0].pop += u.crew();
    look(&mut sim, 0);
    sound(&sim);
    let r = &sim.folk.realms[0];
    assert!(crews[0].iter().all(|p| r.get(*p).is_none()), "the dead stay dead");
    for (crew, page) in [(&crews[1], Chapter::CameHome), (&crews[2], Chapter::Settled)] {
        for id in crew {
            assert!(r.get(*id).expect("alive").page(page).is_some(), "{page:?}");
        }
    }
    assert!(r.ended.is_empty());

    // Close to home, half of them limp back.
    let squad = militia(&mut sim);
    look(&mut sim, 0);
    let crew = marching(&sim, squad);
    strike_down(&mut sim, squad, true);
    look(&mut sim, 0);
    sound(&sim);
    let r = &sim.folk.realms[0];
    let back: Vec<&Person> = crew.iter().filter_map(|p| r.get(*p)).collect();
    assert!(back.len() == 1 && back[0].page(Chapter::LimpedHome).is_some());
}

#[test]
fn a_ship_takes_its_passengers_along() {
    let mut sim = village(60);
    let squad = militia(&mut sim);
    look(&mut sim, 0);
    let mut ship = sim.units.get(squad.0).unwrap().clone();
    ship.id = UnitId(900_000);
    ship.cargo = vec![sim.units.get(squad.0).unwrap().clone()];
    // Four aboard in two squads, and three of them ashore again.
    sim.folk.end(&ship, Fate::Fell, 3);
    let ended = &sim.folk.realms[0].ended;
    assert_eq!(
        ended.iter().map(|e| (e.unit, e.back)).collect::<Vec<_>>(),
        [(900_000, 2), (squad.0, 1)]
    );
}

#[test]
fn dates_hold_for_as_long_as_a_server_runs() {
    let mut sim = village(40);
    look(&mut sim, 0);
    let days = 70_000;
    sim.tick += days * TICKS_PER_DAY;
    for p in &mut sim.folk.realms[0].people {
        p.born += days as i32;
    }
    let day = sim.day();
    let who = known(&mut sim, 0);
    sim.at_desk(0, |sim, d| {
        d.write(who, Chapter::Moved, 0);
        d.r.next_fame = 0;
        assert!(sim.honour(0, who, Fame::Peacemaker, "", d));
    });
    let r = &sim.folk.realms[0];
    let p = r.get(who).unwrap();
    assert!(p.wrote_since(Chapter::Moved, day) && !p.wrote_since(Chapter::Moved, day + 1));
    assert_eq!(r.famous[0].2 as i32, day);
    let tale = sim.person(A, PersonId(who)).unwrap().detail.unwrap().tale;
    assert_eq!(tale.last().unwrap().tick, day as u64 * TICKS_PER_DAY);
}

#[test]
fn stones_abroad_are_known_as_we_last_saw_them() {
    let mut sim = village(40);
    let z = realm(&mut sim, "Zinc");
    grow(&mut sim, z, 30);
    look(&mut sim, 1);
    let lay = |sim: &mut Sim| {
        let who = known(sim, 1);
        sim.at_desk(1, |sim, d| sim.bury(1, who, super::years::End::Age, d));
        sim.folk.realms[1].stones.last().unwrap().at
    };
    let theirs = |sim: &Sim| -> Vec<TilePos> { sim.folk_view(A).stones.iter().map(|s| s.at).collect() };
    // We have been there once.
    sim.civs[0].sight.fill(Sight::Explored);
    let at = lay(&mut sim);
    look(&mut sim, 0);
    assert!(theirs(&sim).is_empty(), "nobody of ours has seen it");
    assert_eq!(sim.folk_view(Z).stones.len(), 1);
    let i = sim.land.idx(at);
    sim.civs[0].sight[i] = Sight::Visible;
    assert_eq!(theirs(&sim), [at], "at once");
    look(&mut sim, 0);
    sim.civs[0].sight[i] = Sight::Explored;
    assert_eq!(theirs(&sim), [at], "and remembered");
    let copy = Sim::load(&sim.save()).unwrap();
    assert_eq!(theirs(&copy), [at], "in the save as well");
    // It makes way for a road while we are not looking.
    sim.land.set_road(at, true);
    look(&mut sim, 1);
    look(&mut sim, 0);
    assert_ne!(sim.folk.realms[1].stones[0].at, at);
    assert_eq!(theirs(&sim), [at], "as far as we know");
    sim.civs[0].sight[i] = Sight::Visible;
    look(&mut sim, 0);
    assert!(theirs(&sim).is_empty(), "until we look again");
}

#[test]
fn the_fallen_have_no_peaceful_words() {
    for f in Fame::ALL {
        assert_eq!(super::fame::words(Some(*f), None, true, false), EPITAPHS_FALLEN);
        assert_eq!(super::fame::words(Some(*f), None, false, false), f.def().epitaphs);
    }
}

#[test]
fn only_six_titles_are_shown_to_help() {
    let mut sim = village(60);
    look(&mut sim, 0);
    let r = &mut sim.folk.realms[0];
    r.famous = (r.people.iter().zip(Fame::ALL).take(8))
        .map(|(p, f)| (p.id, *f, 0))
        .collect();
    let v = sim.folk_view(A);
    let helping = v.notables.iter().filter(|n| n.helps == n.fame).count();
    assert_eq!((v.notables.len(), helping), (8, FAMOUS_AT_WORK));
    assert!(v.notables[7].helps.is_empty());
    let last = sim.person(A, v.notables[7].id).unwrap().detail.unwrap();
    assert!(last.fame.len() == 1 && last.helps.is_empty());
}

#[test]
fn notables_are_found_with_their_squad() {
    let mut sim = village(50);
    let squad = militia(&mut sim);
    look(&mut sim, 0);
    let who = marching(&sim, squad)[0];
    sim.follow(0, PersonId(who), true).unwrap();
    let pin = sim.folk_view(A).pins[0].clone();
    assert_eq!((pin.unit, pin.at), (Some(squad), None));
}

#[test]
fn one_is_not_several() {
    let mut sim = village(60);
    look(&mut sim, 0);
    for _ in 0..12 {
        sim.folk.realms[0].tally = Tally {
            born: 1,
            wed: 1,
            died: 1,
            came: 1,
        };
        sim.at_desk(0, |sim, d| sim.press(0, d));
        let page = sim.folk.realms[0].gazettes.last().unwrap();
        assert_eq!(page.register.len(), 4);
        for l in &page.register {
            let l = english(l);
            assert!(l.contains("one") && !l.contains('1'), "{l}");
        }
    }
}
