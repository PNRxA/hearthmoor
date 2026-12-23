//! Faiths, pilgrims and agents.

use super::*;
use crate::agents::Post;
use crate::faith::Flock;
use hm_words::english;

const T: [Tenet; 2] = [Tenet::OpenTable, Tenet::LongMemory];

fn found(faith: Faith, tenets: [Tenet; 2]) -> Command {
    Command::FoundFaith { faith, tenets }
}

/// A realm with everything it takes to found a faith, and the towns' pages filled in.
fn pious(sim: &mut Sim, civ: CivId) {
    raise(sim, civ, B::Shrine);
    sim.civs[usize::from(civ.0)].culture = 1000.0;
    run(sim, 2);
}

fn flock(sim: &mut Sim, civ: CivId) -> &mut Flock {
    let town = hall(sim, civ);
    sim.faiths.flocks.get_mut(&town.0).expect("a flock")
}

/// Has a realm hear of a town without going there.
fn note(sim: &mut Sim, c: usize, town: BuildingId) {
    let seen = sim.look_at(c, sim.buildings.get(town.0).unwrap(), &sim.towers());
    sim.civs[c].life.cloak.seen.insert(town.0, seen);
}

/// Somebody of ours stands beside their hall.
fn lookout(sim: &mut Sim, civ: CivId, at: CivId) -> UnitId {
    let p = sim.capital(at).unwrap().center();
    let id = army(sim, civ, UnitKind::Scout, 1, Pos::new(p.x, p.y + 4.0))[0];
    run(sim, 6);
    id
}

/// Two realms in the Bronze Age or later with a tavern, who know each other's towns.
fn shady() -> Sim {
    let mut sim = duel();
    for c in 0..2 {
        teach_all(&mut sim, c);
        fill(&mut sim, c);
        sim.civs[c].pop = 80;
        sim.civs[c].happiness = 55.0;
        let id = CivId(c as u16);
        raise(&mut sim, id, B::Tavern);
    }
    let (a, z) = (hall(&sim, A), hall(&sim, Z));
    note(&mut sim, 0, z);
    note(&mut sim, 1, a);
    run(&mut sim, 1);
    sim
}

fn hire(sim: &mut Sim, civ: CivId) -> u32 {
    sim.command(civ, &Command::HireAgent).unwrap();
    let a = sim.civs[usize::from(civ.0)].life.cloak.agents.last_mut().unwrap();
    a.post = Post::Home;
    a.id
}

fn send(agent: u32, town: BuildingId, mission: Mission) -> Command {
    Command::SendAgent { agent, town, mission }
}

/// Sends an agent out again and again, with fresh grudges and purses, until an errand ends as asked.
fn until(sim: &mut Sim, agent: u32, mission: Mission, done: impl Fn(&Sim) -> bool) {
    let town = hall(sim, Z);
    for _ in 0..60 {
        sim.civs[0].life.cloak.grudges.clear();
        sim.civs[0].life.cloak.agents[0].post = Post::Home;
        sim.civs[1].life.cloak.peace_until = 0;
        for c in 0..2 {
            fill(sim, c);
            sim.civs[c].happiness = 55.0;
        }
        sim.command(A, &send(agent, town, mission)).unwrap();
        for _ in 0..150 {
            run(sim, 1);
            if done(sim) {
                return;
            }
            if sim.civs[0].life.cloak.agents[0].post == Post::Home {
                break;
            }
        }
    }
    panic!("{mission:?} never ended that way");
}

