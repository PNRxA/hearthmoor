//! Governors, towns, dilemmas that remember, deeds and the chronicle.

use super::*;
use crate::governors::Governor;
use hm_words::english;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;

/// Lets three candidates come and takes the first.
fn hire(sim: &mut Sim) -> Governor {
    sim.civs[0].pop = 30;
    sim.civs[0].life.candidates.clear();
    sim.civs[0].life.next_candidates = 0;
    run(sim, 1);
    assert_eq!(sim.own(A).life.candidates.len(), 3);
    sim.command(A, &Command::HireGovernor { choice: 0 }).unwrap();
    sim.civs[0].life.governors.last().unwrap().clone()
}

/// A second finished town for A.
fn colony(sim: &mut Sim) -> BuildingId {
    let home = sim.capital(A).unwrap().center();
    let mut spots: Vec<TilePos> = (sim.land.disc(home, 60.0))
        .filter(|p| p.center().dist(home) > 28.0)
        .collect();
    spots.sort_by(|a, b| a.center().dist(home).total_cmp(&b.center().dist(home)));
    let at = (spots.into_iter())
        .find(|p| sim.check_ground(B::TownCenter, *p, |o| o.is_none(), Some(A)).is_ok())
        .expect("free land");
    let id = sim.place(A, B::TownCenter, at);
    sim.finish(id, true);
    id
}

#[test]
fn governors_are_hired_posted_and_felt() {
    let mut sim = duel();
    assert_eq!(sim.command(A, &Command::HireGovernor { choice: 0 }), Err(Er::Gone));
    let gold = sim.civs[0].has(Resource::Gold);
    let g = hire(&mut sim);
    assert!(sim.civs[0].has(Resource::Gold) <= gold - 40.0 + 1.0);
    assert!(sim.civs[0].life.candidates.is_empty(), "the others leave");
    let town = hall(&sim, A);
    assert_eq!(g.town, Some(town), "a town without a governor comes first");

    // One in office and one in waiting; there is no third chair until there is a second town.
    let second = hire(&mut sim);
    assert_eq!(second.town, None);
    sim.civs[0].life.next_candidates = 0;
    run(&mut sim, 1);
    assert_eq!(sim.command(A, &Command::HireGovernor { choice: 1 }), Err(Er::NoChair));
    let other = colony(&mut sim);
    sim.command(A, &Command::HireGovernor { choice: 1 }).unwrap();

    // Those who want the same chair swap.
    let post = |governor, town| Command::AssignGovernor { governor, town };
    sim.command(A, &post(g.id, Some(other))).unwrap();
    sim.command(A, &post(second.id, Some(other))).unwrap();
    let at = |sim: &Sim, id| sim.civs[0].life.governors.iter().find(|g| g.id == id).unwrap().town;
    assert_eq!((at(&sim, second.id), at(&sim, g.id)), (Some(other), None));
    let theirs = hall(&sim, Z);
    assert_eq!(sim.command(A, &post(g.id, Some(theirs))), Err(Er::NotYours));
    assert_eq!(sim.command(Z, &post(g.id, Some(theirs))), Err(Er::Gone));
    sim.command(A, &Command::DismissGovernor { governor: g.id }).unwrap();
    assert_eq!(sim.command(A, &post(g.id, None)), Err(Er::Gone));
}

#[test]
fn a_governor_changes_one_town_and_grows_better_at_it() {
    let mut sim = duel();
    let farm_town = hall(&sim, A);
    let other = colony(&mut sim);
    hire(&mut sim);
    let g = &mut sim.civs[0].life.governors[0];
    (g.character, g.town, g.level, g.service) = (GovernorTrait::GreenFingered, Some(farm_town), 1, 0.0);
    sim.civs[0].mods_dirty = true;
    sim.refresh_mods(0);
    let food = |sim: &Sim, t| sim.civs[0].local_mods(t).output_for(B::Farm);
    assert!((food(&sim, farm_town) - 1.14).abs() < 1e-4);
    assert_eq!(food(&sim, other), 1.0, "only where they govern");
    assert_eq!(sim.civs[0].mods.food, 0.10, "and not the realm as a whole");
    sim.civs[0].life.governors[0].service = 4.99;
    run(&mut sim, 3);
    assert_eq!(sim.civs[0].life.governors[0].level, 2);
    sim.refresh_mods(0);
    assert!((food(&sim, farm_town) - 1.175).abs() < 1e-4);
}

