use super::*;
use hm_words::english;

const A: CivId = CivId(0);
const Z: CivId = CivId(1);

/// Two human realms with full stores and enough people, and heroes about.
fn road() -> Sim {
    let mut sim = Sim::new(SimConfig {
        seed: 11,
        width: 160,
        height: 160,
        ai_civs: 0,
        raiders: false,
        protection_ticks: 0,
        ..Default::default()
    });
    for (name, culture) in [("Ash", Culture::Aldermoor), ("Zinc", Culture::Ironhold)] {
        sim.spawn_civ(CivSpec {
            name: name.into(),
            culture,
            controller: Controller::Human,
        })
        .expect("room for two");
    }
    sim.introduce(A, Z);
    for civ in &mut sim.civs {
        civ.stock = [2000.0; Resource::COUNT];
        civ.next_dilemma = u64::MAX;
    }
    // The register of people is opened within the first second.
    run(&mut sim, 1);
    sim
}

fn run(sim: &mut Sim, secs: u64) {
    for _ in 0..secs * SECOND {
        sim.step();
    }
}

/// Takes somebody into service.
fn hero(sim: &mut Sim, civ: CivId, calling: Calling) -> PersonId {
    let c = usize::from(civ.0);
    let p = sim.folk_stranger(c).expect("a stranger");
    let id = p.id;
    sim.heroes.bands[c].asking = Some(Asking {
        id,
        stranger: Some(p),
        calling,
        line: 0,
        until: u64::MAX,
    });
    let age = sim.civs[c].age;
    sim.civs[c].age = Age::Reason;
    sim.command(civ, &Command::HireHero).unwrap();
    sim.civs[c].age = age;
    PersonId(id)
}

/// A place that both realms know of and can walk to.
fn place(sim: &mut Sim) -> Site {
    let home = sim.capital(A).unwrap();
    let s = (sim.heroes.sites.iter())
        .filter(|s| sim.foot_joined(home, s.at))
        .min_by(|a, b| {
            let d = |s: &Site| s.at.center().dist(home.center());
            d(a).total_cmp(&d(b))
        })
        .expect("somewhere to go")
        .clone();
    for c in 0..2 {
        sim.learn_of(c, s.clone(), false);
    }
    s
}

fn go(site: &Site, heroes: &[PersonId], open: bool) -> Command {
    Command::SendExpedition {
        quest: site.quest,
        site: Some(site.id),
        heroes: heroes.to_vec(),
        kit: vec![Kit::Remedies],
        open,
    }
}

fn befriend(sim: &mut Sim) {
    sim.command(
        A,
        &Command::Propose {
            to: Z,
            deal: Deal::Alliance,
        },
    )
    .unwrap();
    let offer = sim.own(Z).offers[0].id;
    sim.command(Z, &Command::Respond { offer, accept: true }).unwrap();
}

/// Runs until the trip asks something, or is over.
fn until_asked(sim: &mut Sim) -> bool {
    for _ in 0..600 {
        match sim.heroes.trips.first() {
            None => return false,
            Some(t) if t.stage == TripStage::Deciding => return true,
            _ => run(sim, 1),
        }
    }
    panic!("nobody ever got there");
}

#[test]
fn every_realm_has_somewhere_to_go() {
    let sim = road();
    assert!(sim.heroes.sites.len() >= 4);
    for s in &sim.heroes.sites {
        assert!(sim.tile(s.at).owner.is_none() && (1..=3).contains(&s.depth));
    }
}

#[test]
fn somebody_asks_sooner_or_later_and_is_taken_in() {
    let mut sim = road();
    run(&mut sim, 9 * 60);
    let view = sim.heroes_for(A);
    let a = view.asking.expect("somebody at the door");
    assert!(!english(&a.story).contains('{') && !a.name.is_empty() && a.fee > 0);
    let gold = sim.civs[0].has(Resource::Gold);
    sim.command(A, &Command::HireHero).unwrap();
    assert_eq!(sim.civs[0].has(Resource::Gold), gold - a.fee as f32);
    let view = sim.heroes_for(A);
    assert_eq!((view.heroes.len(), view.asking.is_none()), (1, true));
    assert_eq!(view.heroes[0].name, a.name);
    assert_eq!(sim.command(A, &Command::HireHero), Err(Er::Gone));
}