#[test]
fn a_faith_is_founded_once_and_by_those_who_can() {
    let mut sim = duel();
    run(&mut sim, 2);
    let first = found(Faith::KeptFlame, T);
    assert_eq!(sim.command(A, &first), Err(Er::NeedsBuilding(B::Shrine)));
    raise(&mut sim, A, B::Shrine);
    sim.civs[0].culture = 0.0;
    assert_eq!(sim.command(A, &first), Err(Er::NeedsCulture(80)));
    assert_eq!(sim.own(A).faith.refusal, Some(Er::NeedsCulture(80)));
    sim.civs[0].culture = 80.0;
    let twice = [Tenet::OpenTable; 2];
    assert_eq!(sim.command(A, &found(Faith::KeptFlame, twice)), Err(Er::Invalid));
    sim.command(A, &first).unwrap();
    assert_eq!(
        sim.command(A, &found(Faith::LongRiver, T)),
        Err(Er::HasFaith),
        "one is enough for anybody"
    );

    pious(&mut sim, Z);
    assert_eq!(sim.command(Z, &first), Err(Er::FaithTaken));
    sim.civs[1].culture = 100.0;
    assert_eq!(sim.command(Z, &found(Faith::LongRiver, T)), Err(Er::NeedsCulture(140)));
    sim.civs[1].culture = 200.0;
    sim.command(Z, &found(Faith::LongRiver, T)).unwrap();
    run(&mut sim, 10);

    let view = sim.own(A).faith;
    assert_eq!(
        (view.ours, view.founded),
        (Some(Faith::KeptFlame), Some(Faith::KeptFlame))
    );
    assert_eq!(view.creeds.len(), 2);
    let mark = sim
        .buildings_for(A)
        .into_iter()
        .find(|b| b.id == hall(&sim, A))
        .unwrap();
    assert_eq!(mark.faith, Some(Faith::KeptFlame), "the hall shows it");
    assert!((sim.civs[0].mods.growth - 0.10).abs() < 1e-4, "and people live by it");
}

#[test]
fn faith_spreads_by_word_of_mouth_and_nobody_is_poorer() {
    let mut sim = duel();
    teach_all(&mut sim, 0);
    pious(&mut sim, A);
    raise(&mut sim, A, B::Temple);
    sim.civs[0].pop = 60;
    sim.command(A, &found(Faith::WiderSky, T)).unwrap();
    // Next door, for the sake of the test.
    let (a, z) = (sim.capital(A).unwrap().center(), hall(&sim, Z));
    let far = sim.buildings.get(z.0).unwrap().center().dist(a);
    run(&mut sim, 120);
    let heard = flock(&mut sim, Z).voices[Faith::WiderSky.index()];
    assert_eq!(heard > 0.0, far < 45.0, "earshot, {far} tiles");

    // With a road between them the word gets through, however far.
    let caravan = army(&mut sim, A, UnitKind::Caravan, 1, a)[0];
    let from = hall(&sim, A);
    let route = sim.command(A, &Command::CreateRoute { caravan, from, to: z });
    if route.is_ok() {
        run(&mut sim, 10);
        let now = flock(&mut sim, Z).voices[Faith::WiderSky.index()];
        assert!(now > heard + 1.0, "traders talk: {heard} to {now}");
        let zeal = Command::SetFaithStance {
            stance: FaithStance::Fervour,
        };
        sim.command(Z, &zeal).unwrap();
        run(&mut sim, 6);
        assert!(flock(&mut sim, Z).voices[Faith::WiderSky.index()] < now * 0.6);
        let back = Command::SetFaithStance {
            stance: FaithStance::Tolerance,
        };
        assert_eq!(sim.command(Z, &back), Err(Er::NotNow), "minds take time to change");
        sim.civs[1].life.stance_until = 0;
        sim.command(Z, &back).unwrap();
    }

    // Once they keep it, the founder gets letters and the hosts lose nothing.
    let f = flock(&mut sim, Z);
    f.shares[Faith::WiderSky.index()] = 0.9;
    sim.civs[1].pop = 60;
    run(&mut sim, 12);
    let own = sim.own(A);
    assert_eq!(flock(&mut sim, Z).keeps, Some(Faith::WiderSky));
    assert!(own.faith.abroad >= 40 && own.faith.letters.0 > 1.5, "{:?}", own.faith);
    assert_eq!(sim.own(Z).faith.letters, (0.0, 0.0));
    assert!(sim.faith_feeling(A, Z) == 10.0 && sim.faith_feeling(Z, A) == 10.0);
    assert_eq!(sim.civs[0].life.deeds[Deed::ASongEverywhere.index()], 1);
}