#[test]
fn governors_ask_and_leave_when_nobody_listens() {
    let mut sim = duel();
    let g = hire(&mut sim);
    let answer = |grant| Command::AnswerPlea { governor: g.id, grant };
    assert_eq!(sim.command(A, &answer(true)), Err(Er::Gone));
    let ask = |sim: &mut Sim| sim.civs[0].life.governors[0].plea = Some((Plea::Raise, sim.tick + 1000));
    ask(&mut sim);
    let before = sim.civs[0].has(Resource::Gold);
    sim.command(A, &answer(true)).unwrap();
    assert_eq!(before - sim.civs[0].has(Resource::Gold), 60.0);
    assert!(sim.civs[0].life.governors[0].loyalty > 80.0);
    for _ in 0..4 {
        ask(&mut sim);
        sim.command(A, &answer(false)).unwrap();
    }
    run(&mut sim, 2);
    assert!(sim.civs[0].life.governors.is_empty());

    // Retirement and death come to all, and are written down.
    let g = hire(&mut sim);
    sim.civs[0].life.governors[0].retires = 0;
    run(&mut sim, 2);
    assert!(sim.civs[0].life.governors.is_empty() && sim.civs[0].life.prestige > 0);
    let told = sim.chronicle_for(A).events;
    assert!(told.iter().filter(|e| english(&e.text).contains(g.name())).count() >= 2);
}

#[test]
fn a_town_makes_a_name_for_itself() {
    let mut sim = duel();
    teach_all(&mut sim, 0);
    let town = hall(&sim, A);
    let focus = |f| Command::SetFocus { town, focus: f };
    let gold = sim.civs[0].has(Resource::Gold);
    sim.command(A, &focus(Focus::Farming)).unwrap();
    assert_eq!(sim.civs[0].has(Resource::Gold), gold, "the first choice is free");
    for _ in 0..3 {
        raise(&mut sim, A, B::Farm);
    }
    run(&mut sim, 1);
    let view = |sim: &Sim| sim.own(A).life.towns[0].clone();
    assert_eq!((view(&sim).weight, view(&sim).rank), (3, 0));
    sim.civs[0].life.towns.get_mut(&town.0).unwrap().renown = 1000.0;
    run(&mut sim, 2);
    assert_eq!(view(&sim).rank, 2, "renown alone is not enough for more");
    let sign = sim.buildings_for(A).into_iter().find(|b| b.id == town).unwrap().focus;
    assert_eq!(sign, Some((Focus::Farming, 2)));
    sim.refresh_mods(0);
    assert!((sim.civs[0].local_mods(town).food - 0.12).abs() < 1e-4);

    let gold = sim.civs[0].has(Resource::Gold);
    sim.command(A, &focus(Focus::Arts)).unwrap();
    assert_eq!(gold - sim.civs[0].has(Resource::Gold), 180.0);
    assert_eq!((view(&sim).rank, view(&sim).renown), (0, 0.0));
}

#[test]
fn halls_do_one_thing_at_a_time() {
    let mut sim = duel();
    let town = hall(&sim, A);
    let start = |project| Command::StartProject { town, project };
    assert_eq!(sim.command(A, &start(Project::GuestHouse)), Err(Er::NeedsHall(2)));
    let wood = sim.civs[0].has(Resource::Wood);
    sim.command(A, &start(Project::VillageGreen)).unwrap();
    assert_eq!(sim.command(A, &Command::UpgradeHall { town }), Err(Er::HallBusy));
    sim.command(A, &Command::CancelProject { town }).unwrap();
    assert_eq!(sim.civs[0].has(Resource::Wood), wood, "giving up costs nothing");
    assert_eq!(sim.command(A, &Command::CancelProject { town }), Err(Er::Gone));

    sim.command(A, &start(Project::VillageGreen)).unwrap();
    run(&mut sim, 40);
    assert_eq!(sim.own(A).life.towns[0].done, [Project::VillageGreen]);
    assert!(
        sim.civs[0]
            .happiness_factors
            .iter()
            .any(|f| english(&f.0) == "Town life" && f.1 == 2.0)
    );
    assert_eq!(sim.command(A, &start(Project::VillageGreen)), Err(Er::LimitReached));

    // Some things can always be done again.
    for _ in 0..2 {
        let prestige = sim.civs[0].life.prestige;
        sim.command(A, &start(Project::NewBallad)).unwrap();
        run(&mut sim, 65);
        assert_eq!(sim.civs[0].life.prestige, prestige + 1);
    }

    let beds = sim.own(A).housing;
    sim.command(A, &Command::UpgradeHall { town }).unwrap();
    run(&mut sim, 65);
    assert_eq!((sim.own(A).housing, sim.own(A).life.towns[0].hall), (beds + 5, 2));
    assert_eq!(
        sim.command(A, &Command::UpgradeHall { town }),
        Err(Er::NeedsAge(Age::Iron))
    );
    assert_eq!(sim.command(Z, &Command::UpgradeHall { town }), Err(Er::NotYours));
}