#[test]
fn an_expedition_goes_out_and_comes_home() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Ranger);
    let s = place(&mut sim);
    let gold = sim.civs[0].has(Resource::Gold);
    sim.command(A, &go(&s, &[h], false)).unwrap();
    assert!(sim.civs[0].has(Resource::Gold) < gold);
    // Nobody can be in two places.
    assert_eq!(sim.command(A, &go(&s, &[h], false)), Err(Er::HeroBusy));
    assert_eq!(sim.command(A, &Command::RetireHero { hero: h }), Err(Er::HeroBusy));
    let mut asked = 0;
    while until_asked(&mut sim) {
        let view = sim.heroes_for(A);
        let t = &view.trips[0];
        assert_eq!(t.odds.len(), 3);
        assert_eq!(t.odds[2].chance, 100, "the careful way is safe");
        assert!(t.odds.iter().flat_map(|o| &o.why).all(|w| !english(w).contains('{')));
        assert!((5..=95).contains(&t.odds[0].chance));
        let (trip, step) = (t.id, t.step);
        // Answers to a question that is no longer asked count for nothing.
        let late = Command::DecideExpedition {
            trip,
            step: step + 1,
            choice: 0,
        };
        assert_eq!(sim.command(A, &late), Err(Er::NotNow));
        sim.command(A, &Command::DecideExpedition { trip, step, choice: 2 })
            .unwrap();
        asked += 1;
        run(&mut sim, 1);
    }
    assert_eq!(asked, 3, "a camp and two scenes");
    let view = sim.heroes_for(A);
    assert_eq!((view.done, view.past.len()), (1, 1));
    assert_eq!(view.heroes[0].post, HeroPost::Home);
    assert!(view.heroes[0].xp >= 24);
    assert!(sim.site(s.id).is_none_or(|s| s.spent.is_some()));
    assert!(sim.command(A, &go(&s, &[h], false)).is_err(), "it is empty now");
}

#[test]
fn a_party_gets_by_when_nobody_answers() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Scholar);
    let s = place(&mut sim);
    sim.command(A, &go(&s, &[h], false)).unwrap();
    sim.set_controller(A, Controller::Human);
    run(&mut sim, 16 * 60);
    let view = sim.heroes_for(A);
    assert!(view.trips.is_empty());
    assert_eq!(view.done, 1);
    assert!(view.past[0].pages.iter().all(|p| p.choice == 2));
    assert_eq!(view.heroes[0].hurt_until, 0);
}

#[test]
fn a_recalled_party_turns_round() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Captain);
    let s = place(&mut sim);
    sim.command(A, &go(&s, &[h], false)).unwrap();
    run(&mut sim, 4);
    let trip = sim.heroes.trips[0].id;
    assert_eq!(sim.command(Z, &Command::RecallExpedition { trip }), Err(Er::NotYours));
    sim.command(A, &Command::RecallExpedition { trip }).unwrap();
    run(&mut sim, 8);
    assert!(sim.heroes.trips.is_empty());
    let view = sim.heroes_for(A);
    assert_eq!((view.done, view.heroes[0].post), (0, HeroPost::Home));
}

#[test]
fn friends_can_come_along_and_strangers_know_nothing_of_it() {
    let mut sim = road();
    let a = hero(&mut sim, A, Calling::Ranger);
    let z = hero(&mut sim, Z, Calling::Healer);
    let s = place(&mut sim);
    sim.command(A, &go(&s, &[a], true)).unwrap();
    // Nobody to wait for.
    assert_eq!(sim.heroes.trips[0].stage, TripStage::Walking);
    let trip = sim.heroes.trips[0].id;
    let join = |trip| Command::JoinExpedition { trip, heroes: vec![z] };
    assert_eq!(sim.command(Z, &join(trip)), Err(Er::NotYours));
    let other = sim.heroes_for(Z);
    assert!(other.trips.is_empty() && other.invites.is_empty());
    sim.command(A, &Command::RecallExpedition { trip }).unwrap();
    run(&mut sim, 5);

    befriend(&mut sim);
    sim.command(A, &go(&s, &[a], true)).unwrap();
    assert_eq!(sim.heroes.trips[0].stage, TripStage::Gathering);
    let trip = sim.heroes.trips[0].id;
    assert_eq!(sim.heroes_for(Z).invites.len(), 1);
    sim.command(Z, &join(trip)).unwrap();
    assert!(until_asked(&mut sim));
    let (ours, theirs) = (sim.heroes_for(A), sim.heroes_for(Z));
    assert_eq!((ours.trips[0].party.len(), theirs.trips.len()), (2, 1));
    // Friends give advice, and whoever set out decides.
    let step = ours.trips[0].step;
    sim.command(Z, &Command::DecideExpedition { trip, step, choice: 0 })
        .unwrap();
    assert_eq!(sim.heroes_for(A).trips[0].advice, Some(0));
    assert_eq!(sim.heroes.trips[0].stage, TripStage::Deciding);
    while until_asked(&mut sim) {
        let step = sim.heroes.trips[0].step;
        sim.command(A, &Command::DecideExpedition { trip, step, choice: 2 })
            .unwrap();
        run(&mut sim, 1);
    }
    for civ in [A, Z] {
        let view = sim.heroes_for(civ);
        assert_eq!(view.done, 1);
        assert_eq!(view.heroes[0].post, HeroPost::Home);
    }
}