#[test]
fn differing_faith_is_a_choice() {
    let mut sim = duel();
    for (civ, faith) in [(A, Faith::KeptFlame), (Z, Faith::LongRiver)] {
        pious(&mut sim, civ);
        sim.command(civ, &found(faith, T)).unwrap();
    }
    run(&mut sim, 10);
    assert_eq!(sim.faith_feeling(A, Z), 0.0, "nobody minds");
    flock(&mut sim, A).shares[Faith::LongRiver.index()] = 0.3;
    run(&mut sim, 1);
    assert_eq!(sim.faith_mood(0), 2.0, "two choirs are better than one");
    let zeal = Command::SetFaithStance {
        stance: FaithStance::Fervour,
    };
    sim.command(A, &zeal).unwrap();
    let mood = sim.faith_mood(0);
    assert!((-4.0..0.0).contains(&mood), "{mood}");
    assert_eq!(sim.faith_feeling(Z, A), -10.0);
    assert_eq!(sim.faith_feeling(A, Z), 0.0, "the tolerant are not held to blame");
}

#[test]
fn a_faith_outlives_its_founder_but_not_its_last_follower() {
    let mut sim = duel();
    pious(&mut sim, A);
    sim.command(A, &found(Faith::ManyDoors, T)).unwrap();
    run(&mut sim, 6);
    let cradle = hall(&sim, A);
    flock(&mut sim, Z).shares[Faith::ManyDoors.index()] = 0.8;
    run(&mut sim, 6);
    sim.take_town(cradle, Some(Z));
    assert!(sim.civs[0].fallen);
    run(&mut sim, 6);
    let view = sim.own(Z).faith;
    assert_eq!(
        view.creeds[0].keeper,
        Some(Z),
        "whoever holds the cradle keeps the faith"
    );
    assert_eq!(view.ours, Some(Faith::ManyDoors));
    for f in sim.faiths.flocks.values_mut() {
        *f = Flock::default();
    }
    run(&mut sim, 6);
    assert!(sim.faiths.creeds.is_empty(), "somebody may find the key");
    pious(&mut sim, Z);
    sim.command(Z, &found(Faith::ManyDoors, T)).unwrap();
}

#[test]
fn pilgrims_find_their_own_way() {
    let mut sim = duel();
    teach_all(&mut sim, 0);
    pious(&mut sim, A);
    let temple = raise(&mut sim, A, B::Temple);
    sim.civs[0].pop = 60;
    sim.command(A, &found(Faith::LongRiver, T)).unwrap();
    run(&mut sim, 6);
    let train = Command::Train {
        building: temple,
        unit: UnitKind::Pilgrim,
    };
    for _ in 0..PILGRIMS_PER_TEMPLE {
        sim.command(A, &train).unwrap();
    }
    assert_eq!(sim.command(A, &train), Err(Er::LimitReached));
    let town = hall(&sim, Z);
    note(&mut sim, 0, town);
    let before = flock(&mut sim, Z).shares[Faith::LongRiver.index()];
    let mut home = false;
    for _ in 0..400 {
        run(&mut sim, 1);
        home |= sim
            .drain_events()
            .iter()
            .any(|e| matches!(e, SimEvent::Notice(_, n) if english(&n.text).contains("pilgrims have been to")));
        if home {
            break;
        }
    }
    assert!(home, "they got there");
    assert!(flock(&mut sim, Z).shares[Faith::LongRiver.index()] > before + 0.03);
    assert!(flock(&mut sim, Z).visited > 0);
}

#[test]
fn pilgrims_without_a_destination_go_home() {
    let mut sim = duel();
    let home = sim.capital(A).unwrap().center();
    let id = army(&mut sim, A, UnitKind::Pilgrim, 1, Pos::new(home.x, home.y + 4.0))[0];
    // At war there is nobody to visit.
    sim.pact_mut(A, Z).relation = Relation::War;
    run(&mut sim, 30);
    assert!(sim.units.get(id.0).is_some(), "they wait for a ship");
    let pop = sim.civs[0].pop;
    run(&mut sim, 40);
    assert!(sim.units.get(id.0).is_none() && sim.civs[0].pop > pop);
}

