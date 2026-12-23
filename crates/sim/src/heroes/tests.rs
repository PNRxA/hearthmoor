use super::*;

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
    assert!(!a.story.contains('{') && !a.name.is_empty() && a.fee > 0);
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
        assert!(t.odds.iter().flat_map(|o| &o.why).all(|w| !w.contains('{')));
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
    let told =
        |civ| (sim.chronicle_for(civ).events.iter()).any(|e| e.kind == ChronicleKind::Heroes && e.text.contains(&name));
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
                assert!(!page.text.contains('{') && !page.finds.contains('{'), "{}", page.text);
                sim.civs[0].stock = [500.0; Resource::COUNT];
            }
        }
    }
}