#[test]
fn a_realm_that_falls_leaves_its_friends_to_go_on() {
    let mut sim = road();
    let a = hero(&mut sim, A, Calling::Ranger);
    let z = hero(&mut sim, Z, Calling::Healer);
    let s = place(&mut sim);
    befriend(&mut sim);
    sim.command(A, &go(&s, &[a], true)).unwrap();
    let trip = sim.heroes.trips[0].id;
    sim.command(Z, &Command::JoinExpedition { trip, heroes: vec![z] })
        .unwrap();
    sim.heroes.relics[0] = Lies::Bagged(A, trip);
    sim.heroes_fall(A);
    assert_eq!((sim.heroes.trips[0].civ, sim.heroes.trips[0].party.len()), (Z, 1));
    assert_eq!(sim.heroes.relics[0], Lies::Hidden);
    sim.heroes_fall(Z);
    assert!(sim.heroes.trips.is_empty());
}

#[test]
fn relics_work_only_where_they_are_shown() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Captain);
    let hall = sim.buildings.iter().find(|b| b.owner == A && b.is_town()).unwrap().id;
    let relic = Relic::ALL[0];
    let show = Command::ShowRelic { relic, building: hall };
    assert!(sim.command(A, &show).is_err(), "it is not theirs");
    sim.heroes.relics[0] = Lies::Stored(A);
    let before = sim.hero_mods(0).len();
    sim.command(A, &show).unwrap();
    assert_eq!(sim.hero_mods(0).len(), before + relic.def().shown.len());
    sim.shelf_lost(A, hall);
    assert_eq!(sim.hero_mods(0).len(), before);

    sim.heroes.relics[0] = Lies::Stored(A);
    sim.command(A, &Command::CarryRelic { relic, hero: Some(h) }).unwrap();
    assert_eq!(sim.heroes_for(A).heroes[0].gear[relic.def().slot.index()], Some(relic));
    sim.command(A, &Command::CarryRelic { relic, hero: None }).unwrap();
    sim.command(A, &Command::GiveRelic { relic, to: Z }).unwrap();
    assert_eq!(sim.heroes.relics[0], Lies::Stored(Z));
    assert!(sim.heroes_for(A).relics.is_empty());
}

#[test]
fn relics_can_be_sold() {
    let mut sim = road();
    sim.heroes.relics[0] = Lies::Stored(A);
    let deal = Deal::Relic {
        relic: Relic::ALL[0],
        gold: 150,
    };
    assert!(
        sim.command(
            Z,
            &Command::Propose {
                to: A,
                deal: deal.clone()
            }
        )
        .is_err()
    );
    let gold = [sim.civs[0].has(Resource::Gold), sim.civs[1].has(Resource::Gold)];
    sim.command(A, &Command::Propose { to: Z, deal }).unwrap();
    let offer = sim.own(Z).offers[0].id;
    sim.command(Z, &Command::Respond { offer, accept: true }).unwrap();
    assert_eq!(sim.heroes.relics[0], Lies::Stored(Z));
    assert_eq!(sim.civs[0].has(Resource::Gold), gold[0] + 150.0);
    assert_eq!(sim.civs[1].has(Resource::Gold), gold[1] - 150.0);
}