#[test]
fn agents_need_a_tavern_an_age_and_a_target() {
    let mut sim = duel();
    assert!(matches!(sim.command(A, &Command::HireAgent), Err(Er::NeedsAge(_))));
    let mut sim = shady();
    let town = hall(&sim, Z);
    sim.command(A, &Command::HireAgent).unwrap();
    let id = sim.civs[0].life.cloak.agents[0].id;
    assert_eq!(sim.command(A, &send(id, town, Mission::Borrow)), Err(Er::AgentBusy));
    run(&mut sim, AGENT_SECS + 1);
    let view = sim.own(A).agents;
    assert_eq!(view.agents[0].state, AgentState::Home);
    let t = &view.targets[0];
    assert_eq!((t.town, t.odds.len()), (town, Mission::COUNT - 1));
    assert!(
        t.odds.iter().all(|o| o[0] < o[1] && o[1] <= o[2]),
        "practice helps: {t:?}"
    );

    sim.civs[0].life.cloak.seen.clear();
    // Not even an agent finds a town nobody has ever seen.
    if !sim.can_see(A, sim.capital(Z).unwrap()) {
        assert_eq!(sim.command(A, &send(id, town, Mission::Borrow)), Err(Er::UnseenTown));
    }
    assert_eq!(sim.command(A, &send(id, town, Mission::Guard)), Err(Er::NotYours));
    assert_eq!(sim.command(Z, &send(id, town, Mission::Guard)), Err(Er::Gone));
    let own = hall(&sim, A);
    sim.command(A, &send(id, own, Mission::Guard)).unwrap();
    assert_eq!(sim.own(A).agents.agents[0].state, AgentState::Settled);
}

#[test]
fn some_doors_stay_shut() {
    let mut sim = shady();
    let id = hire(&mut sim, A);
    let town = hall(&sim, Z);
    let purse = send(id, town, Mission::Purse);
    let watch = send(id, town, Mission::Watch);
    let now = sim.tick;

    sim.civs[1].protected_until = now + 1000;
    assert_eq!(sim.command(A, &watch), Err(Er::Protected));
    sim.civs[1].protected_until = 0;
    sim.set_controller(Z, Controller::Steward);
    assert_eq!(sim.command(A, &watch), Err(Er::RulerAway));
    sim.set_controller(Z, Controller::Human);
    sim.pact_mut(A, Z).relation = Relation::Allied;
    assert_eq!(sim.command(A, &watch), Err(Er::Allies));
    sim.pact_mut(A, Z).relation = Relation::NonAggression;
    assert_eq!(sim.command(A, &purse), Err(Er::PactInForce));
    sim.pact_mut(A, Z).relation = Relation::Neutral;
    sim.civs[0].protected_until = now + 1000;
    assert_eq!(sim.command(A, &purse), Err(Er::Sheltered));
    sim.civs[0].protected_until = 0;

    sim.command(A, &purse).unwrap();
    // There is a truce before they get there.
    sim.pact_mut(A, Z).truce_until = now + 100_000;
    let gold = sim.civs[1].has(Resource::Gold);
    run(&mut sim, 130);
    assert!(sim.civs[1].has(Resource::Gold) > gold * 0.95);
    assert_eq!(sim.civs[0].life.cloak.agents[0].post, Post::Home, "home, empty-handed");
    assert!(matches!(sim.command(A, &purse), Err(Er::OnGuard(_))));

    // An agent who is out when the ruler leaves comes home.
    sim.command(A, &watch).unwrap();
    sim.set_controller(A, Controller::Steward);
    run(&mut sim, 1);
    assert!(matches!(sim.civs[0].life.cloak.agents[0].post, Post::Returning(_)));
}