#[test]
fn dilemmas_remember() {
    let mut sim = duel();
    sim.civs[0].dilemma = Some((Dilemma::Refugees, u64::MAX));
    let answer = |dilemma, option| Command::AnswerDilemma { dilemma, option };
    sim.command(A, &answer(Dilemma::Refugees, 0)).unwrap();
    let due = sim.civs[0].life.sequels[0];
    assert_eq!(due.0, Dilemma::DebtRepaid);
    sim.civs[0].next_dilemma = 0;
    sim.civs[0].life.feast_year = u32::MAX;
    sim.tick = due.1;
    sim.dilemma_step(0);
    assert_eq!(sim.civs[0].dilemma.unwrap().0, Dilemma::DebtRepaid);
    assert!(sim.civs[0].life.sequels.is_empty());
    let food = sim.civs[0].has(Resource::Food);
    sim.civs[0].storage = 1e5;
    sim.command(A, &answer(Dilemma::DebtRepaid, 0)).unwrap();
    assert_eq!(sim.civs[0].has(Resource::Food), food + 140.0);

    // Nothing repeats while it is fresh, and nothing that needs a past comes without one.
    let mut told = Vec::new();
    for _ in 0..8 {
        sim.civs[0].next_dilemma = 0;
        sim.dilemma_step(0);
        let Some((d, _)) = sim.civs[0].dilemma.take() else {
            continue;
        };
        assert!(!told.contains(&d) && d.feast().is_none(), "{d:?} again");
        assert_ne!(d, Dilemma::FoundlingGrown);
        told.push(d);
    }
    assert!(told.len() >= 4);
}

#[test]
fn every_dilemma_has_an_answer_that_costs_nothing() {
    for d in Dilemma::ALL {
        let last = d.def().options.len() as u8 - 1;
        assert!(
            dilemma::price(*d, last).is_empty(),
            "{d:?}: silence must not cost anything"
        );
    }
    let tales = Dilemma::ALL.iter().filter(|d| d.feast().is_none()).count();
    assert!(tales >= 24, "{tales}");
}

#[test]
fn a_dilemma_about_a_neighbour_changes_what_they_think() {
    let mut sim = duel();
    sim.civs[0].dilemma = Some((Dilemma::GoatBorder, u64::MAX));
    sim.cast(0, Dilemma::GoatBorder);
    assert_eq!(sim.own(A).life.about, "Zinc");
    let before = sim.opinion(Z, A);
    let answer = Command::AnswerDilemma {
        dilemma: Dilemma::GoatBorder,
        option: 0,
    };
    sim.command(A, &answer).unwrap();
    assert!(sim.opinion(Z, A) > before + 10.0);
}

#[test]
fn a_festival_is_offered_once_a_year_and_decorates_the_streets() {
    let mut sim = duel();
    sim.civs[0].pop = 30;
    sim.civs[0].next_dilemma = 0;
    let mut offered = 0;
    let mut asked = Vec::new();
    for day in 0..24 {
        sim.tick = day * TICKS_PER_DAY + 1;
        sim.civs[0].next_dilemma = sim.tick + 1;
        sim.dilemma_step(0);
        if let Some((d, _)) = sim.civs[0].dilemma.take() {
            let season = d.feast().expect("a festival");
            assert_eq!(season, sim.season());
            offered += 1;
            asked.push(season);
            sim.civs[0].dilemma = Some((d, u64::MAX));
            fill(&mut sim, 0);
            let answer = Command::AnswerDilemma { dilemma: d, option: 0 };
            sim.command(A, &answer).unwrap();
            assert_eq!(sim.civs_for(Z)[0].feast, Some(season), "neighbours see it");
        }
    }
    assert_eq!(offered, 2, "two years, two festivals");
    assert_ne!(asked[0], asked[1], "not always the same one");
    sim.life_step(0);
    assert!(sim.civs[0].life.prestige >= 12);
}