#[test]
fn a_captain_helps_a_squad_only_while_leading_it() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Captain);
    let at = sim.open_spot(Some(A), sim.capital(A).unwrap().center()).unwrap();
    let u = sim.add_unit(UnitKind::Militia, Some(A), at);
    let foe = sim.add_unit(UnitKind::Militia, Some(Z), at);
    let lead = |unit| Command::LeadSquad { hero: h, unit };
    assert_eq!(sim.command(A, &lead(Some(foe))), Err(Er::NotYours));
    sim.command(A, &lead(Some(u))).unwrap();
    assert!(sim.heroes.attack(u) > 0.0 && sim.heroes.hp(u) > 0.0);
    sim.command(A, &lead(None)).unwrap();
    assert_eq!(sim.heroes.attack(u), 0.0);
    sim.command(A, &lead(Some(u))).unwrap();
    // The squad is lost. Its leader is hurt or worse, and not a leader any more.
    sim.kill_unit(u, Some(Z));
    assert_eq!(sim.heroes.attack(u), 0.0);
    let left = &sim.heroes.bands[0].heroes;
    assert!(left.is_empty() || left[0].hurt(sim.tick) && left[0].post == Post::Home);
}

#[test]
fn levels_offer_one_of_two_things() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Rogue);
    let learn = Command::LearnKnack { hero: h, second: true };
    assert_eq!(sim.command(A, &learn), Err(Er::NotNow));
    sim.teach(0, h.0, HERO_LESSONS[0]);
    let offer = sim.heroes_for(A).heroes[0].offer.expect("a choice");
    sim.command(A, &learn).unwrap();
    assert_eq!(sim.heroes_for(A).heroes[0].knacks, vec![offer[1]]);
    assert_eq!(sim.command(A, &learn), Err(Er::NotNow));
}

#[test]
fn the_dead_have_a_grave_and_what_they_carried_is_lost() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Healer);
    sim.heroes.relics[2] = Lies::Carried(A, h.0);
    let name = sim.hero_name(0, h.0);
    sim.lose_hero(0, h.0, false);
    assert!(sim.heroes_for(A).heroes.is_empty());
    assert_eq!(sim.heroes.relics[2], Lies::Hidden);
    let told = |civ| {
        (sim.chronicle_for(civ).events.iter())
            .any(|e| e.kind == ChronicleKind::Heroes && english(&e.text).contains(&name))
    };
    assert!(told(A));
    assert!(!told(Z), "families grieve in private");
}

#[test]
fn the_first_fire_is_the_end_of_a_long_road() {
    let mut sim = road();
    let party: Vec<PersonId> = [Calling::Ranger, Calling::Healer, Calling::Scholar]
        .map(|k| hero(&mut sim, A, k))
        .to_vec();
    let go = Command::SendExpedition {
        quest: Quest::FirstFire,
        site: None,
        heroes: party.clone(),
        kit: vec![Kit::Lamps],
        open: false,
    };
    assert!(sim.command(A, &go).is_err(), "too early");
    sim.civs[0].age = FIRST_FIRE_AGE;
    assert_eq!(sim.command(A, &go), Err(Er::NotNow), "no map");
    sim.heroes.bands[0].pieces = MAP_PIECES;
    assert_eq!(sim.command(A, &go), Err(Er::NotNow), "too green");
    sim.teach(0, party[0].0, HERO_LESSONS[3]);
    sim.command(A, &go).unwrap();
    let before = sim.civs[0].life.prestige;
    while until_asked(&mut sim) {
        let t = &sim.heroes.trips[0];
        let (trip, step) = (t.id, t.step);
        sim.command(A, &Command::DecideExpedition { trip, step, choice: 2 })
            .unwrap();
        run(&mut sim, 1);
    }
    run(&mut sim, 5);
    assert!(sim.fire_seen(0));
    assert!(
        sim.own(A)
            .life
            .deeds
            .iter()
            .any(|d| d.deed == Deed::TheFirstHearth && d.holder == Some(A))
    );
    assert!(sim.civs[0].life.prestige > before);
    assert!(sim.command(A, &go).is_err(), "once is enough");
}

#[test]
fn heroes_keep_through_a_save() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Ranger);
    let s = place(&mut sim);
    sim.command(A, &go(&s, &[h], false)).unwrap();
    run(&mut sim, 5);
    let mut again = Sim::load(&sim.save()).expect("a sound save");
    assert_eq!(again.heroes_for(A), sim.heroes_for(A));
    run(&mut sim, 200);
    run(&mut again, 200);
    assert_eq!(again.save(), sim.save());
}