#[test]
fn harm_is_small_and_never_goes_unnoticed() {
    let mut sim = shady();
    let id = hire(&mut sim, A);
    raise(&mut sim, Z, B::Sawmill);
    let peace = |s: &Sim| s.civs[1].life.cloak.peace_until > s.tick;
    let told = |sim: &mut Sim| {
        let hit = |e: &SimEvent| matches!(e, SimEvent::Notice(Audience::Civ(Z), n) if n.kind == NoticeKind::Warning);
        assert!(sim.drain_events().iter().any(hit), "the victim is told");
    };
    until(&mut sim, id, Mission::Purse, peace);
    let lost = 2000.0 - sim.civs[1].has(Resource::Gold);
    assert!(lost > 0.0 && lost < 160.0, "{lost}");
    told(&mut sim);

    until(&mut sim, id, Mission::Unrest, peace);
    assert!(sim.civs[1].temp(TempKind::Rumours).is_some());
    told(&mut sim);

    until(&mut sim, id, Mission::Sabotage, peace);
    assert!(sim.civs[1].temp(TempKind::LooseCogs).is_some());
    let shop = sim.buildings.iter().find(|b| b.kind == B::Sawmill).unwrap();
    assert!((0.3..0.7).contains(&shop.hp), "it can be mended: {}", shop.hp);
    told(&mut sim);
    assert!(sim.civs[0].life.cloak.done >= 3 && sim.own(A).agents.agents[0].level >= 2);
}

#[test]
fn ideas_are_copied_not_taken() {
    let mut sim = shady();
    let id = hire(&mut sim, A);
    let t = Tech::Medicine;
    sim.civs[0].tech_mask &= !(1 << t.index());
    sim.civs[0].researching = Some(t);
    sim.civs[0].tech_points[t.index()] = 0.0;
    let known = sim.civs[1].tech_mask;
    until(&mut sim, id, Mission::Borrow, |s| {
        s.civs[0].tech_points[t.index()] > 60.0
    });
    assert!(sim.civs[0].tech_points[t.index()] < t.def().cost);
    assert_eq!(sim.civs[1].tech_mask, known);
}

#[test]
fn a_window_with_a_view() {
    let mut sim = shady();
    let id = hire(&mut sim, A);
    let there = sim.capital(Z).unwrap();
    until(&mut sim, id, Mission::Watch, |s| {
        matches!(s.civs[0].life.cloak.agents[0].post, Post::Settled(..))
    });
    run(&mut sim, 1);
    assert!(sim.can_see(A, there));
    sim.command(A, &Command::RecallAgent { agent: id }).unwrap();
    assert!(matches!(sim.civs[0].life.cloak.agents[0].post, Post::Returning(_)));
}

#[test]
fn a_guard_makes_it_harder_and_a_cell_has_a_door() {
    let mut sim = shady();
    let id = hire(&mut sim, A);
    let odds = |sim: &Sim| sim.own(A).agents.targets[0].clone();
    lookout(&mut sim, A, Z);
    let before = odds(&sim);
    let guard = hire(&mut sim, Z);
    let town = hall(&sim, Z);
    sim.command(Z, &send(guard, town, Mission::Guard)).unwrap();
    let after = odds(&sim);
    assert_eq!(before.odds[1][0] - after.odds[1][0], 25);
    assert!(after.risk[1][0] > before.risk[1][0]);

    let captive = |s: &Sim| matches!(s.civs[0].life.cloak.agents[0].post, Post::Captive { .. });
    until(&mut sim, id, Mission::Purse, captive);
    assert!(sim.opinion(Z, A) < -10.0, "they know who it was");
    let held = sim.own(Z).agents.captives;
    assert_eq!((held.len(), held[0].from, held[0].agent), (1, A, id));
    let ransom = held[0].ransom as f32;
    fill(&mut sim, 0);
    let (mine, theirs) = (sim.civs[0].has(Resource::Gold), sim.civs[1].has(Resource::Gold));
    sim.command(A, &Command::RansomAgent { agent: id }).unwrap();
    assert!((mine - sim.civs[0].has(Resource::Gold) - ransom).abs() < 0.01);
    assert!((sim.civs[1].has(Resource::Gold) - theirs - ransom).abs() < 0.01);
    assert_eq!(sim.command(A, &Command::RansomAgent { agent: id }), Err(Er::NotNow));

    until(&mut sim, id, Mission::Purse, captive);
    assert_eq!(sim.command(A, &Command::FreeCaptive { agent: id }), Err(Er::Gone));
    let warmth = sim.opinion(A, Z);
    sim.command(Z, &Command::FreeCaptive { agent: id }).unwrap();
    assert!(sim.opinion(A, Z) > warmth + 10.0);

    // Nobody is held for ever, and a fallen realm holds nobody.
    until(&mut sim, id, Mission::Purse, captive);
    sim.fall(Z);
    run(&mut sim, 30);
    assert_eq!(sim.civs[0].life.cloak.agents[0].post, Post::Home);
}