#[test]
fn the_saga_moves_on() {
    let mut sim = duel();
    sim.civs[0].pop = 25;
    sim.saga_step(0);
    let life = &sim.civs[0].life;
    assert_eq!((life.saga, life.prestige), (1, 5));
    assert!(sim.own(A).life.saga_progress <= SAGA[1].amount);
    // Nobody waits for ruins that others have searched already.
    sim.civs[0].life.saga = 2;
    for i in 0..sim.pois.len() {
        sim.pois[i].spent = Some(1);
    }
    sim.saga_step(0);
    assert_eq!(sim.civs[0].life.saga, 3);
}

#[test]
fn only_the_first_does_a_great_deed() {
    let mut sim = duel();
    sim.cfg.raiders = true;
    sim.drain_events();
    for c in 0..2 {
        sim.civs[c].camps_cleared = 8;
        sim.deeds_step(c);
    }
    let i = Deed::QuietRoads.index();
    // Everyone hears of it, but not where they live.
    let events = sim.drain_events();
    let told = events.iter().find_map(|e| match e {
        SimEvent::Notice(Audience::All, n) if english(&n.text).starts_with("Great deed") => Some(n),
        _ => None,
    });
    assert_eq!(told.expect("news of the deed").at, None);
    assert_eq!(sim.annals.deeds[i].unwrap().0, A);
    assert_eq!(
        (sim.civs[0].life.prestige, sim.civs[1].life.prestige),
        (DEED_PRESTIGE, 0)
    );
    assert_eq!(sim.own(Z).life.deeds[i].holder, Some(A));
    sim.update_score(0);
    assert_eq!(sim.own(A).score.prestige, DEED_PRESTIGE);
}

#[test]
fn the_hearth_tree_ends_an_era_and_the_world_goes_on() {
    let mut sim = duel();
    sim.cfg.raiders = true;
    sim.pois = Table::default();
    sim.civs[0].protected_until = u64::MAX;
    sim.civs[1].protected_until = u64::MAX;
    sim.civs[0].met.clear();
    sim.civs[1].met.clear();
    sim.chronicle(Some(A), ChronicleKind::Feast, "Ash held a feast.".into());
    run(&mut sim, 125);
    assert_eq!(
        sim.chronicle_for(Z).lines.len(),
        1,
        "strangers know nothing of each other"
    );
    assert!(
        !sim.chronicle_for(Z)
            .events
            .iter()
            .any(|e| english(&e.text).contains("feast"))
    );
    sim.civs[0].camps_cleared = 8;
    sim.deeds_step(0);

    sim.civs[0].stock = [1e5; Resource::COUNT];
    teach_all(&mut sim, 0);
    let rev = sim.chronicle_revision(Z);
    let tree = {
        let at = spot(&sim, A, B::WorldTree).expect("room for the tree");
        sim.place(A, B::WorldTree, at)
    };
    sim.finish(tree, false);
    assert_ne!(sim.chronicle_revision(Z), rev);
    let told = sim.chronicle_for(Z);
    assert_eq!((told.era, told.past.len(), told.past[0].winner), (2, 1, A));
    assert_eq!(told.lines.len(), 2, "the book is read out to everyone");
    assert!(told.events.iter().any(|e| english(&e.text).contains("feast")));
    assert_eq!(sim.civs_for(Z)[0].laurels, 1);
    assert!(sim.annals.deeds[Deed::QuietRoads.index()].is_none(), "open again");
    // The largest realm there is does not end the new era by being what it already was.
    sim.civs[0].pop = 700;
    sim.raise_goals();
    let people = sim.own(A).life.deeds[Deed::FiveHundredHearths.index()];
    assert_eq!((people.progress, people.goal), (700, 850));
    sim.civs[0].pop = 40;
    run(&mut sim, 5);
    assert_eq!(sim.annals.era, 2);
    let camps = |sim: &Sim| sim.civs[0].life.deeds[Deed::QuietRoads.index()];
    assert_eq!(camps(&sim), 0, "a fresh count for everyone");

    // Felling the tree and growing it again is only a wonder.
    let prestige = sim.civs[0].life.prestige;
    sim.command(A, &Command::Demolish { building: tree }).unwrap();
    let at = spot(&sim, A, B::WorldTree).unwrap();
    let again = sim.place(A, B::WorldTree, at);
    sim.finish(again, false);
    assert_eq!((sim.annals.era, sim.civs[0].life.prestige), (2, prestige));

    // A later era ends with the last of its deeds. Without raiders, nobody waits for camps to be cleared.
    sim.cfg.raiders = false;
    let open = |d: &&Deed| d.def().again > 0 && **d != Deed::QuietRoads;
    assert!(!sim.own(A).life.deeds.iter().any(|d| d.deed == Deed::QuietRoads));
    for d in Deed::ALL.iter().filter(open) {
        assert_eq!(sim.annals.era, 2);
        sim.claim_deed(Z, *d);
    }
    assert_eq!((sim.annals.era, sim.annals.past[1].winner), (3, Z));
}