#[test]
fn computers_send_people_out() {
    let mut sim = Sim::new(SimConfig {
        seed: 5,
        width: 160,
        height: 160,
        ai_civs: 3,
        ..Default::default()
    });
    run(&mut sim, 40 * 60);
    let done: u32 = (0..3).map(|c| sim.expeditions_done(c)).sum();
    assert!(done >= 3, "only {done} in 40 minutes");
    let odd = (sim.heroes.bands.iter().flat_map(|b| &b.heroes)).any(|h| match h.post {
        Post::Away(t) => !sim.heroes.trips.iter().any(|x| x.id == t),
        _ => false,
    });
    assert!(!odd, "everybody away is with a party");
}

#[test]
fn every_scene_can_be_played_to_every_end() {
    let mut sim = road();
    let party: Vec<PersonId> = [Calling::Ranger, Calling::Healer, Calling::Rogue]
        .map(|k| hero(&mut sim, A, k))
        .to_vec();
    let s = place(&mut sim);
    for scene in Scene::ALL {
        for choice in 0..3 {
            for _ in 0..6 {
                sim.heroes.trips.clear();
                for h in &mut sim.heroes.bands[0].heroes {
                    (h.post, h.hurt) = (Post::Home, 0);
                }
                let here = Site {
                    spent: None,
                    ..s.clone()
                };
                sim.heroes.sites.retain(|x| x.id != s.id);
                sim.heroes.sites.push(here.clone());
                sim.learn_of(0, here.clone(), false);
                sim.command(A, &go(&here, &party[..1], false)).unwrap();
                sim.heroes.trips[0].scenes = vec![*scene];
                sim.heroes.trips[0].rival = Some(Z);
                sim.open_scene(0);
                let view = sim.heroes_for(A);
                assert_eq!(view.trips[0].odds.len(), 3);
                sim.play_out(0, choice);
                let page = &sim.heroes.trips[0].pages[0];
                assert!(
                    !english(&page.text).contains('{') && !english(&page.finds).contains('{'),
                    "{}",
                    page.text
                );
                sim.civs[0].stock = [500.0; Resource::COUNT];
            }
        }
    }
}

/// What a realm has been told since the last time.
fn told(sim: &mut Sim, civ: CivId) -> Vec<String> {
    (sim.drain_events().into_iter())
        .filter_map(|e| match e {
            SimEvent::Notice(Audience::Civ(c), n) if c == civ => Some(english(&n.text)),
            SimEvent::Notice(Audience::All, n) => Some(english(&n.text)),
            _ => None,
        })
        .collect()
}

fn answer(sim: &mut Sim, civ: CivId, choice: u8) -> Result<(), Er> {
    let (trip, step) = (sim.heroes.trips[0].id, sim.heroes.trips[0].step);
    sim.command(civ, &Command::DecideExpedition { trip, step, choice })
}

#[test]
fn advice_never_decides() {
    let mut sim = road();
    let a = hero(&mut sim, A, Calling::Captain);
    let z = hero(&mut sim, Z, Calling::Healer);
    let s = place(&mut sim);
    befriend(&mut sim);
    sim.command(A, &go(&s, &[a], true)).unwrap();
    let trip = sim.heroes.trips[0].id;
    sim.command(Z, &Command::JoinExpedition { trip, heroes: vec![z] })
        .unwrap();
    assert!(until_asked(&mut sim));
    answer(&mut sim, Z, 0).unwrap();
    assert_eq!(sim.heroes_for(A).trips[0].advice, Some(0));
    told(&mut sim, A);
    run(&mut sim, 151);
    let page = &sim.heroes.trips[0].pages[0];
    assert_eq!(page.choice, 2, "nobody answered, so they were careful");
    let text = english(&page.text);
    assert!(told(&mut sim, A).contains(&text), "the ruler hears how it went");
    // Those who have fallen out are not heard.
    assert!(until_asked(&mut sim));
    answer(&mut sim, Z, 1).unwrap();
    sim.pact_mut(A, Z).relation = Relation::Neutral;
    assert_eq!(sim.heroes_for(A).trips[0].advice, None);
    assert_eq!(answer(&mut sim, Z, 0), Err(Er::NotYours));
}