#[test]
fn beliefs_and_secrets_survive_a_save() {
    let mut sim = shady();
    pious(&mut sim, A);
    sim.command(A, &found(Faith::PatientStone, T)).unwrap();
    let id = hire(&mut sim, A);
    let town = hall(&sim, Z);
    sim.command(A, &send(id, town, Mission::Watch)).unwrap();
    run(&mut sim, 5);
    let mut again = Sim::load(&sim.save()).unwrap();
    assert_eq!(
        (again.own(A).faith, again.own(A).agents),
        (sim.own(A).faith, sim.own(A).agents)
    );
    run(&mut again, 60);
    run(&mut sim, 60);
    assert!(again.save() == sim.save(), "and go on the same way");
}

#[test]
fn a_captured_cradle_founds_no_second_faith() {
    let mut sim = duel();
    pious(&mut sim, Z);
    sim.command(Z, &found(Faith::KeptFlame, T)).unwrap();
    let cradle = hall(&sim, Z);
    let shrine = |b: &Building| b.owner == A && b.kind == B::Shrine;
    sim.take_town(cradle, Some(A));
    // The founders are gone, but not those who keep the faith.
    sim.faiths.flocks.get_mut(&cradle.0).unwrap().keeps = Some(Faith::KeptFlame);
    sim.civs[0].culture = 1000.0;
    run(&mut sim, 2);
    assert!(sim.buildings.iter().any(shrine), "a shrine came with the town");
    assert_eq!(sim.command(A, &found(Faith::LongRiver, T)), Err(Er::CradleTaken));
    assert_eq!(sim.own(A).faith.refusal, Some(Er::CradleTaken));
    let gold = sim.civs[0].has(Resource::Gold);
    assert!(gold > 1000.0, "and it cost nothing to ask");

    raise(&mut sim, A, B::Shrine);
    run(&mut sim, 1);
    sim.command(A, &found(Faith::LongRiver, T)).unwrap();
    let new = sim.faiths.creed(Faith::LongRiver).unwrap().cradle;
    assert!(new != cradle);
    run(&mut sim, 400);
    assert_eq!(sim.faiths.kept_in(new), Some(Faith::LongRiver), "it lives on");
}

#[test]
fn pilgrims_get_past_a_crowded_square() {
    let mut sim = duel();
    let town = hall(&sim, Z);
    let at = sim.buildings.get(town.0).unwrap().at;
    // A market and a temple flush with the front of the hall, whatever grew there before.
    for (kind, dx) in [(B::Market, -2i32), (B::Temple, 1)] {
        let p = TilePos::new((i32::from(at.x) + dx) as u16, at.y + 3);
        let id = sim.place(Z, kind, p);
        sim.finish(id, true);
    }
    note(&mut sim, 0, town);
    let home = sim.capital(A).unwrap().center();
    army(&mut sim, A, UnitKind::Pilgrim, 1, Pos::new(home.x, home.y + 4.0));
    let mut came = false;
    for _ in 0..200 {
        run(&mut sim, 1);
        came |= sim.faiths.flocks.get(&town.0).is_some_and(|f| f.visited > 0);
    }
    assert!(came, "they are let in at the side door");
}