#[test]
fn the_chronicle_stays_small() {
    let mut sim = duel();
    sim.civs[1].fallen = false;
    for n in 1..=2000u64 {
        sim.tick = n * 2 * MINUTE;
        sim.civs[0].pop = n as u32;
        sim.chronicle_step();
        sim.chronicle(Some(A), ChronicleKind::Governor, "Somebody arrived.".into());
    }
    sim.chronicle(Some(A), ChronicleKind::Era, "It ended.".into());
    let told = sim.chronicle_for(A);
    assert!(told.events.len() <= 400 && told.events.last().unwrap().kind == ChronicleKind::Era);
    let line = &told.lines[0];
    assert!((80..=160).contains(&line.points.len()), "{}", line.points.len());
    // Point n is still the world at tick (n + 1) * every.
    for (n, p) in line.points.iter().enumerate() {
        assert_eq!(u64::from(p.1), (n as u64 + 1) * u64::from(told.every) / (2 * MINUTE));
    }
    assert!(sim.save().len() < 200_000);
}

#[test]
fn a_captured_town_starts_a_new_page() {
    let mut sim = duel();
    let town = hall(&sim, A);
    colony(&mut sim);
    sim.command(
        A,
        &Command::SetFocus {
            town,
            focus: Focus::Trade,
        },
    )
    .unwrap();
    hire(&mut sim);
    sim.take_town(town, Some(Z));
    run(&mut sim, 2);
    assert!(!sim.civs[0].life.towns.contains_key(&town.0));
    assert!(sim.civs[0].life.governors.iter().all(|g| g.town != Some(town)));
    assert_eq!(sim.civs[1].life.towns[&town.0].focus, None);
}

/// Computer realms use all of it, and stewards leave the big decisions alone.
#[test]
fn rulers_of_every_kind_live_with_it() {
    let mut sim = Sim::new(SimConfig {
        seed: 5,
        width: 128,
        height: 128,
        ai_civs: 3,
        ..Default::default()
    });
    let me = sim
        .spawn_civ(CivSpec {
            name: "Away".into(),
            culture: Culture::Aldermoor,
            controller: Controller::Steward,
        })
        .unwrap();
    run(&mut sim, 45 * 60);
    let lives: Vec<LifeView> = (0..3).map(|c| sim.own(CivId(c)).life).collect();
    assert!(lives.iter().all(|l| !l.governors.is_empty()));
    assert!(lives.iter().any(|l| l.towns.iter().any(|t| t.rank >= 2)));
    assert!(lives.iter().all(|l| l.towns.iter().any(|t| t.done.len() > 2)));
    assert!(lives.iter().all(|l| l.saga > 3));
    let mine = sim.own(me).life;
    assert!(mine.governors.is_empty() && mine.towns.iter().all(|t| t.focus.is_none() && t.done.is_empty()));
    assert!(mine.towns.iter().all(|t| t.hall == 1 && t.work.is_none()));
}

#[test]
fn the_edge_of_the_world_is_walked_not_looked_at() {
    let mut sim = duel();
    let i = Deed::RoundTheWorld.index();
    sim.deeds_step(0);
    let before = sim.civs[0].life.deeds[i];
    sim.civs[0].stock = [1e5; Resource::COUNT];
    teach_all(&mut sim, 0);
    let tower = raise(&mut sim, A, B::SkyObservatory);
    run(&mut sim, 6);
    assert!(sim.civs[0].all_seeing);
    sim.command(A, &Command::Demolish { building: tower }).unwrap();
    run(&mut sim, 12);
    assert!(!sim.civs[0].all_seeing && sim.explored(0, TilePos::new(4, 4)));
    assert!(sim.civs[0].life.deeds[i] <= before + 2, "seeing is not walking");
    assert!(sim.annals.deeds[i].is_none());
    // Going there still counts.
    let rim = sim.civs[0].life.rim.iter().filter(|r| **r).count();
    let home = sim.capital(A).unwrap().center();
    let scout = army(&mut sim, A, UnitKind::Scout, 1, home)[0];
    sim.units.get_mut(scout.0).unwrap().pos = Pos::new(4.5, 4.5);
    sim.deeds_step(0);
    assert!(sim.civs[0].life.rim.iter().filter(|r| **r).count() > rim);
}