#[test]
fn every_way_worth_the_name_has_a_camp() {
    for seed in 100..106 {
        let mut sim = Sim::new(SimConfig {
            seed,
            width: 160,
            height: 160,
            ai_civs: 2,
            ..Default::default()
        });
        run(&mut sim, 1);
        let home = sim.capital(A).unwrap();
        for s in &sim.heroes.sites {
            let way = sim.stretches(A, home, s.at);
            let longest = (way.windows(2).map(|w| w[0].center().dist(w[1].center()))).fold(0.0, f32::max);
            assert!(longest <= 7.5, "a stretch of {longest} tiles");
            assert!(way.len() > 2 || way[0].center().dist(s.at.center()) <= 7.5);
        }
    }
}

#[test]
fn a_way_too_short_for_a_camp_skips_its_scene_and_nothing_else() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Ranger);
    let s = place(&mut sim);
    sim.command(A, &go(&s, &[h], false)).unwrap();
    let t = &mut sim.heroes.trips[0];
    let last = t.way.len() - 1;
    (t.way, t.leg) = (t.way[last - 1..].to_vec(), 0);
    t.walk.from = t.way[0];
    t.walk.to = t.way[1];
    let mut asked = 0;
    while until_asked(&mut sim) {
        let t = &sim.heroes.trips[0];
        // The window finds the page of a scene by the number of its step.
        assert_eq!((usize::from(t.step), t.scenes.len()), (t.pages.len(), 2));
        answer(&mut sim, A, 2).unwrap();
        assert_eq!(sim.heroes.trips[0].pages.len(), asked + 1);
        asked += 1;
        run(&mut sim, 1);
    }
    assert_eq!(asked, 2);
}

#[test]
fn the_way_back_is_as_fast_as_the_way_there() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Ranger);
    let s = place(&mut sim);
    sim.command(A, &go(&s, &[h], false)).unwrap();
    let speed = sim.heroes.trips[0].walk.speed;
    assert!((speed - 1.0).abs() > 0.05, "or this shows nothing");
    while until_asked(&mut sim) {
        answer(&mut sim, A, 2).unwrap();
        let t = &sim.heroes.trips[0];
        assert_eq!(t.walk.speed, speed);
        if t.stage == TripStage::Returning {
            // The clock tells the truth about it, give or take a moment.
            let wait = t.until - sim.tick;
            let from = sim.tick;
            while !sim.heroes.trips.is_empty() {
                sim.step();
            }
            assert!((sim.tick - from).abs_diff(wait) <= 2 * SECOND, "{wait}");
            return;
        }
        run(&mut sim, 1);
    }
    panic!("they never turned for home");
}

#[test]
fn a_far_way_takes_one_party_at_a_time() {
    let mut sim = road();
    let party = [Calling::Ranger, Calling::Healer].map(|k| hero(&mut sim, A, k));
    sim.civs[0].age = Age::Reason;
    let post = sim.capital(A).unwrap().center();
    let at = (sim.land.disc(post, 20.0))
        .find(|p| sim.check_build(A, BuildingKind::TradingPost, *p).is_ok())
        .or_else(|| sim.land.disc(post, 12.0).find(|p| sim.land.building_at(*p).is_none()))
        .unwrap();
    let id = sim.place(A, BuildingKind::TradingPost, at);
    sim.finish(id, true);
    let far = |h| Command::SendExpedition {
        quest: Quest::LongRoad,
        site: None,
        heroes: vec![h],
        kit: vec![],
        open: false,
    };
    let staff = |sim: &mut Sim| sim.buildings.get_mut(id.0).unwrap().workers = 9;
    staff(&mut sim);
    sim.command(A, &far(party[0])).unwrap();
    while sim.heroes.trips[0].stage != TripStage::Returning {
        assert!(until_asked(&mut sim));
        answer(&mut sim, A, 2).unwrap();
        run(&mut sim, 1);
    }
    staff(&mut sim);
    assert_eq!(sim.command(A, &far(party[1])), Err(Er::TripUnderWay));
    while !sim.heroes.trips.is_empty() {
        run(&mut sim, 1);
    }
    staff(&mut sim);
    assert_eq!(sim.command(A, &far(party[1])), Err(Er::NotNow), "the way rests");
}