#[test]
fn keeping_watch_counts_once_it_has_lasted() {
    let mut sim = shady();
    let id = hire(&mut sim, A);
    until(&mut sim, id, Mission::Watch, |s| {
        matches!(s.civs[0].life.cloak.agents[0].post, Post::Settled(..))
    });
    let done = |s: &Sim| s.civs[0].life.cloak.done;
    assert_eq!(done(&sim), 0, "a room is no achievement");
    // Most stays survive the first look over the shoulder.
    let mut stayed = 0;
    for _ in 0..10 {
        let before = done(&sim);
        until(&mut sim, id, Mission::Watch, |s| {
            matches!(s.civs[0].life.cloak.agents[0].post, Post::Settled(..))
        });
        run(&mut sim, 600);
        assert!(done(&sim) - before <= 1, "once for each stay");
        stayed += done(&sim) - before;
    }
    assert!(stayed > 4, "{stayed}");
}

#[test]
fn odds_tell_nothing_that_nobody_has_seen() {
    let mut sim = shady();
    hire(&mut sim, A);
    let there = sim.capital(Z).unwrap();
    let town = hall(&sim, Z);
    assert!(!sim.can_see(A, there));
    let view = |s: &Sim| s.own(A).agents.targets[0].clone();
    let before = view(&sim);
    assert!(!before.fresh);

    let guard = hire(&mut sim, Z);
    sim.command(Z, &send(guard, town, Mission::Guard)).unwrap();
    raise(&mut sim, Z, B::Watchtower);
    sim.civs[1].happiness = 20.0;
    sim.civs[1].life.cloak.peace_until = sim.tick + 1000;
    let name = "Elsewhere".to_string();
    sim.command(Z, &Command::RenameTown { town, name }).unwrap();
    run(&mut sim, 6);
    assert_eq!(view(&sim), before, "all of that happened in the fog");

    let scout = lookout(&mut sim, A, Z);
    let seen = view(&sim);
    assert!(
        seen.fresh && seen.name == "Elsewhere" && seen.factors.len() >= 3 && seen.wait > 0,
        "{seen:?}"
    );
    sim.units.remove(scout.0);
    run(&mut sim, 6);
    let later = view(&sim);
    assert!(!later.fresh && later.name == "Elsewhere" && later.wait == 0);
    assert!(later.factors.len() < seen.factors.len(), "towers stay, moods do not");

    sim.remove_building(town);
    run(&mut sim, 6);
    assert_eq!(view(&sim), later, "nor does anyone hear that the hall is gone");
}

/// Three more realms who know Z, with an agent each. Returns their ids.
fn schemers(sim: &mut Sim) -> Vec<CivId> {
    let town = hall(sim, Z);
    (0..3)
        .map(|i| {
            let spec = CivSpec {
                name: format!("Friend {i}"),
                culture: Culture::Starfall,
                controller: Controller::Human,
            };
            let id = sim.spawn_civ(spec).expect("room");
            let c = usize::from(id.0);
            sim.civs[c].next_dilemma = u64::MAX;
            sim.introduce(id, Z);
            teach_all(sim, c);
            fill(sim, c);
            sim.civs[c].pop = 80;
            raise(sim, id, B::Tavern);
            note(sim, c, town);
            run(sim, 1);
            hire(sim, id);
            id
        })
        .collect()
}

#[test]
fn an_empty_purse_buys_no_peace() {
    let mut sim = shady();
    let id = hire(&mut sim, A);
    sim.civs[0].life.cloak.agents[0].done = 99;
    let town = hall(&sim, Z);
    for _ in 0..12 {
        sim.civs[0].life.cloak.grudges.clear();
        sim.civs[0].life.cloak.agents[0].post = Post::Home;
        sim.command(A, &send(id, town, Mission::Purse)).unwrap();
        for _ in 0..120 {
            sim.civs[1].stock[Resource::Gold.index()] = 5.0;
            run(&mut sim, 1);
        }
        assert_eq!(sim.civs[1].life.cloak.peace_until, 0);
    }
    let empty = |e: &SimEvent| matches!(e, SimEvent::Notice(Audience::Civ(Z), n) if english(&n.text).contains("0 gold is missing"));
    assert!(!sim.drain_events().iter().any(empty));
}