#[test]
fn a_fallen_court_gives_its_names_back() {
    let mut sim = duel();
    hire(&mut sim);
    let full = sim.civs[0].life.governors[0].clone();
    sim.civs[1].life.governors = (0..GOVERNOR_NAMES.len() as u8)
        .map(|name| Governor { name, ..full.clone() })
        .collect();
    // Even in a world where every name is taken, nobody at one court shares theirs.
    for _ in 0..40 {
        sim.civs[0].life.candidates.clear();
        sim.civs[0].life.next_candidates = 0;
        sim.governors_step(0);
        let life = &sim.civs[0].life;
        let mut names: Vec<u8> = life.governors.iter().chain(&life.candidates).map(|g| g.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 4);
    }
    sim.fall(Z);
    assert!(sim.civs[1].life.governors.is_empty());
}

#[test]
fn sequels_leave_room_to_breathe() {
    let mut sim = duel();
    sim.civs[0].life.feast_year = u32::MAX;
    sim.civs[0].life.sequels = vec![(Dilemma::DebtRepaid, 0), (Dilemma::FoundlingGrown, 0)];
    run(&mut sim, 2);
    let (d, _) = sim.civs[0].dilemma.unwrap();
    let answer = Command::AnswerDilemma { dilemma: d, option: 2 };
    sim.command(A, &answer).unwrap();
    run(&mut sim, 60);
    assert!(sim.civs[0].dilemma.is_none());
    run(&mut sim, 40);
    assert!(sim.civs[0].dilemma.is_some());
}

#[test]
fn bandits_who_were_paid_twice_open_an_inn() {
    let mut sim = duel();
    assert!(!sim.bandits_retired(0));
    sim.remember(0, Dilemma::SameRope, 2);
    assert!(!sim.bandits_retired(0));
    sim.remember(0, Dilemma::SameRope, 0);
    assert!(sim.bandits_retired(0));
}

#[test]
fn a_finer_hall_is_no_finer_home() {
    let mut sim = duel();
    let town = hall(&sim, A);
    for tier in 1..=4 {
        sim.buildings.get_mut(town.0).unwrap().tier = tier;
        assert_eq!(sim.buildings.get(town.0).unwrap().home_tier().tax, HOUSE_TIERS[0].tax);
    }
}

#[test]
fn friends_who_quarrel_all_day_do_not_fill_the_book() {
    let mut sim = duel();
    for _ in 0..50 {
        for (a, b) in [(A, Z), (Z, A)] {
            let deal = Deal::Alliance;
            sim.command(a, &Command::Propose { to: b, deal }).unwrap();
        }
        assert_eq!(sim.relation(A, Z), Relation::Allied);
        sim.command(A, &Command::BreakPact { with: Z }).unwrap();
    }
    let events = sim.annals.events.iter();
    assert_eq!(events.filter(|e| e.kind == ChronicleKind::Peace).count(), 1);
}

/// An old realm has no empty ground left; it clears some.
#[test]
fn computer_realms_make_room_for_the_hearth_tree() {
    let mut sim = Sim::new(SimConfig {
        seed: 12,
        width: 128,
        height: 128,
        ai_civs: 1,
        raiders: false,
        ..Default::default()
    });
    teach_all(&mut sim, 0);
    sim.civs[0].pop = 100;
    // Huts wherever there is room for the tree.
    while let Some(at) = spot(&sim, A, B::House) {
        let id = sim.place(A, B::House, at);
        sim.finish(id, true);
        sim.civs[0].stock = [2e4; Resource::COUNT];
    }
    for _ in 0..15 * 60 {
        sim.civs[0].stock = [2e4; Resource::COUNT];
        sim.civs[0].pop = 150;
        run(&mut sim, 1);
        if sim.buildings.iter().any(|b| b.kind.is_wonder()) {
            return;
        }
    }
    panic!("no wonder was ever begun");
}
