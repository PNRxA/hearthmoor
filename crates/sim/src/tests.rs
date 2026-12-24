use crate::mods::TempKind;
use crate::*;
use BuildingKind as B;
use CommandError as Er;
use hm_words::english;

mod belief;
mod late;

const A: CivId = CivId(0);
const Z: CivId = CivId(1);

/// Two human realms on a small map, past their protection, with full stores.
fn duel() -> Sim {
    let mut sim = Sim::new(SimConfig {
        seed: 11,
        width: 128,
        height: 128,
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
    sim.hush();
    for c in 0..2 {
        fill(&mut sim, c);
        sim.civs[c].next_dilemma = u64::MAX;
    }
    sim
}

fn fill(sim: &mut Sim, c: usize) {
    sim.civs[c].stock = [2000.0; Resource::COUNT];
}
fn teach_all(sim: &mut Sim, c: usize) {
    for t in Tech::ALL {
        sim.learn(c, *t, true);
    }
    sim.refresh_mods(c);
}
fn run(sim: &mut Sim, secs: u32) {
    for _ in 0..secs * TICKS_PER_SECOND {
        sim.step();
    }
}
/// The spot nearest to the capital where this can be built.
fn spot(sim: &Sim, civ: CivId, kind: B) -> Option<TilePos> {
    let home = sim.capital(civ)?.center();
    let mut all: Vec<TilePos> = sim.land.disc(home, 20.0).collect();
    all.sort_by(|a, b| a.center().dist(home).total_cmp(&b.center().dist(home)));
    all.into_iter().find(|p| sim.check_build(civ, kind, *p).is_ok())
}
fn raise(sim: &mut Sim, civ: CivId, kind: B) -> BuildingId {
    let at = spot(sim, civ, kind).unwrap_or_else(|| panic!("no room for {kind:?}"));
    let id = sim.place(civ, kind, at);
    sim.finish(id, true);
    id
}
fn army(sim: &mut Sim, civ: CivId, kind: UnitKind, n: usize, at: Pos) -> Vec<UnitId> {
    (0..n)
        .map(|_| {
            let p = sim.open_spot(Some(civ), at).expect("open ground");
            sim.add_unit(kind, Some(civ), p)
        })
        .collect()
}
fn hall(sim: &Sim, civ: CivId) -> BuildingId {
    sim.buildings
        .iter()
        .find(|b| b.owner == civ && b.is_town())
        .expect("a town")
        .id
}

#[test]
fn building_costs_time_people_and_goods() {
    let mut sim = duel();
    let at = spot(&sim, A, B::House).unwrap();
    let before = sim.civs[0].has(Resource::Wood);
    sim.command(A, &Command::Build { kind: B::House, at }).unwrap();
    assert_eq!(before - sim.civs[0].has(Resource::Wood), 25.0);
    assert_eq!(sim.command(A, &Command::Build { kind: B::House, at }), Err(Er::Blocked));
    let id = sim.land.building_at(at).unwrap();
    run(&mut sim, 3);
    assert!(sim.civs[0].builders > 0 && !sim.buildings.get(id.0).unwrap().done);
    run(&mut sim, 15);
    assert!(sim.buildings.get(id.0).unwrap().done);
    assert!(sim.own(A).housing > 10);
}

#[test]
fn placement_rules() {
    let mut sim = duel();
    let at = sim.capital(A).unwrap();
    let build = |sim: &mut Sim, kind, at| sim.command(A, &Command::Build { kind, at });
    assert_eq!(build(&mut sim, B::TownCenter, at), Err(Er::Invalid));
    assert_eq!(build(&mut sim, B::House, at), Err(Er::Blocked));
    assert_eq!(build(&mut sim, B::House, TilePos::new(127, 127)), Err(Er::BadSite));
    let theirs = sim.capital(Z).unwrap();
    assert_eq!(build(&mut sim, B::House, theirs), Err(Er::OutsideTerritory));
    assert_eq!(build(&mut sim, B::Farm, at), Err(Er::NeedsTech(Tech::Agriculture)));
    sim.civs[0].stock[Resource::Wood.index()] = 0.0;
    let free = TilePos::new(at.x + 4, at.y);
    assert!(matches!(
        build(&mut sim, B::House, free),
        Err(Er::NotEnough(Resource::Wood) | Er::Blocked)
    ));
}

#[test]
fn every_building_can_run() {
    let mut sim = duel();
    teach_all(&mut sim, 0);
    sim.civs[0].pop = 400;
    for t in sim.buildings.iter_mut().filter(|b| b.is_town()) {
        t.culture = 20_000.0;
    }
    sim.territory_step();
    let mut missing = Vec::new();
    for k in B::ALL.iter().filter(|k| !matches!(k, B::TownCenter)) {
        fill(&mut sim, 0);
        sim.civs[0].stock = [1e5; Resource::COUNT];
        let Some(at) = spot(&sim, A, *k) else {
            missing.push(*k);
            continue;
        };
        let id = sim.place(A, *k, at);
        sim.finish(id, true);
    }
    // Deposits differ from map to map, but most kinds must fit.
    assert!(missing.len() <= 5, "no room for {missing:?}");
    sim.civs[0].stock = [100.0; Resource::COUNT];
    run(&mut sim, 5);
    for b in sim.buildings_for(A).iter().filter(|b| b.owner == A) {
        let d = b.detail.as_ref().unwrap();
        if b.kind.def().workers > 0 {
            assert_eq!(b.state, BuildingState::Working, "{:?}", b.kind);
            assert!(d.efficiency > 0.0, "{:?}", b.kind);
        }
        if b.kind.def().recipe.is_some() {
            assert!(!d.flows.is_empty(), "{:?}", b.kind);
        }
    }
    let with = sim.civs[0].mods.knowledge;
    for b in sim.buildings.iter_mut().filter(|b| b.kind == B::GreatLibrary) {
        b.done = false;
    }
    sim.civs[0].mods_dirty = true;
    sim.refresh_mods(0);
    let gain = with - sim.civs[0].mods.knowledge;
    assert!((gain - 0.15).abs() < 0.001, "the Great Archive counts: {gain}");
}

#[test]
fn recipes_consume_and_stall() {
    let mut sim = duel();
    teach_all(&mut sim, 0);
    let saw = raise(&mut sim, A, B::Sawmill);
    sim.civs[0].stock[Resource::Wood.index()] = 300.0;
    sim.civs[0].stock[Resource::Planks.index()] = 0.0;
    run(&mut sim, 60);
    let planks = sim.civs[0].has(Resource::Planks);
    assert!(planks >= 10.0 && sim.civs[0].has(Resource::Wood) < 300.0);
    sim.civs[0].stock[Resource::Planks.index()] = 1e6;
    run(&mut sim, 30);
    let state = |sim: &Sim| (sim.buildings_for(A).iter()).find(|b| b.id == saw).unwrap().state;
    assert_eq!(state(&sim), BuildingState::StorageFull(Resource::Planks));
    assert_eq!(
        sim.buildings.get(saw.0).unwrap().workers,
        0,
        "nobody idles at a full mill"
    );
    let set = |workers| Command::SetWorkers { building: saw, workers };
    assert_eq!(sim.command(A, &set(Some(9))), Err(Er::Invalid));
    sim.command(A, &set(Some(1))).unwrap();
    run(&mut sim, 2);
    assert_eq!(sim.buildings.get(saw.0).unwrap().workers, 1);
}

#[test]
fn priorities_decide_who_gets_workers() {
    let mut sim = duel();
    let (a, b) = (raise(&mut sim, A, B::LumberCamp), raise(&mut sim, A, B::LumberCamp));
    sim.civs[0].stock[Resource::Wood.index()] = 10.0;
    sim.civs[0].pop = 3;
    sim.command(
        A,
        &Command::SetPriority {
            building: b,
            priority: 2,
        },
    )
    .unwrap();
    run(&mut sim, 2);
    assert_eq!(sim.buildings.get(b.0).unwrap().workers, 3);
    assert_eq!(sim.buildings.get(a.0).unwrap().workers, 0);
}

#[test]
fn huts_become_cottages_and_fall_back() {
    let mut sim = duel();
    raise(&mut sim, A, B::Well);
    raise(&mut sim, A, B::Shrine);
    let house = raise(&mut sim, A, B::House);
    sim.civs[0].pop = 15;
    run(&mut sim, 40);
    assert_eq!(sim.buildings.get(house.0).unwrap().tier, 2);
    let well = sim.buildings.iter().find(|b| b.kind == B::Well).unwrap().id;
    sim.command(A, &Command::Demolish { building: well }).unwrap();
    run(&mut sim, 100);
    assert_eq!(sim.buildings.get(house.0).unwrap().tier, 1);
}

#[test]
fn hunger_hurts_but_does_not_erase() {
    let mut sim = duel();
    sim.civs[0].pop = 60;
    sim.civs[0].stock[Resource::Food.index()] = 0.0;
    run(&mut sim, 240);
    let own = sim.own(A);
    assert!(own.population < 60 && own.population >= 4);
    assert!(
        own.happiness_factors
            .iter()
            .any(|f| english(&f.0) == "Hunger" && f.1 < 0.0)
    );
}

#[test]
fn an_unattended_realm_survives_its_first_quarter_hour() {
    let mut sim = Sim::new(SimConfig::default());
    let civ = sim
        .spawn_civ(CivSpec {
            name: "Away".into(),
            culture: Culture::Sunhaven,
            controller: Controller::Human,
        })
        .unwrap();
    run(&mut sim, 15 * 60);
    let own = sim.own(civ);
    assert!(
        own.population >= 8 && own.stock[Resource::Food.index()] > 0.0,
        "{own:?}"
    );
    assert!(!own.objectives.is_empty());
}

#[test]
fn research_follows_the_tree() {
    let mut sim = duel();
    let r = |sim: &mut Sim, tech| sim.command(A, &Command::Research { tech });
    assert_eq!(
        r(&mut sim, Tech::AnimalHusbandry),
        Err(Er::NeedsTech(Tech::Agriculture))
    );
    assert_eq!(r(&mut sim, Tech::Kilns), Err(Er::NeedsTech(Tech::Pottery)));
    r(&mut sim, Tech::Agriculture).unwrap();
    let queue = vec![
        Tech::AnimalHusbandry,
        Tech::Pottery,
        Tech::Carpentry,
        Tech::Mining,
        Tech::Kilns,
    ];
    sim.command(A, &Command::QueueResearch { techs: queue }).unwrap();
    assert_eq!(
        sim.command(
            A,
            &Command::QueueResearch {
                techs: vec![Tech::Philosophy]
            }
        ),
        Err(Er::NeedsTech(Tech::Writing))
    );
    sim.add_knowledge(0, 500.0);
    run(&mut sim, 1);
    for _ in 0..8 {
        sim.add_knowledge(0, 100.0);
        run(&mut sim, 1);
    }
    let own = sim.own(A);
    assert!(own.known.contains(&Tech::Kilns), "{:?}", own.known);
    assert_eq!(own.policies.len(), 2, "a new age opens a policy slot");
    let policy = |slot, p| Command::SetPolicy { slot, policy: Some(p) };
    assert_eq!(sim.command(A, &policy(0, Policy::Meritocracy)), Err(Er::NotNow));
    sim.command(A, &policy(0, Policy::Corvee)).unwrap();
    assert_eq!(sim.command(A, &policy(1, Policy::Corvee)), Err(Er::LimitReached));
    assert_eq!(sim.command(A, &policy(5, Policy::Corvee)), Err(Er::Invalid));
}

#[test]
fn war_needs_a_declaration_and_respects_pacts() {
    let mut sim = duel();
    let at = sim.capital(Z).unwrap().center();
    let squad = army(&mut sim, A, UnitKind::Swordsman, 1, at);
    sim.look(0);
    let target = hall(&sim, Z);
    let attack = Command::AttackBuilding { units: squad, target };
    assert_eq!(sim.command(A, &attack), Err(Er::NotNow));
    sim.command(
        A,
        &Command::Propose {
            to: Z,
            deal: Deal::NonAggression,
        },
    )
    .unwrap();
    let offer = sim.own(Z).offers[0].id;
    sim.command(Z, &Command::Respond { offer, accept: true }).unwrap();
    assert_eq!(sim.command(A, &Command::DeclareWar { on: Z }), Err(Er::PactInForce));
    sim.command(A, &Command::BreakPact { with: Z }).unwrap();
    assert_eq!(sim.command(A, &Command::DeclareWar { on: Z }), Err(Er::Truce(60)));
    run(&mut sim, 61);
    sim.civs[1].protected_until = sim.tick + 10;
    assert_eq!(sim.command(A, &Command::DeclareWar { on: Z }), Err(Er::Protected));
    run(&mut sim, 2);
    sim.command(A, &Command::DeclareWar { on: Z }).unwrap();
    assert_eq!(sim.command(A, &attack), Ok(()));
    assert!(sim.opinion(Z, A) < -50.0);
}

#[test]
fn an_army_takes_the_last_town_and_the_realm_falls() {
    let mut sim = duel();
    raise(&mut sim, Z, B::House);
    let home = sim.capital(Z).unwrap().center();
    let squad = army(&mut sim, A, UnitKind::Knight, 14, home);
    sim.command(A, &Command::DeclareWar { on: Z }).unwrap();
    sim.look(0);
    let target = hall(&sim, Z);
    sim.command(A, &Command::AttackBuilding { units: squad, target })
        .unwrap();
    let pop = sim.civs[0].pop;
    run(&mut sim, 90);
    assert!(sim.civs[1].fallen);
    assert_eq!(sim.buildings.get(target.0).unwrap().owner, A);
    assert!(sim.civs[0].pop > pop && sim.capital(Z).is_none());
    assert_eq!(sim.command(Z, &Command::HoldFestival), Err(Er::NotYours));
    assert!(sim.lobby().len() == 1);
    assert_eq!(sim.realm(Z).unwrap().ruler, Ruler::Fallen, "still known by name");
}

#[test]
fn archers_cannot_occupy_a_town() {
    let mut sim = duel();
    let home = sim.capital(Z).unwrap().center();
    let squad = army(&mut sim, A, UnitKind::Cannon, 8, Pos::new(home.x + 6.0, home.y));
    sim.command(A, &Command::DeclareWar { on: Z }).unwrap();
    sim.look(0);
    let target = hall(&sim, Z);
    sim.command(A, &Command::AttackBuilding { units: squad, target })
        .unwrap();
    run(&mut sim, 60);
    let b = sim.buildings.get(target.0).unwrap();
    assert!(b.owner == Z && b.hp < 0.1, "{}", b.hp);
}

#[test]
fn spears_beat_horses() {
    let mut sim = duel();
    let home = sim.capital(A).unwrap().center();
    let field = Pos::new(home.x, home.y + 5.0);
    army(&mut sim, A, UnitKind::Spearman, 4, field);
    army(&mut sim, Z, UnitKind::Horseman, 4, field);
    sim.command(A, &Command::DeclareWar { on: Z }).unwrap();
    for b in sim.buildings.iter_mut() {
        b.paused = true;
    }
    run(&mut sim, 60);
    let left = |c| {
        sim.units
            .iter()
            .filter(|u| u.owner == Some(c) && u.kind.is_military())
            .count()
    };
    assert!(left(A) > left(Z), "{} against {}", left(A), left(Z));
    assert!(sim.units.iter().any(|u| u.owner == Some(A) && u.rank() > 0));
}

#[test]
fn walls_stop_strangers_and_gates_let_friends_through() {
    let mut sim = duel();
    teach_all(&mut sim, 0);
    let gate = raise(&mut sim, A, B::Gate);
    let at = sim.buildings.get(gate.0).unwrap().at;
    assert!(sim.step_cost(Some(A), at).is_some());
    assert!(sim.step_cost(Some(Z), at).is_none() && sim.step_cost(None, at).is_none());
    sim.pact_mut(A, Z).relation = Relation::Allied;
    assert!(sim.step_cost(Some(Z), at).is_some());
    let wall = raise(&mut sim, A, B::Wall);
    let at = sim.buildings.get(wall.0).unwrap().at;
    assert!(sim.step_cost(Some(A), at).is_none());
    sim.command(A, &Command::Build { kind: B::Gate, at }).unwrap();
    assert_eq!(
        sim.buildings.iter().filter(|b| b.at == at).count(),
        1,
        "the gate replaced the wall"
    );
}

#[test]
fn settlers_found_a_second_town() {
    let mut sim = duel();
    let home = sim.capital(A).unwrap().center();
    let site = (sim.starts.iter().copied())
        .filter(|s| sim.start_ok(*s, 24.0))
        .min_by(|a, b| a.center().dist(home).total_cmp(&b.center().dist(home)))
        .unwrap();
    let close = army(&mut sim, A, UnitKind::Settler, 1, Pos::new(home.x + 5.0, home.y))[0];
    assert!(sim.command(A, &Command::FoundTown { unit: close }).is_err());
    let unit = sim.add_unit(UnitKind::Settler, Some(A), site.center());
    sim.command(A, &Command::FoundTown { unit }).unwrap();
    run(&mut sim, 60);
    assert_eq!(
        sim.buildings
            .iter()
            .filter(|b| b.owner == A && b.is_town() && b.done)
            .count(),
        2
    );
    assert_eq!(sim.tile(site).owner, Some(A));
    let halls: Vec<_> = sim.buildings.iter().filter(|b| b.is_town()).map(|b| &b.name).collect();
    assert!(halls.iter().all(|n| n.is_some()));
}

#[test]
fn caravans_earn_and_routes_close_with_war() {
    let mut sim = duel();
    let home = sim.capital(A).unwrap().center();
    let caravan = army(&mut sim, A, UnitKind::Caravan, 1, home)[0];
    let (from, to) = (hall(&sim, A), hall(&sim, Z));
    sim.command(A, &Command::CreateRoute { caravan, from, to }).unwrap();
    // With taxes off, only the host's share of the trade can fill Zinc's purse.
    sim.civs[1].stock[Resource::Gold.index()] = 500.0;
    sim.command(Z, &Command::SetTaxes { rate: TaxRate::None }).unwrap();
    let gold = 500.0;
    run(&mut sim, 200);
    assert!(sim.own(A).routes[0].gold_per_minute > 0.0);
    assert!(sim.civs[1].has(Resource::Gold) > gold);
    sim.command(Z, &Command::DeclareWar { on: A }).unwrap();
    run(&mut sim, 2);
    assert!(sim.own(A).routes.is_empty());
}

#[test]
fn the_market_moves_and_cannot_be_milked() {
    let mut sim = duel();
    teach_all(&mut sim, 0);
    let trade = |sim: &mut Sim, amount| {
        sim.command(
            A,
            &Command::MarketTrade {
                resource: Resource::Stone,
                amount,
            },
        )
    };
    assert_eq!(trade(&mut sim, 10), Err(Er::NotNow));
    raise(&mut sim, A, B::Market);
    run(&mut sim, 2);
    sim.civs[0].stock = [100.0; Resource::COUNT];
    sim.civs[0].stock[Resource::Gold.index()] = 5000.0;
    let (gold, price) = (5000.0, sim.market().0[Resource::Stone.index()]);
    trade(&mut sim, 200).unwrap();
    assert!(sim.market().0[Resource::Stone.index()] > price);
    trade(&mut sim, -200).unwrap();
    assert!(sim.civs[0].has(Resource::Gold) < gold);
    assert!((sim.market().0[Resource::Stone.index()] - price).abs() < 0.01);
    assert_eq!(trade(&mut sim, i32::MIN), Err(Er::Invalid));
}

#[test]
fn exchanges_move_goods_both_ways() {
    let mut sim = duel();
    let deal = Deal::Exchange {
        give: vec![(Resource::Wood, 100)],
        take: vec![(Resource::Metal, 30), (Resource::Metal, 30)],
    };
    sim.civs[1].storage = 1e6;
    sim.civs[0].storage = 1e6;
    sim.command(A, &Command::Propose { to: Z, deal }).unwrap();
    let offer = sim.own(Z).offers[0].id;
    sim.civs[1].stock[Resource::Metal.index()] = 50.0;
    let yes = Command::Respond { offer, accept: true };
    assert_eq!(sim.command(Z, &yes), Err(Er::NotEnough(Resource::Metal)));
    sim.civs[1].stock[Resource::Metal.index()] = 60.0;
    sim.command(Z, &yes).unwrap();
    assert_eq!(sim.civs[1].has(Resource::Metal), 0.0);
    assert_eq!(sim.civs[0].has(Resource::Metal), 2060.0);
    assert_eq!(sim.civs[1].has(Resource::Wood), 2100.0);
}

#[test]
fn allies_share_vision_and_defend_each_other() {
    let mut sim = duel();
    let third = sim
        .spawn_civ(CivSpec {
            name: "Third".into(),
            culture: Culture::Rivermark,
            controller: Controller::Human,
        })
        .unwrap();
    sim.introduce(A, third);
    let there = sim.capital(Z).unwrap();
    assert!(!sim.can_see(A, there));
    for (from, to) in [(A, Z), (Z, A)] {
        // Proposing the same thing to each other seals it.
        sim.command(
            from,
            &Command::Propose {
                to,
                deal: Deal::Alliance,
            },
        )
        .unwrap();
    }
    run(&mut sim, 1);
    assert!(sim.can_see(A, there));
    sim.introduce(third, Z);
    sim.command(third, &Command::DeclareWar { on: Z }).unwrap();
    assert_eq!(sim.relation(A, third), Relation::War);
}

#[test]
fn a_finished_wonder_is_gone_for_everyone_else() {
    let mut sim = duel();
    for c in 0..2 {
        teach_all(&mut sim, c);
        sim.civs[c].stock = [1e5; Resource::COUNT];
    }
    for t in sim.buildings.iter_mut().filter(|b| b.is_town()) {
        t.culture = 2000.0;
    }
    sim.territory_step();
    let kind = B::Colossus;
    let (Some(a), Some(z)) = (spot(&sim, A, kind), spot(&sim, Z, kind)) else {
        panic!("no room for a wonder")
    };
    sim.command(Z, &Command::Build { kind, at: z }).unwrap();
    sim.command(A, &Command::Build { kind, at: a }).unwrap();
    assert_eq!(sim.command(A, &Command::Build { kind, at: z }), Err(Er::LimitReached));
    let id = sim.land.building_at(a).unwrap();
    sim.drain_events();
    sim.finish(id, false);
    assert!(sim.land.building_at(z).is_none());
    sim.civs[1].met.clear();
    assert_eq!(sim.civs_for(Z)[0].wonders, [kind], "everyone hears of a wonder");
    assert_eq!(sim.civs[1].has(Resource::Metal), 1e5, "materials come back");
    assert_eq!(sim.command(Z, &Command::Build { kind, at: z }), Err(Er::WonderTaken));
    let epic = |e: &SimEvent| matches!(e, SimEvent::Notice(Audience::All, n) if n.kind == NoticeKind::Epic);
    assert!(sim.drain_events().iter().any(epic));
}

#[test]
fn every_dilemma_option_works() {
    for d in Dilemma::ALL {
        for option in 0..d.def().options.len() as u8 {
            let mut sim = duel();
            let answer = Command::AnswerDilemma { dilemma: *d, option };
            assert_eq!(sim.command(A, &answer), Err(Er::Gone));
            sim.civs[0].dilemma = Some((*d, 1000));
            sim.civs[0].stock = [0.0; Resource::COUNT];
            let free = dilemma::price(*d, option).is_empty();
            assert_eq!(sim.command(A, &answer).is_ok(), free, "{d:?} {option}");
            if !free {
                fill(&mut sim, 0);
                sim.command(A, &answer).unwrap();
            }
            assert!(sim.civs[0].dilemma.is_none());
            run(&mut sim, 3);
        }
    }
}

#[test]
fn a_festival_cheers_people_up_once() {
    let mut sim = duel();
    sim.command(A, &Command::HoldFestival).unwrap();
    assert_eq!(sim.command(A, &Command::HoldFestival), Err(Er::NotNow));
    run(&mut sim, 30);
    let own = sim.own(A);
    assert!(own.festival_ticks > 0 && own.festival_cooldown > own.festival_ticks);
    assert!(own.happiness_factors.iter().any(|f| english(&f.0) == "Festival"));
    assert!(sim.civs[0].temp(TempKind::Festival).is_some());
}

#[test]
fn raiders_leave_newcomers_alone_and_camps_can_be_cleared() {
    let mut sim = duel();
    sim.cfg.raiders = true;
    let home = sim.capital(A).unwrap().center();
    let site = sim
        .open_spot(None, Pos::new(home.x + 8.0, home.y + 8.0))
        .unwrap()
        .tile();
    let camp = sim.add_poi(PoiKind::RaiderCamp, site);
    sim.civs[0].protected_until = u64::MAX;
    run(&mut sim, 60);
    assert!(
        sim.units
            .iter()
            .any(|u| u.kind == UnitKind::Scout && u.owner == Some(A))
    );
    assert!(sim.buildings.iter().all(|b| b.hp >= 1.0));
    sim.look(0);
    let squad = army(&mut sim, A, UnitKind::Knight, 5, site.center());
    let go = Command::Move {
        units: squad,
        to: site.center(),
        attack: true,
    };
    sim.command(A, &go).unwrap();
    run(&mut sim, 60);
    assert!(sim.pois.get(camp.0).unwrap().spent.is_some());
    assert_eq!(sim.civs[0].camps_cleared, 1);
    assert!(sim.pois_for(A).iter().any(|p| p.id == camp && p.spent));
}

#[test]
fn rich_realms_get_raided() {
    let mut sim = duel();
    sim.cfg.raiders = true;
    sim.civs[0].pop = 60;
    let home = sim.capital(A).unwrap().center();
    let at = (sim.land.disc(home, 25.0))
        .filter(|t| t.center().dist(home) > 20.0 && sim.land.joined(home.tile(), *t))
        .find(|t| sim.step_cost(None, *t).is_some())
        .unwrap();
    let camp = sim.add_poi(PoiKind::RaiderCamp, at);
    let raid = |sim: &mut Sim| {
        sim.civs[0].next_raid = 0;
        if let Some(c) = &mut sim.pois.get_mut(camp.0).unwrap().camp {
            c.next_raid = 0;
        }
        let on_the_march = |u: &&Unit| u.raider.is_some_and(|r| matches!(r.phase, RaidPhase::Raid { .. }));
        for _ in 0..10 {
            sim.step();
        }
        sim.units.iter().filter(on_the_march).count()
    };
    // One band to begin with, and never many more than last time.
    assert_eq!(raid(&mut sim), 1);
    run(&mut sim, 120);
    let struck = sim.buildings.iter().any(|b| b.owner == A && b.last_hit > 0);
    let beaten = !sim
        .units
        .iter()
        .any(|u| u.raider.is_some_and(|r| r.phase != RaidPhase::Guard));
    assert!(struck || beaten, "nobody came");
    sim.units.iter_mut().filter(|u| u.owner.is_none()).for_each(|u| {
        if let Some(r) = &mut u.raider {
            r.phase = RaidPhase::Guard;
        }
    });
    assert_eq!(raid(&mut sim), 2);
}

#[test]
fn idle_crowds_are_unhappy_and_pay_nothing() {
    let mut sim = duel();
    for _ in 0..12 {
        raise(&mut sim, A, B::House);
    }
    sim.civs[0].pop = 60;
    run(&mut sim, 2);
    let idle = sim.own(A);
    let weight = |o: &OwnCiv| {
        o.happiness_factors
            .iter()
            .find(|f| english(&f.0) == "Too little work")
            .map_or(0.0, |f| f.1)
    };
    assert!(weight(&idle) < -15.0, "{:?}", idle.happiness_factors);
    for _ in 0..15 {
        raise(&mut sim, A, B::LumberCamp);
    }
    run(&mut sim, 2);
    let busy = sim.own(A);
    assert!(weight(&busy) > -3.0);
    assert!(busy.rates[Resource::Gold.index()] > idle.rates[Resource::Gold.index()]);
}

#[test]
fn sites_reward_whoever_finds_them() {
    let mut sim = duel();
    for kind in (PoiKind::ALL.iter()).filter(|k| !matches!(k, PoiKind::RaiderCamp | PoiKind::PirateCove)) {
        for _ in 0..8 {
            let at = sim.units.iter().find(|u| u.owner == Some(A)).unwrap().pos.tile();
            sim.drain_events();
            sim.add_poi(*kind, at);
            sim.explore_step();
            assert!(!sim.drain_events().is_empty());
        }
    }
    assert_eq!(sim.civs[0].explored_sites, 32);
}

#[test]
fn late_joiners_start_behind_the_median() {
    let mut sim = duel();
    for c in 0..2 {
        teach_all(&mut sim, c);
        sim.civs[c].pop = 80;
    }
    let civ = sim
        .spawn_civ(CivSpec {
            name: "Late".into(),
            culture: Culture::Starfall,
            controller: Controller::Human,
        })
        .unwrap();
    let own = sim.own(civ);
    assert!(own.known.len() > 20 && own.known.len() < 40);
    assert!((20..80).contains(&own.population) && own.housing >= own.population);
    assert!(own.policies.len() >= 3);
    // Whoever drops in late has fed people from the first day, even before giving an order.
    run(&mut sim, 5 * 60);
    let later = sim.own(civ);
    assert!(later.stock[Resource::Food.index()] > 60.0 && later.population >= own.population);
    for t in &own.known {
        assert!(t.def().requires.iter().all(|r| own.known.contains(r)));
    }
    assert!(sim.civs[usize::from(civ.0)].age.techs_needed() as usize <= own.known.len());
}

#[test]
fn the_world_has_room_for_sixteen() {
    let mut sim = Sim::new(SimConfig {
        ai_civs: 16,
        ..Default::default()
    });
    assert_eq!(sim.lobby().len(), MAX_CIVS);
    let mut colors: Vec<u8> = sim.lobby().iter().map(|c| c.color).collect();
    colors.sort_unstable();
    colors.dedup();
    assert_eq!(colors.len(), MAX_CIVS);
    let spec = CivSpec {
        name: "One too many".into(),
        culture: Culture::Aldermoor,
        controller: Controller::Human,
    };
    assert_eq!(sim.spawn_civ(spec), None);
}

#[test]
fn lessons_are_rewarded_and_give_way_to_ambitions() {
    let mut sim = duel();
    assert_eq!(sim.own(A).objectives[0].id, "first_lumber");
    raise(&mut sim, A, B::LumberCamp);
    run(&mut sim, 1);
    assert_ne!(sim.own(A).objectives[0].id, "first_lumber");
    sim.civs[0].goals.learned = u32::MAX;
    run(&mut sim, 1);
    let goals = sim.own(A).objectives;
    assert_eq!(goals.len(), 3);
    assert!(
        goals
            .iter()
            .all(|g| !g.title.is_empty() && !g.hint.is_empty() && g.goal > 0)
    );
}

/// Smallest distance between any two of a civ's squads.
fn closest(sim: &Sim, civ: CivId) -> f32 {
    let at: Vec<Pos> = sim
        .units
        .iter()
        .filter(|u| u.owner == Some(civ))
        .map(|u| u.pos)
        .collect();
    (0..at.len())
        .flat_map(|i| (0..i).map(move |j| (i, j)))
        .map(|(i, j)| at[i].dist(at[j]))
        .fold(f32::MAX, f32::min)
}

#[test]
fn resting_squads_keep_their_distance() {
    let mut sim = duel();
    let home = sim.capital(A).unwrap().center();
    // A heap on one spot, on a road at that.
    let heap = sim.open_spot(Some(A), Pos::new(home.x, home.y + 4.0)).unwrap();
    sim.land.set_road(heap.tile(), true);
    for _ in 0..12 {
        sim.add_unit(UnitKind::Spearman, Some(A), heap);
    }
    run(&mut sim, 25);
    assert!(closest(&sim, A) > 1.1, "{}", closest(&sim, A));
    assert!(sim.units.iter().all(|u| !sim.tile(u.pos.tile()).road));
    let still: Vec<Pos> = sim.units.iter().map(|u| u.pos).collect();
    run(&mut sim, 20);
    assert!(
        sim.units.iter().zip(still).all(|(u, p)| u.pos == p),
        "they settle for good"
    );

    // Marching as a group ends in a loose block, whatever the spot.
    let ids: Vec<UnitId> = sim.units.iter().filter(|u| u.owner == Some(A)).map(|u| u.id).collect();
    let to = sim.open_spot(Some(A), Pos::new(home.x + 7.0, home.y)).unwrap();
    let go = Command::Move {
        units: ids,
        to,
        attack: false,
    };
    sim.command(A, &go).unwrap();
    run(&mut sim, 40);
    assert!(closest(&sim, A) > 1.1, "{}", closest(&sim, A));
}

#[test]
fn recruits_gather_around_their_building() {
    let mut sim = duel();
    sim.civs[0].pop = 60;
    let building = hall(&sim, A);
    for _ in 0..6 {
        let unit = UnitKind::Militia;
        sim.command(A, &Command::Train { building, unit }).unwrap();
    }
    run(&mut sim, 100);
    let home = sim.capital(A).unwrap().center();
    let squads: Vec<&Unit> = sim
        .units
        .iter()
        .filter(|u| u.kind == UnitKind::Militia && u.owner == Some(A))
        .collect();
    assert_eq!(squads.len(), 6);
    assert!(squads.iter().all(|u| u.pos.dist(home) < 10.0));
    assert!(closest(&sim, A) > 1.1, "{}", closest(&sim, A));
}

/// A closed ring of walls around Zinc's hall, gap-free on the diagonal too.
fn wall_in(sim: &mut Sim, r: i32) {
    let c = sim.capital(Z).unwrap();
    for y in -r..=r {
        for x in -r..=r {
            let at = TilePos::new((i32::from(c.x) + x) as u16, (i32::from(c.y) + y) as u16);
            if x.abs().max(y.abs()) == r && sim.step_cost(None, at).is_some() {
                let id = sim.place(Z, B::Wall, at);
                sim.finish(id, true);
            }
        }
    }
}

#[test]
fn walls_are_breached_on_the_way_to_a_hall() {
    let mut sim = duel();
    wall_in(&mut sim, 4);
    let home = sim.capital(Z).unwrap().center();
    let squad = army(&mut sim, A, UnitKind::Knight, 14, Pos::new(home.x + 12.0, home.y));
    sim.command(A, &Command::DeclareWar { on: Z }).unwrap();
    sim.reveal(0, home, 5.0);
    let target = hall(&sim, Z);
    let attack = Command::AttackBuilding { units: squad, target };
    sim.command(A, &attack).unwrap();
    run(&mut sim, 120);
    assert_eq!(sim.buildings.get(target.0).unwrap().owner, A);
}

#[test]
fn a_chase_without_a_way_is_given_up() {
    let mut sim = duel();
    let (mine, theirs) = (sim.capital(A).unwrap(), sim.capital(Z).unwrap().center());
    // An island hall: deep water all around.
    let ring: Vec<TilePos> = (sim.land.disc(theirs, 8.0))
        .filter(|p| p.center().dist(theirs) > 5.0)
        .collect();
    for p in ring {
        let i = sim.land.idx(p);
        sim.land.tiles[i].terrain = Terrain::DeepWater;
        sim.land.tiles[i].road = false;
    }
    sim.land.refresh_regions();
    let squad = army(&mut sim, A, UnitKind::Knight, 3, mine.center());
    sim.command(A, &Command::DeclareWar { on: Z }).unwrap();
    sim.reveal(0, theirs, 5.0);
    let (units, target) = (squad.clone(), hall(&sim, Z));
    sim.command(A, &Command::AttackBuilding { units, target }).unwrap();
    run(&mut sim, 120);
    for id in squad {
        assert_eq!(sim.units.get(id.0).unwrap().order, Order::Idle);
    }
}

/// An empty plain, large enough that no single search crosses it.
fn plain(side: u16) -> Sim {
    let mut sim = Sim::new(SimConfig {
        width: side,
        height: side,
        ai_civs: 0,
        raiders: false,
        protection_ticks: 0,
        ..Default::default()
    });
    for name in ["Ash", "Zinc"] {
        sim.spawn_civ(CivSpec {
            name: name.into(),
            culture: Culture::Aldermoor,
            controller: Controller::Human,
        })
        .unwrap();
    }
    for t in &mut sim.land.tiles {
        (t.terrain, t.feature, t.road) = (Terrain::Grass, Feature::None, false);
    }
    sim.land.refresh_regions();
    sim
}

#[test]
fn long_walks_arrive_even_around_a_bay() {
    let mut sim = plain(384);
    // A bay that opens towards the walker: the direct way is a dead end.
    for i in 0..sim.land.tiles.len() {
        let p = sim.land.pos_of(i);
        let hook = (250..256).contains(&p.x) && (100..300).contains(&p.y)
            || (150..256).contains(&p.x) && ((100..106).contains(&p.y) || (294..300).contains(&p.y));
        if hook {
            sim.land.tiles[i].terrain = Terrain::DeepWater;
        }
    }
    sim.land.refresh_regions();
    let scout = sim.add_unit(UnitKind::Scout, Some(A), Pos::new(200.5, 200.5));
    let to = Pos::new(370.5, 200.5);
    let go = Command::Move {
        units: vec![scout],
        to,
        attack: false,
    };
    sim.command(A, &go).unwrap();
    run(&mut sim, 200);
    let u = sim.units.get(scout.0).unwrap();
    assert!(u.pos.dist(to) < 1.0 && u.order == Order::Idle, "stopped at {:?}", u.pos);
}

#[test]
fn a_walk_to_a_mountain_ends_at_its_foot() {
    let mut sim = plain(256);
    // A lake in between makes the search worth more than a glance.
    for i in 0..sim.land.tiles.len() {
        let p = sim.land.pos_of(i);
        if (120..125).contains(&p.x) && (80..180).contains(&p.y) {
            sim.land.tiles[i].terrain = Terrain::DeepWater;
        }
        if p.center().dist(Pos::new(150.0, 130.0)) < 4.0 {
            sim.land.tiles[i].terrain = Terrain::Mountain;
        }
    }
    sim.land.refresh_regions();
    let scout = sim.add_unit(UnitKind::Scout, Some(A), Pos::new(100.5, 130.5));
    let go = |to| Command::Move {
        units: vec![scout],
        to,
        attack: false,
    };
    let peak = Pos::new(150.5, 130.5);
    sim.command(A, &go(peak)).unwrap();
    run(&mut sim, 120);
    let at = sim.units.get(scout.0).unwrap().pos;
    assert!(at.dist(peak) < 6.0, "stopped at {at:?}");
}

#[test]
fn a_big_army_does_not_hold_up_a_neighbour() {
    let mut sim = duel();
    let (a, z) = (sim.capital(A).unwrap().center(), sim.capital(Z).unwrap().center());
    let units = army(&mut sim, A, UnitKind::Spearman, 60, Pos::new(a.x, a.y + 5.0));
    let lone = army(&mut sim, Z, UnitKind::Spearman, 1, Pos::new(z.x, z.y + 5.0));
    let go = |units, to: Pos| Command::Move {
        units,
        to: Pos::new(to.x + 7.0, to.y),
        attack: false,
    };
    sim.command(A, &go(units, a)).unwrap();
    sim.step();
    sim.command(Z, &go(lone.clone(), z)).unwrap();
    sim.step();
    assert!(!sim.units.get(lone[0].0).unwrap().path.is_empty());
}

#[test]
fn a_new_order_keeps_the_place_in_the_queue() {
    let mut sim = duel();
    let home = sim.capital(A).unwrap().center();
    let units = army(&mut sim, A, UnitKind::Spearman, 1, home);
    let go = Command::Move {
        units: units.clone(),
        to: Pos::new(home.x + 7.0, home.y),
        attack: false,
    };
    sim.command(A, &go).unwrap();
    let first = sim.tick;
    sim.tick += 5;
    sim.command(A, &go).unwrap();
    assert_eq!(sim.units.get(units[0].0).unwrap().want.unwrap().1, first);
}

#[test]
fn losing_the_last_building_site_ends_a_realm() {
    let mut sim = duel();
    let home = sim.capital(Z).unwrap();
    let site = sim.place(Z, B::TownCenter, TilePos::new(home.x + 6, home.y + 6));
    let old = hall(&sim, Z);
    sim.take_town(old, Some(A));
    assert!(!sim.civs[1].fallen, "there is still a town to finish");
    let demolish = |building| Command::Demolish { building };
    assert_eq!(sim.command(Z, &demolish(site)), Err(Er::NotNow));
    sim.destroy(site, Some(A));
    assert!(sim.civs[1].fallen);
    // With a finished hall, giving up a site is fine.
    let home = sim.capital(A).unwrap();
    let site = sim.place(A, B::TownCenter, TilePos::new(home.x + 6, home.y + 6));
    sim.command(A, &demolish(site)).unwrap();
}

#[test]
fn a_hall_defending_itself_does_not_end_its_protection() {
    let mut sim = duel();
    sim.civs[0].protected_until = u64::MAX;
    let home = sim.capital(A).unwrap().center();
    let near = Pos::new(home.x + 5.0, home.y);
    let mut raider = army(&mut sim, A, UnitKind::Raider, 1, near)[0];
    sim.units.get_mut(raider.0).unwrap().owner = None;
    run(&mut sim, 4);
    assert!(sim.units.get(raider.0).is_none_or(|u| u.hp < 1.0));
    assert_eq!(sim.civs[0].provoked_until, 0);
    // An order to attack is another matter.
    raider = army(&mut sim, A, UnitKind::Raider, 1, near)[0];
    sim.units.get_mut(raider.0).unwrap().owner = None;
    let units = army(&mut sim, A, UnitKind::Knight, 1, near);
    sim.look(0);
    sim.command(A, &Command::AttackUnit { units, target: raider }).unwrap();
    run(&mut sim, 4);
    assert!(sim.civs[0].provoked_until > 0);
}

#[test]
fn an_impossible_route_closes_without_searching_in_the_order() {
    let mut sim = duel();
    let home = sim.capital(A).unwrap().center();
    let caravan = army(&mut sim, A, UnitKind::Caravan, 1, Pos::new(home.x + 9.0, home.y))[0];
    wall_in(&mut sim, 4);
    let (from, to) = (hall(&sim, A), hall(&sim, Z));
    sim.command(A, &Command::CreateRoute { caravan, from, to }).unwrap();
    run(&mut sim, 300);
    assert!(sim.routes.is_empty());
    // Across the sea there is not even a try.
    let far = sim.capital(Z).unwrap().center();
    for p in sim.land.disc(far, 8.0).filter(|p| p.center().dist(far) > 5.0) {
        let i = sim.land.idx(p);
        sim.land.tiles[i].terrain = Terrain::DeepWater;
    }
    sim.land.refresh_regions();
    let route = Command::CreateRoute { caravan, from, to };
    assert_eq!(sim.command(A, &route), Err(Er::Blocked));
}

#[test]
fn longer_routes_pay_better() {
    let income = |dist: u16| {
        let mut sim = plain(128);
        let home = sim.capital(A).unwrap();
        let x = if home.x < 64 { home.x + dist } else { home.x - dist };
        let to = sim.place(A, B::Market, TilePos::new(x - 1, home.y - 1));
        sim.finish(to, true);
        let caravan = army(&mut sim, A, UnitKind::Caravan, 1, home.center())[0];
        let from = hall(&sim, A);
        let route = Command::CreateRoute { caravan, from, to };
        sim.command(A, &route)?;
        run(&mut sim, 300);
        Ok(sim.own(A).routes[0].gold_per_minute)
    };
    assert_eq!(income(8), Err(Er::TooClose));
    let paid: Vec<f32> = [13, 25, 40, 55].map(|d| income(d).unwrap()).to_vec();
    assert!(paid.is_sorted(), "{paid:?}");
}

#[test]
fn repeated_proposals_do_not_ring_every_time() {
    let mut sim = duel();
    sim.drain_events();
    for n in 0..100 {
        let deal = Deal::Exchange {
            give: vec![],
            take: vec![(Resource::Gold, 1 + n % 2)],
        };
        sim.command(A, &Command::Propose { to: Z, deal }).unwrap();
        let offer = sim.own(Z).offers[0].id;
        if n % 3 == 0 {
            sim.command(A, &Command::Respond { offer, accept: false }).unwrap();
        }
    }
    assert_eq!(sim.drain_events().len(), 1);
}

#[test]
fn goods_without_room_are_never_lost() {
    let mut sim = duel();
    sim.civs[0].stock[Resource::Wood.index()] = 0.0;
    let room = sim.civs[0].storage as u32;
    let deal = |n| Deal::Exchange {
        give: vec![(Resource::Gold, 100)],
        take: vec![(Resource::Wood, n)],
    };
    let propose = |n| Command::Propose { to: Z, deal: deal(n) };
    assert_eq!(sim.command(A, &propose(room + 1)), Err(Er::NoRoom));
    sim.command(A, &propose(room)).unwrap();
    let offer = sim.own(Z).offers[0].id;
    let yes = Command::Respond { offer, accept: true };
    sim.civs[0].stock[Resource::Wood.index()] = 50.0;
    assert_eq!(sim.command(Z, &yes), Err(Er::NoRoom));
    assert_eq!(sim.own(Z).offers.len(), 1, "the offer stands");

    let gift = Command::SendGift {
        to: A,
        resource: Resource::Wood,
        amount: 1500,
    };
    sim.command(Z, &gift).unwrap();
    assert_eq!(sim.civs[0].has(Resource::Wood), room as f32);
    assert_eq!(sim.civs[1].has(Resource::Wood), 2050.0 - room as f32);
    assert_eq!(sim.command(Z, &gift), Err(Er::NoRoom));
}

#[test]
fn many_small_gifts_count_as_one() {
    let warmth = |times: u32, amount: u32| {
        let mut sim = duel();
        for _ in 0..times {
            let resource = Resource::Gold;
            sim.command(
                A,
                &Command::SendGift {
                    to: Z,
                    resource,
                    amount,
                },
            )
            .unwrap();
        }
        sim.opinion(Z, A)
    };
    let (one, many) = (warmth(1, 100), warmth(100, 1));
    assert!(one > 8.0 && many <= one, "{one} against {many}");
}

#[test]
fn the_observatory_serves_whoever_holds_it() {
    let mut sim = duel();
    let home = sim.capital(Z).unwrap();
    let id = sim.place(Z, B::SkyObservatory, TilePos::new(home.x + 4, home.y));
    sim.finish(id, false);
    run(&mut sim, 1);
    assert!(sim.civs[1].all_seeing && !sim.civs[0].all_seeing);
    let old = hall(&sim, Z);
    sim.take_town(old, Some(A));
    run(&mut sim, 2);
    assert!(sim.civs[0].all_seeing);
    assert!(sim.sight(A).iter().all(|s| *s != Sight::Unknown));
}

#[test]
fn goals_out_of_reach_are_dropped() {
    let mut sim = duel();
    for p in sim.pois.iter_mut() {
        p.spent = Some(0);
    }
    // Everything learned but "Beyond the hills".
    assert!(objectives::LESSONS[9].goal == objectives::Goal::Sites);
    sim.civs[0].goals.learned = !(1 << 9);
    run(&mut sim, 3);
    let own = sim.own(A).objectives;
    assert!(own.len() == 3 && own.iter().all(|o| o.id != "first_sites" && o.id != "sites"));

    let ambition = |goal, amount| objectives::Ambition {
        goal,
        amount,
        reward: (Resource::Gold, 1.0),
    };
    teach_all(&mut sim, 0);
    let home = sim.capital(Z).unwrap();
    let id = sim.place(Z, B::Colossus, TilePos::new(home.x + 4, home.y));
    sim.finish(id, true);
    let dead = [objectives::Goal::Sites, objectives::Goal::Build(B::Colossus)];
    sim.civs[0].goals.ambitions = dead.map(|g| ambition(g, 2)).to_vec();
    run(&mut sim, 2);
    let left = &sim.civs[0].goals.ambitions;
    assert!(
        left.len() == 3 && left.iter().all(|a| !dead.contains(&a.goal)),
        "{left:?}"
    );
}

#[test]
fn knowledge_from_a_scholar_is_kept() {
    let mut sim = duel();
    sim.add_knowledge(0, 60.0);
    run(&mut sim, 3);
    assert_eq!(sim.civs[0].spare_points, 60.0);
}

#[test]
fn a_fire_that_went_out_costs_no_house() {
    let houses = |sim: &Sim| sim.buildings.iter().filter(|b| b.kind == B::House).count();
    for burning in [0, 30] {
        let mut sim = duel();
        let ids: Vec<_> = (0..5).map(|_| raise(&mut sim, A, B::House)).collect();
        sim.buildings.get_mut(ids[2].0).unwrap().burning = burning;
        sim.civs[0].dilemma = Some((Dilemma::Fire, sim.tick + 5));
        run(&mut sim, 3);
        assert_eq!(houses(&sim), if burning > 0 { 4 } else { 5 });
        assert_eq!(sim.buildings.get(ids[2].0).is_none(), burning > 0);
    }
}

#[test]
fn a_crowd_gets_through_a_narrow_pass() {
    let mut sim = plain(128);
    for i in 0..sim.land.tiles.len() {
        let p = sim.land.pos_of(i);
        if (60..64).contains(&p.x) {
            sim.land.tiles[i].terrain = if p.y == 64 { Terrain::Marsh } else { Terrain::DeepWater };
        }
    }
    sim.land.refresh_regions();
    // Nobody deserts for want of pay.
    fill(&mut sim, 0);
    let units = army(&mut sim, A, UnitKind::Knight, 16, Pos::new(50.5, 80.5));
    let go = Command::Move {
        units: units.clone(),
        to: Pos::new(75.5, 80.5),
        attack: false,
    };
    sim.command(A, &go).unwrap();
    run(&mut sim, 120);
    for id in units {
        let u = sim.units.get(id.0).unwrap();
        assert!(u.pos.x > 64.0 && u.order == Order::Idle, "left behind at {:?}", u.pos);
    }
}

#[test]
fn realms_and_towns_do_not_share_names() {
    let mut sim = Sim::new(SimConfig {
        width: 128,
        height: 128,
        ai_civs: 2,
        ..Default::default()
    });
    for name in ["Oakhearth", "Wychwood"] {
        let culture = Culture::Aldermoor;
        let name = name.into();
        let controller = Controller::Human;
        sim.spawn_civ(CivSpec {
            name,
            culture,
            controller,
        })
        .unwrap();
    }
    let mut names = sim.names_in_use();
    names.sort();
    let all = names.len();
    names.dedup();
    assert!(all >= 4 && names.len() == all, "{names:?}");
}