/// Friends who rob a realm all day by appointment, and pay it back, do not keep its enemy out. Nor is it ever harmed
/// twice in one spell of peace.
#[test]
fn friends_cannot_use_up_the_turn_of_an_enemy() {
    for relation in [Relation::War, Relation::Neutral] {
        shielded(relation);
    }
}

fn shielded(relation: Relation) {
    let mut sim = shady();
    let foe = hire(&mut sim, A);
    let friends = schemers(&mut sim);
    raise(&mut sim, Z, B::Sawmill);
    let town = hall(&sim, Z);
    sim.pact_mut(A, Z).relation = relation;
    let peace = u64::from(AGENT_PEACE_SECS * TICKS_PER_SECOND);
    let mut hits: Vec<(u64, u16)> = Vec::new();
    for _ in 0..90 * 60 {
        for c in 0..sim.civs.len() {
            // Everyone is good at this, well off, and never in a cell for long.
            fill(&mut sim, c);
            sim.civs[c].happiness = 55.0;
            for a in &mut sim.civs[c].life.cloak.agents {
                a.done = 99;
                if matches!(a.post, Post::Captive { .. }) {
                    a.post = Post::Home;
                }
            }
        }
        for f in &friends {
            let agent = sim.civs[usize::from(f.0)].life.cloak.agents[0].id;
            let _ = sim.command(*f, &send(agent, town, Mission::Purse));
            let gift = Command::SendGift {
                to: Z,
                resource: Resource::Gold,
                amount: 5,
            };
            let _ = sim.command(*f, &gift);
        }
        let _ = sim.command(A, &send(foe, town, Mission::Sabotage));
        run(&mut sim, 1);
        for (who, when) in &sim.civs[1].life.cloak.harmed_by {
            if !hits.contains(&(*when, *who)) {
                hits.push((*when, *who));
            }
        }
        sim.drain_events();
    }
    hits.sort();
    assert!(
        hits.windows(2).all(|w| w[1].0 - w[0].0 >= peace),
        "never more often than that: {hits:?}"
    );
    let by_foe = hits.iter().filter(|h| h.1 == A.0).count();
    let by_friends = hits.len() - by_foe;
    assert!(
        by_foe >= 4 && by_foe >= by_friends,
        "{by_foe} against {by_friends}: {hits:?}"
    );
}

#[test]
fn whoever_comes_during_the_peace_waits_for_its_end() {
    let mut sim = shady();
    let id = hire(&mut sim, A);
    sim.civs[0].life.cloak.agents[0].done = 99;
    let town = hall(&sim, Z);
    let end = sim.tick + 2000;
    sim.civs[1].life.cloak.peace_until = end;
    sim.command(A, &send(id, town, Mission::Purse)).unwrap();
    run(&mut sim, 150);
    assert_eq!(sim.own(A).agents.agents[0].state, AgentState::Waiting);
    assert_eq!(sim.civs[1].life.cloak.peace_until, end, "nothing has happened yet");
    run(&mut sim, 52);
    assert_ne!(sim.own(A).agents.agents[0].state, AgentState::Waiting);

    // They can be called home at any time, and leave by themselves when their own ruler does.
    let waiting = Post::Waiting(
        crate::agents::Errand {
            mission: Mission::Purse,
            town,
            owner: Z,
            credited: false,
        },
        sim.tick,
    );
    sim.civs[1].life.cloak.peace_until = sim.tick + 5000;
    sim.civs[0].life.cloak.agents[0].post = waiting;
    sim.command(A, &Command::RecallAgent { agent: id }).unwrap();
    sim.civs[0].life.cloak.agents[0].post = waiting;
    sim.set_controller(A, Controller::Steward);
    run(&mut sim, 1);
    assert!(matches!(sim.civs[0].life.cloak.agents[0].post, Post::Returning(_)));
}