#[test]
fn the_first_fire_counts_once_for_a_realm() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Ranger);
    let s = place(&mut sim);
    sim.command(A, &go(&s, &[h], false)).unwrap();
    let t = sim.heroes.trips[0].clone();
    sim.heroes.fire = Some((Z, "Somebody".into()));
    let before = sim.civs[0].life.prestige;
    sim.light_home(A, "Wren", &t);
    let once = sim.civs[0].life.prestige;
    assert!(once > before);
    let events = sim.chronicle_for(A).events.len();
    told(&mut sim, A);
    sim.light_home(A, "Wren", &t);
    assert_eq!(sim.civs[0].life.prestige, once);
    assert!(told(&mut sim, A).is_empty());
    assert_eq!(sim.chronicle_for(A).events.len(), events);
}

#[test]
fn a_lost_party_leaves_its_story() {
    let mut sim = road();
    let mut s = place(&mut sim);
    s.spent = None;
    // Dying takes bad luck, so try until it happens: once alone, once with somebody who goes on.
    let mut seen = [false; 2];
    for n in 0..4000 {
        if seen == [true; 2] {
            break;
        }
        let k = usize::from(seen[0]);
        sim.heroes.trips.clear();
        for b in &mut sim.heroes.bands {
            (b.heroes, b.past) = (vec![], vec![]);
        }
        sim.heroes.rng = Rng::new(n);
        sim.civs[0].stock = [2000.0; Resource::COUNT];
        sim.heroes.sites.retain(|x| x.id != s.id);
        sim.heroes.sites.push(s.clone());
        sim.learn_of(0, s.clone(), false);
        let party: Vec<PersonId> = (0..=k).map(|_| hero(&mut sim, A, Calling::Captain)).collect();
        let names: Vec<String> = party.iter().map(|h| sim.hero_name(0, h.0)).collect();
        sim.command(A, &go(&s, &party, false)).unwrap();
        let trip = sim.heroes.trips[0].id;
        sim.heroes.trips[0].scenes = vec![Scene::WolvesAtDusk];
        for h in &mut sim.heroes.bands[0].heroes {
            h.hurt = u64::MAX;
        }
        sim.open_scene(0);
        told(&mut sim, A);
        sim.play_out(0, 0);
        let (view, news) = (sim.heroes_for(A), told(&mut sim, A));
        if view.heroes.len() == party.len() {
            continue;
        }
        seen[k] = true;
        let page = match view.past.first() {
            Some(p) => {
                assert_eq!((k, p.id, p.lost), (0, trip, true));
                assert_eq!(p.names, names[0]);
                assert!(news.iter().any(|n| n.contains("donkey")));
                p.pages.last().unwrap()
            }
            None => view.trips[0].pages.last().unwrap(),
        };
        assert_eq!((view.trips.len(), view.done), (k, 0));
        assert!(
            english(&page.text).contains("too much"),
            "not the text of a wound: {}",
            page.text
        );
        assert!(!news.iter().any(|n| n.contains("the arm to show for it")), "{news:?}");
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn a_trip_is_not_all_the_news() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Ranger);
    let s = place(&mut sim);
    let place = s.quest.word();
    told(&mut sim, A);
    sim.command(A, &go(&s, &[h], false)).unwrap();
    let mut pages = Vec::new();
    while until_asked(&mut sim) {
        answer(&mut sim, A, 2).unwrap();
        pages = sim.heroes.trips[0].pages.clone();
        run(&mut sim, 1);
    }
    let news = told(&mut sim, A);
    assert!(
        pages.len() == 3 && pages.iter().all(|p| !news.contains(&english(&p.text))),
        "{news:?}"
    );
    let arrived = english(&fill(ARRIVED, &[("place", &place)]));
    assert!(!news.contains(&arrived), "the question says as much");
}

#[test]
fn what_hangs_in_a_hall_goes_with_the_hall() {
    let mut sim = road();
    let hall = sim.buildings.iter().find(|b| b.owner == Z && b.is_town()).unwrap().id;
    sim.heroes.relics[0] = Lies::Shown(Z, hall);
    sim.heroes.relics[1] = Lies::Stored(Z);
    told(&mut sim, A);
    sim.take_town(hall, Some(A));
    run(&mut sim, 2);
    assert!(sim.civs[1].fallen, "it was their last");
    assert_eq!(sim.heroes.relics[0], Lies::Shown(A, hall));
    assert_eq!(sim.heroes.relics[1], Lies::Hidden);
    let won = english(&fill(RELIC_WON, &[("thing", &Relic::ALL[0].word())]));
    assert!(told(&mut sim, A).contains(&won));
}

#[test]
fn a_hero_stays_a_hero_in_the_story_of_their_life() {
    let mut sim = road();
    let h = hero(&mut sim, A, Calling::Ranger);
    for k in 0..40 {
        sim.folk_road_page(0, h.0, Chapter::CameBack, k);
    }
    let p = sim.folk.realm(0).unwrap().get(h.0).unwrap();
    assert_eq!(p.calling(), Some(Calling::Ranger));
}

#[test]
fn nobody_holds_two_offices() {
    let mut sim = road();
    sim.civs[0].age = Age::Reason;
    sim.civs[0].pop = 30;
    run(&mut sim, 60);
    let grown = |sim: &Sim| {
        let people = &sim.folk.realm(0).unwrap().people;
        people
            .iter()
            .find(|p| (24..36).contains(&sim.folk_face(p).2))
            .unwrap()
            .id
    };
    let id = grown(&sim);
    sim.command(
        A,
        &Command::Follow {
            person: PersonId(id),
            on: true,
        },
    )
    .unwrap();
    let asks = Asking {
        id,
        stranger: None,
        calling: Calling::Envoy,
        line: 0,
        until: u64::MAX,
    };
    let own = (0..100).find_map(|_| {
        let v = sim.folk_volunteer(0, 0.4)?;
        (v.id == id).then_some(v)
    });
    let own = own.expect("they would take up an office");
    sim.heroes.bands[0].asking = Some(asks);
    for _ in 0..100 {
        assert!(
            sim.folk_volunteer(0, 0.4).is_none_or(|v| v.id != id),
            "they have other plans"
        );
    }
    // And the other way about: they were at the hall already when they took to the road.
    sim.civs[0].life.candidates.clear();
    sim.civs[0].life.next_candidates = 0;
    while sim.civs[0].life.candidates.is_empty() {
        sim.step();
    }
    sim.civs[0].life.candidates[2].own = Some(own);
    sim.civs[0].stock = [2000.0; Resource::COUNT];
    sim.heroes.bands[0].asking = Some(Asking {
        id,
        stranger: None,
        calling: Calling::Envoy,
        line: 0,
        until: u64::MAX,
    });
    sim.command(A, &Command::HireHero).unwrap();
    assert_eq!(sim.command(A, &Command::HireGovernor { choice: 2 }), Err(Er::Gone));
    assert!(sim.civs[0].life.candidates[2].own.is_none(), "somebody else sits there");
    let duty = sim.folk.realm(0).unwrap().get(id).unwrap().duty;
    assert_eq!(duty, crate::folk::Duty::Hero);
}

#[test]
fn computers_buy_only_what_they_can_use() {
    let mut sim = Sim::new(SimConfig {
        seed: 11,
        width: 160,
        height: 160,
        ai_civs: 1,
        raiders: false,
        protection_ticks: 0,
        ..Default::default()
    });
    let me = sim
        .spawn_civ(CivSpec {
            name: "Ash".into(),
            culture: Culture::Aldermoor,
            controller: Controller::Human,
        })
        .unwrap();
    sim.introduce(me, A);
    run(&mut sim, 2);
    sim.pact_mut(me, A).relation = Relation::Allied;
    let last = Relic::COUNT - 1;
    // Offered for five minutes, over and over.
    let offer = |sim: &mut Sim| {
        for _ in 0..5 * 60 {
            sim.civs[0].stock[Resource::Gold.index()] = 3000.0;
            if sim.heroes.relics[last] != Lies::Stored(me) {
                return true;
            }
            let deal = Deal::Relic {
                relic: Relic::ALL[last],
                gold: 50,
            };
            let _ = sim.command(me, &Command::Propose { to: A, deal });
            run(sim, 1);
        }
        false
    };
    let hall = sim.buildings.iter().find(|b| b.owner == A && b.is_town()).unwrap().id;
    // More on show than do any good, and nobody at home to carry it.
    for r in sim.heroes.relics.iter_mut().take(SHELF_AT_WORK) {
        *r = Lies::Shown(A, hall);
    }
    sim.heroes.bands[0].next_asking = u64::MAX;
    sim.heroes.bands[0].heroes.clear();
    sim.heroes.relics[last] = Lies::Stored(me);
    assert!(!offer(&mut sim), "it would only be given away again");
    for r in sim.heroes.relics.iter_mut().take(SHELF_AT_WORK) {
        *r = Lies::Hidden;
    }
    assert!(offer(&mut sim), "there is a place for it now");
}
