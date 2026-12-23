use crate::*;
use BuildingKind as B;
use CommandError as Er;
use hm_words::english;

const A: CivId = CivId(0);
const Z: CivId = CivId(1);
const FAR: Pos = Pos::new(112.5, 64.5);

/// Two realms on the west coast (x < 60) and in the far north-west, a strait, and an island east of x = 100.
fn strait() -> Sim {
    let mut sim = Sim::new(SimConfig {
        seed: 5,
        width: 128,
        height: 128,
        ai_civs: 0,
        raiders: false,
        protection_ticks: 0,
        ..Default::default()
    });
    for t in &mut sim.land.tiles {
        (t.terrain, t.feature, t.road) = (Terrain::Grass, Feature::None, false);
    }
    for i in 0..sim.land.tiles.len() {
        let p = sim.land.pos_of(i);
        if (60..100).contains(&p.x) || p.y < 2 || p.y > 125 || p.x > 125 {
            sim.land.tiles[i].terrain = if p.x > 63 { Terrain::DeepWater } else { Terrain::Water };
        }
    }
    sim.land.refresh_regions();
    sim.starts = vec![TilePos::new(50, 64), TilePos::new(20, 20)];
    sim.pois = Table::default();
    for name in ["Ash", "Zinc"] {
        sim.spawn_civ(CivSpec {
            name: name.into(),
            culture: Culture::Aldermoor,
            controller: Controller::Human,
        })
        .unwrap();
    }
    for c in 0..2 {
        for t in Tech::ALL {
            sim.learn(c, *t, true);
        }
        sim.refresh_mods(c);
        sim.civs[c].stock = [2000.0; Resource::COUNT];
        sim.civs[c].pop = 60;
        sim.civs[c].next_dilemma = u64::MAX;
    }
    sim.introduce(A, Z);
    assert!(sim.capital(A).unwrap().x < 60, "{:?}", sim.capital(A));
    sim.drain_events();
    sim
}

fn run(sim: &mut Sim, secs: u32) {
    for _ in 0..secs * TICKS_PER_SECOND {
        sim.step();
    }
}
fn build(sim: &mut Sim, civ: CivId, kind: B, x: u16, y: u16) -> BuildingId {
    let id = sim.place(civ, kind, TilePos::new(x, y));
    sim.finish(id, true);
    id
}
fn add(sim: &mut Sim, civ: CivId, kind: UnitKind, x: f32, y: f32) -> UnitId {
    sim.add_unit(kind, Some(civ), Pos::new(x, y))
}
fn unit(sim: &Sim, id: UnitId) -> &Unit {
    sim.units.get(id.0).expect("still about")
}
fn war(sim: &mut Sim) {
    sim.command(A, &Command::DeclareWar { on: Z }).unwrap();
}

#[test]
fn shipyards_need_the_sea_and_launch_ships_into_it() {
    let mut sim = strait();
    let yard = build(&mut sim, A, B::Shipyard, 57, 60);
    let pond = TilePos::new(45, 60);
    sim.land.tiles[(60 * 128 + 44) as usize].terrain = Terrain::Water;
    sim.land.refresh_regions();
    assert_eq!(sim.land.site_quality(B::Shipyard, pond), None);
    assert!(sim.land.site_quality(B::Dock, pond).is_some());
    for unit in [
        UnitKind::FishingBoat,
        UnitKind::TransportCog,
        UnitKind::Galley,
        UnitKind::Frigate,
    ] {
        sim.command(A, &Command::Train { building: yard, unit }).unwrap();
    }
    run(&mut sim, 170);
    let ships: Vec<&Unit> = sim.units.iter().filter(|u| u.kind.is_ship()).collect();
    assert_eq!(ships.len(), 4);
    assert!(ships.iter().all(|u| sim.tile(u.pos.tile()).terrain.is_water()));
}

#[test]
fn boats_feed_their_owner() {
    let mut sim = strait();
    build(&mut sim, A, B::Fishery, 58, 60);
    sim.land.tiles[62 * 128 + 63].feature = Feature::Fish;
    let boat = add(&mut sim, A, UnitKind::FishingBoat, 61.5, 60.5);
    // One shoal, one boat.
    let other = add(&mut sim, A, UnitKind::FishingBoat, 62.5, 58.5);
    run(&mut sim, 5);
    let busy = [boat, other].iter().filter(|b| unit(&sim, **b).trip.is_some()).count();
    assert_eq!(busy, 1);
    let views = sim.units_for(A);
    assert!(views.iter().any(|u| u.activity == UnitActivity::Fishing));
    // Room in the stores, and nobody else who brings food.
    sim.civs[0].stock[Resource::Food.index()] = 50.0;
    let mut landed = 0.0;
    for _ in 0..1200 {
        let was = sim.civs[0].has(Resource::Food);
        sim.step();
        landed += (sim.civs[0].has(Resource::Food) - was).max(0.0);
    }
    // At least two rounds in two minutes.
    assert!(landed > 25.0, "landed {landed}");
    assert!(sim.fishing_income(A) > 5.0);
}

#[test]
fn a_cog_carries_an_army_across() {
    let mut sim = strait();
    let cog = add(&mut sim, A, UnitKind::TransportCog, 70.5, 40.5);
    let squads: Vec<UnitId> = (0..7)
        .map(|k| {
            add(
                &mut sim,
                A,
                UnitKind::Spearman,
                52.5 + (k % 3) as f32 * 1.5,
                74.5 + k as f32,
            )
        })
        .collect();
    let wade = Command::Move {
        units: vec![squads[0]],
        to: FAR,
        attack: false,
    };
    sim.command(A, &wade).unwrap();
    run(&mut sim, 30);
    assert!(unit(&sim, squads[0]).pos.x < 60.0, "walked on water");
    let aboard = Command::Embark {
        units: squads.clone(),
        ship: cog,
    };
    sim.command(A, &aboard).unwrap();
    run(&mut sim, 50);
    assert_eq!(unit(&sim, cog).cargo.len(), 6);
    let full = Command::Embark {
        units: squads.clone(),
        ship: cog,
    };
    assert_eq!(sim.command(A, &full), Err(Er::ShipFull));
    let seen = |sim: &Sim, civ| sim.units_for(civ).iter().find(|u| u.id == cog).map(|u| u.cargo.len());
    assert_eq!(seen(&sim, A), Some(6));
    // They still cost their pay, and a save keeps them.
    assert!(sim.civs[0].upkeep > 0.0);
    let copy = Sim::load(&sim.save()).unwrap();
    assert_eq!(unit(&copy, cog).cargo.len(), 6);

    // One squad alone first, then the rest further along.
    let one = unit(&sim, cog).cargo[0].id;
    let land = |only| Command::Disembark {
        ships: vec![cog],
        at: FAR,
        only,
    };
    sim.command(A, &land(Some(one))).unwrap();
    run(&mut sim, 60);
    assert_eq!(unit(&sim, cog).cargo.len(), 5);
    assert!(unit(&sim, one).pos.dist(FAR) < 4.0);
    sim.command(A, &land(None)).unwrap();
    run(&mut sim, 40);
    assert!(unit(&sim, cog).cargo.is_empty());
    let ashore = squads.iter().filter(|s| unit(&sim, **s).pos.dist(FAR) < 9.0).count();
    assert_eq!(ashore, 6);
    assert_eq!(sim.command(A, &land(None)), Err(Er::Invalid));
}

#[test]
fn a_sunken_transport_takes_everyone_with_it() {
    let mut sim = strait();
    war(&mut sim);
    let cog = add(&mut sim, A, UnitKind::TransportCog, 80.5, 64.5);
    for _ in 0..3 {
        let id = add(&mut sim, A, UnitKind::Militia, 50.5, 70.5);
        let u = sim.units.remove(id.0).unwrap();
        sim.units.get_mut(cog.0).unwrap().cargo.push(u);
    }
    for k in 0..3 {
        add(&mut sim, Z, UnitKind::Frigate, 82.5, 60.5 + k as f32 * 3.0);
    }
    run(&mut sim, 40);
    assert!(sim.units.get(cog.0).is_none());
    assert!(!sim.units.iter().any(|u| u.kind == UnitKind::Militia));
    let told = (sim.drain_events().into_iter())
        .any(|e| matches!(e, SimEvent::Notice(Audience::Civ(A), n) if english(&n.text).contains("3 squads aboard")));
    assert!(told);
}

#[test]
fn swords_cannot_reach_ships_but_arrows_and_towers_can() {
    let mut sim = strait();
    war(&mut sim);
    let galley = add(&mut sim, Z, UnitKind::Galley, 60.5, 80.5);
    sim.units.get_mut(galley.0).unwrap().stance = Stance::HoldGround;
    let swords = add(&mut sim, A, UnitKind::Swordsman, 58.5, 80.5);
    sim.look(0);
    let attack = |unit| Command::AttackUnit {
        units: vec![unit],
        target: galley,
    };
    assert_eq!(sim.command(A, &attack(swords)), Err(Er::Invalid));
    run(&mut sim, 5);
    assert_eq!(unit(&sim, galley).hp, 1.0);
    sim.units.remove(swords.0);
    let archers = add(&mut sim, A, UnitKind::Archer, 56.5, 80.5);
    sim.look(0);
    sim.command(A, &attack(archers)).unwrap();
    run(&mut sim, 4);
    let hp = unit(&sim, galley).hp;
    assert!(hp < 1.0);
    build(&mut sim, A, B::Watchtower, 58, 79);
    sim.units.remove(archers.0);
    run(&mut sim, 6);
    assert!(sim.units.get(galley.0).is_none_or(|g| g.hp < hp));
}

#[test]
fn frigates_bombard_the_coast_but_only_troops_take_towns() {
    let mut sim = strait();
    war(&mut sim);
    let dock = build(&mut sim, A, B::Dock, 57, 84);
    for k in 0..4 {
        add(&mut sim, Z, UnitKind::Frigate, 66.5, 60.5 + k as f32 * 3.0);
    }
    let fleet: Vec<UnitId> = sim
        .units
        .iter()
        .filter(|u| u.kind == UnitKind::Frigate)
        .map(|u| u.id)
        .collect();
    sim.reveal(1, Pos::new(58.0, 70.0), 30.0);
    let hall = sim.buildings.iter().find(|b| b.owner == A && b.is_town()).unwrap().id;
    let shell = |target| Command::AttackBuilding {
        units: fleet.clone(),
        target,
    };
    sim.command(Z, &shell(dock)).unwrap();
    run(&mut sim, 40);
    assert!(sim.buildings.get(dock.0).is_none());
    sim.command(Z, &shell(hall)).unwrap();
    run(&mut sim, 60);
    assert_eq!(sim.buildings.get(hall.0).map(|b| b.owner), Some(A));
    assert!(sim.buildings.get(hall.0).unwrap().hp < 0.9);
}

#[test]
fn ships_are_mended_in_harbour_only() {
    let mut sim = strait();
    build(&mut sim, A, B::Dock, 57, 60);
    let near = add(&mut sim, A, UnitKind::Galley, 61.5, 61.5);
    let far = add(&mut sim, A, UnitKind::Galley, 61.5, 95.5);
    for id in [near, far] {
        sim.units.get_mut(id.0).unwrap().hp = 0.4;
    }
    sim.tick += 200;
    run(&mut sim, 40);
    assert!(unit(&sim, near).hp > 0.95);
    assert_eq!(unit(&sim, far).hp, 0.4);
}

#[test]
fn bridges_join_shores_and_let_ships_through() {
    let mut sim = strait();
    for x in 60..100 {
        let i = sim.land.idx(TilePos::new(x, 64));
        sim.land.tiles[i].terrain = Terrain::Water;
        sim.land.tiles[i].road = true;
    }
    sim.land.refresh_regions();
    let ship = add(&mut sim, A, UnitKind::Galley, 80.5, 50.5);
    let to = Pos::new(80.5, 80.5);
    let sail = Command::Move {
        units: vec![ship],
        to,
        attack: false,
    };
    sim.command(A, &sail).unwrap();
    let scout = add(&mut sim, A, UnitKind::Scout, 58.5, 66.5);
    let cross = Command::Move {
        units: vec![scout],
        to: FAR,
        attack: false,
    };
    sim.command(A, &cross).unwrap();
    run(&mut sim, 40);
    assert!(unit(&sim, ship).pos.dist(to) < 1.0);
    assert!(unit(&sim, scout).pos.dist(FAR) < 1.0);
}

#[test]
fn trade_ships_earn_more_the_further_they_sail() {
    let mut sim = strait();
    let home = build(&mut sim, A, B::Dock, 57, 60);
    let near = build(&mut sim, A, B::Dock, 57, 80);
    let far = build(&mut sim, A, B::Dock, 100, 110);
    let mut income = Vec::new();
    for to in [near, far] {
        let ship = add(&mut sim, A, UnitKind::TradeShip, 62.5, 62.5);
        let route = Command::CreateRoute {
            caravan: ship,
            from: home,
            to,
        };
        sim.command(A, &route).unwrap();
        run(&mut sim, 240);
        let r = sim.own(A).routes[0].clone();
        assert!(r.by_sea);
        income.push(r.gold_per_minute);
        sim.command(A, &Command::CancelRoute { route: r.id }).unwrap();
    }
    assert!(income[1] > income[0] * 1.4, "{income:?}");
    // Town halls are not harbours, and caravans do not swim.
    let ship = add(&mut sim, A, UnitKind::TradeShip, 62.5, 62.5);
    let hall = sim.buildings.iter().find(|b| b.owner == A && b.is_town()).unwrap().id;
    let route = |caravan, to| Command::CreateRoute {
        caravan,
        from: home,
        to,
    };
    assert_eq!(sim.command(A, &route(ship, hall)), Err(Er::Invalid));
    let caravan = add(&mut sim, A, UnitKind::Caravan, 50.5, 70.5);
    assert_eq!(sim.command(A, &route(caravan, far)), Err(Er::Blocked));
}

fn cove(sim: &mut Sim) -> PoiId {
    sim.cfg.raiders = true;
    sim.add_poi(PoiKind::PirateCove, TilePos::new(100, 30))
}
fn raid(sim: &mut Sim, id: PoiId) -> usize {
    if let Some(c) = &mut sim.pois.get_mut(id.0).unwrap().camp {
        c.next_raid = 0;
    }
    for _ in 0..10 {
        sim.step();
    }
    (sim.units.iter())
        .filter(|u| u.raider.is_some_and(|r| matches!(r.phase, RaidPhase::Raid { .. })))
        .count()
}

#[test]
fn pirates_go_where_there_is_something_to_steal() {
    let mut sim = strait();
    let id = cove(&mut sim);
    sim.civs[0].next_raid = 0;
    assert_eq!(raid(&mut sim, id), 0, "nobody has a harbour");
    let dock = build(&mut sim, A, B::Dock, 57, 60);
    sim.civs[0].protected_until = sim.tick + 100_000;
    assert_eq!(raid(&mut sim, id), 0, "protected");
    sim.civs[0].protected_until = 0;
    sim.civs[0].controller = Controller::Steward;
    sim.civs[0].memory = Default::default();
    sim.civs[0].raids = 5;
    assert_eq!(raid(&mut sim, id), 1, "stewards get off lightly");
    let trader = add(&mut sim, A, UnitKind::TradeShip, 75.5, 50.5);
    run(&mut sim, 60);
    let hurt = |id: UnitId| sim.units.get(id.0).is_none_or(|u| u.hp < 1.0);
    assert!(hurt(trader) || sim.buildings.get(dock.0).is_none_or(|b| b.hp < 1.0));
}

#[test]
fn warships_and_landing_parties_burn_out_coves() {
    for kind in [UnitKind::Frigate, UnitKind::Knight] {
        let mut sim = strait();
        let id = cove(&mut sim);
        let gold = sim.civs[0].has(Resource::Gold);
        let x = if kind.is_ship() { 90.5 } else { 108.5 };
        let units: Vec<UnitId> = (0..4)
            .map(|k| add(&mut sim, A, kind, x, 28.5 + k as f32 * 2.5))
            .collect();
        // Knights cannot chase the ship away; that takes archers or ships of their own.
        if !kind.is_ship() {
            let ship = sim.units.iter().find(|u| u.kind == UnitKind::PirateShip).unwrap().id;
            sim.units.remove(ship.0);
        }
        let go = Command::Move {
            units,
            to: TilePos::new(100, 30).center(),
            attack: true,
        };
        sim.command(A, &go).unwrap();
        run(&mut sim, 60);
        assert!(sim.pois.get(id.0).is_none_or(|p| p.spent.is_some()), "{kind:?}");
        assert!(sim.civs[0].has(Resource::Gold) > gold);
        assert_eq!(sim.civs[0].camps_cleared, 1);
    }
}

#[test]
fn an_island_can_be_settled() {
    let mut sim = strait();
    let cog = add(&mut sim, A, UnitKind::TransportCog, 61.5, 66.5);
    let family = add(&mut sim, A, UnitKind::Settler, 56.5, 66.5);
    let aboard = Command::Embark {
        units: vec![family],
        ship: cog,
    };
    sim.command(A, &aboard).unwrap();
    run(&mut sim, 15);
    let land = Command::Disembark {
        ships: vec![cog],
        at: FAR,
        only: None,
    };
    sim.command(A, &land).unwrap();
    run(&mut sim, 40);
    sim.command(A, &Command::FoundTown { unit: family }).unwrap();
    run(&mut sim, 90);
    let town = sim.buildings.iter().find(|b| b.is_town() && b.at.x > 100).unwrap();
    assert!(town.done && !sim.on_foot(town.at, sim.capital(A).unwrap()));
    assert_eq!(sim.island_towns(A), 1);
    assert!(sim.has_coast(A));
}

#[test]
fn sixty_ships_under_senseless_orders_survive_a_save() {
    let mut sim = strait();
    war(&mut sim);
    let dock = build(&mut sim, A, B::Dock, 57, 60);
    let kinds: Vec<UnitKind> = UnitKind::ALL.iter().copied().filter(|k| k.def().trainable).collect();
    let mut dice = crate::rng::Rng::new(9);
    for k in 0..90 {
        let civ = CivId(k % 2);
        let kind = kinds[dice.below(kinds.len())];
        let at = if kind.is_ship() {
            Pos::new(dice.range(62.0, 98.0), dice.range(4.0, 120.0))
        } else {
            Pos::new(dice.range(30.0, 58.0), dice.range(30.0, 90.0))
        };
        sim.add_unit(kind, Some(civ), at);
    }
    for round in 0..400 {
        for civ in [A, Z] {
            let ids: Vec<UnitId> = sim.units_for(civ).iter().map(|u| u.id).collect();
            let mut pick = |n: usize| -> Vec<UnitId> { (0..n).map(|_| ids[dice.below(ids.len())]).collect() };
            let (units, one) = (pick(5), pick(1)[0]);
            let at = Pos::new(dice.range(0.0, 128.0), dice.range(0.0, 128.0));
            let _ = match dice.below(6) {
                0 => sim.command(
                    civ,
                    &Command::Move {
                        units,
                        to: at,
                        attack: true,
                    },
                ),
                1 | 2 => sim.command(civ, &Command::Embark { units, ship: one }),
                3 => sim.command(
                    civ,
                    &Command::Disembark {
                        ships: units,
                        at,
                        only: None,
                    },
                ),
                4 => sim.command(civ, &Command::Stop { units }),
                _ => sim.command(
                    civ,
                    &Command::CreateRoute {
                        caravan: one,
                        from: dock,
                        to: dock,
                    },
                ),
            };
        }
        for _ in 0..10 {
            sim.step();
        }
        for u in sim.units.iter() {
            let t = sim.tile(u.pos.tile()).terrain;
            assert_eq!(t.is_water(), u.kind.is_ship(), "{:?} in {t:?}", u.kind);
        }
        if round == 200 {
            let saved = sim.save();
            sim = Sim::load(&saved).unwrap();
            assert_eq!(sim.save(), saved);
        }
    }
}

#[test]
fn a_ruler_invades_an_island_by_sea() {
    let mut sim = strait();
    build(&mut sim, A, B::Dock, 57, 60);
    let hall = build(&mut sim, Z, B::TownCenter, 110, 63);
    sim.territory_step();
    war(&mut sim);
    add(&mut sim, A, UnitKind::TransportCog, 61.5, 66.5);
    // Somebody has to have seen the place.
    add(&mut sim, A, UnitKind::Galley, 97.5, 64.5);
    for k in 0..8 {
        add(
            &mut sim,
            A,
            UnitKind::Knight,
            46.5 + (k % 4) as f32 * 2.0,
            74.5 + (k / 4) as f32 * 2.0,
        );
    }
    sim.set_controller(A, Controller::Ai);
    let landed = |sim: &Sim| sim.units.iter().any(|u| u.kind == UnitKind::Knight && u.pos.x > 100.0);
    let mut ashore = false;
    for _ in 0..600 {
        run(&mut sim, 1);
        ashore |= landed(&sim);
        if sim.buildings.get(hall.0).is_none_or(|b| b.owner == A) {
            break;
        }
    }
    assert!(ashore, "the army never landed");
    assert!(
        sim.buildings.get(hall.0).is_none_or(|b| b.owner == A),
        "the island held out"
    );
}

/// `cargo test --release -p hm-sim sixty_ships_cost -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn sixty_ships_cost_little() {
    let time = |ships: usize, busy: bool| {
        let mut sim = Sim::new(SimConfig {
            seed: 10,
            ..Default::default()
        });
        for _ in 0..6000 {
            sim.step();
        }
        let sea: Vec<Pos> = (0..sim.land.tiles.len())
            .map(|i| sim.land.pos_of(i))
            .filter(|p| sim.land.open_water(*p) && p.x > 4 && p.y > 4 && p.x < 250 && p.y < 250)
            .map(TilePos::center)
            .collect();
        let mut dice = crate::rng::Rng::new(3);
        let kinds = [
            UnitKind::Galley,
            UnitKind::Frigate,
            UnitKind::TradeShip,
            UnitKind::TransportCog,
        ];
        let fleet: Vec<UnitId> = (0..ships)
            .map(|k| sim.add_unit(kinds[k % 4], Some(CivId(k as u16 % 5)), sea[dice.below(sea.len())]))
            .collect();
        let clock = std::time::Instant::now();
        let mut worst = 0.0f64;
        for t in 0..3000 {
            if busy && t % 150 == 0 {
                for id in &fleet {
                    let to = sea[dice.below(sea.len())];
                    if let Some(u) = sim.units.get(id.0)
                        && let Some(o) = u.owner
                    {
                        let units = vec![*id];
                        let _ = sim.command(
                            o,
                            &Command::Move {
                                units,
                                to,
                                attack: true,
                            },
                        );
                    }
                }
            }
            let step = std::time::Instant::now();
            sim.step();
            worst = worst.max(step.elapsed().as_secs_f64() * 1e3);
        }
        println!(
            "{ships} ships, new orders every 15 s: {busy}: {:.3} ms a step, {worst:.1} ms at worst",
            clock.elapsed().as_secs_f64() * 1e3 / 3000.0
        );
    };
    time(0, false);
    time(60, false);
    time(60, true);
}

/// A default world with nobody in it but one realm, and the sea tile nearest to its capital.
fn world(seed: u64) -> (Sim, Pos) {
    let mut sim = Sim::new(SimConfig {
        seed,
        ai_civs: 0,
        raiders: false,
        protection_ticks: 0,
        ..Default::default()
    });
    sim.spawn_civ(CivSpec {
        name: "Ash".into(),
        culture: Culture::Aldermoor,
        controller: Controller::Human,
    })
    .unwrap();
    sim.civs[0].next_dilemma = u64::MAX;
    let home = sim.capital(A).unwrap().center();
    let port = (0..sim.land.tiles.len())
        .map(|i| sim.land.pos_of(i))
        .filter(|p| sim.land.open_water(*p))
        .map(TilePos::center)
        .min_by(|a, b| a.dist(home).total_cmp(&b.dist(home)))
        .unwrap();
    (sim, port)
}
fn load(sim: &mut Sim, cog: UnitId, kind: UnitKind) -> UnitId {
    let id = sim.add_unit(kind, Some(A), Pos::new(1.0, 1.0));
    let u = sim.units.remove(id.0).unwrap();
    sim.units.get_mut(cog.0).unwrap().cargo.push(u);
    id
}

#[test]
fn long_voyages_land_where_they_were_sent() {
    let mut far = 0;
    for seed in 1..=4 {
        let (mut sim, port) = world(seed);
        let home = sim.capital(A).unwrap();
        // The middle of every island large enough to matter, as far away as the map allows.
        let mut goals: Vec<TilePos> = Vec::new();
        for i in 0..sim.land.tiles.len() {
            let p = sim.land.pos_of(i);
            let dry = sim.step_cost(None, p).is_some() && !sim.land.joined(home, p);
            if dry && !goals.iter().any(|g| sim.land.joined(*g, p)) {
                goals.push(p);
            }
        }
        for goal in goals {
            far += usize::from(goal.center().dist(port) > 170.0);
            let cog = add(&mut sim, A, UnitKind::TransportCog, port.x, port.y);
            let squad = load(&mut sim, cog, UnitKind::Militia);
            let go = Command::Disembark {
                ships: vec![cog],
                at: goal.center(),
                only: None,
            };
            if sim.command(A, &go) == Err(Er::NoSeaWay) {
                // An island in a lake.
                sim.units.remove(cog.0);
                continue;
            }
            for _ in 0..400 {
                run(&mut sim, 1);
                if sim.units.get(squad.0).is_some() {
                    break;
                }
            }
            let at = unit(&sim, squad).pos;
            assert!(
                sim.land.joined(at.tile(), goal),
                "seed {seed}: sent to {goal:?}, landed at {at:?}"
            );
            sim.units.remove(cog.0);
            sim.units.remove(squad.0);
        }
    }
    assert!(far >= 4, "only {far} long voyages tried");
}

#[test]
fn a_ship_that_cannot_reach_its_berth_gives_up() {
    let mut sim = strait();
    let cog = add(&mut sim, A, UnitKind::TransportCog, 70.5, 64.5);
    load(&mut sim, cog, UnitKind::Militia);
    let go = Command::Disembark {
        ships: vec![cog],
        at: FAR,
        only: None,
    };
    sim.command(A, &go).unwrap();
    // The strait silts up around it.
    for i in 0..sim.land.tiles.len() {
        let p = sim.land.pos_of(i);
        if p.center().dist(Pos::new(70.5, 64.5)) > 4.0 && p.x < 98 {
            sim.land.tiles[i].terrain = Terrain::Mountain;
        }
    }
    sim.land.refresh_regions();
    run(&mut sim, 110);
    let u = unit(&sim, cog);
    assert!(u.order == Order::Idle && u.cargo.len() == 1, "{:?}", u.order);
}

#[test]
fn squads_wait_for_a_ship_from_afar() {
    let mut sim = strait();
    // Slowed to a crawl, it needs well over the 90 seconds that anyone would wait for a ship that is not coming.
    let cog = add(&mut sim, A, UnitKind::TransportCog, 80.5, 6.5);
    let squad = add(&mut sim, A, UnitKind::Spearman, 58.5, 120.5);
    let crawl = |sim: &mut Sim, secs: u32| {
        for _ in 0..secs {
            sim.civs[0].mods.speed = -0.7;
            run(sim, 1);
        }
    };
    let aboard = Command::Embark {
        units: vec![squad],
        ship: cog,
    };
    sim.command(A, &aboard).unwrap();
    crawl(&mut sim, 100);
    assert!(unit(&sim, cog).moving && unit(&sim, squad).order == Order::Board(cog));
    crawl(&mut sim, 200);
    assert_eq!(unit(&sim, cog).cargo.len(), 1);
}

#[test]
fn passengers_desert_like_everyone_else() {
    let mut sim = strait();
    let cog = add(&mut sim, A, UnitKind::TransportCog, 70.5, 64.5);
    for _ in 0..6 {
        load(&mut sim, cog, UnitKind::Knight);
    }
    for _ in 0..240 {
        sim.civs[0].stock[Resource::Gold.index()] = 0.0;
        run(&mut sim, 1);
    }
    let left = unit(&sim, cog).cargo.len();
    assert!(left < 6, "{left} unpaid knights are still aboard");
}

#[test]
fn caravans_aboard_count_towards_the_limit() {
    let mut sim = strait();
    let hall = sim.buildings.iter().find(|b| b.owner == A && b.is_town()).unwrap().id;
    let cog = add(&mut sim, A, UnitKind::TransportCog, 70.5, 64.5);
    load(&mut sim, cog, UnitKind::Caravan);
    let train = Command::Train {
        building: hall,
        unit: UnitKind::Caravan,
    };
    assert_eq!(sim.command(A, &train), Err(Er::LimitReached));
}

#[test]
fn raider_camps_keep_to_the_mainland() {
    for seed in 1..=3 {
        let (mut sim, _) = world(seed);
        sim.cfg.raiders = true;
        for _ in 0..200 {
            sim.settle_camp();
            // Each one is cleared at once, which makes room for the next.
            let camps: Vec<PoiId> = (sim.pois.iter())
                .filter(|p| p.kind == PoiKind::RaiderCamp)
                .map(|p| p.id)
                .collect();
            for id in camps {
                let at = sim.pois.remove(id.0).unwrap().at;
                assert!(sim.land.joined(sim.starts[0], at), "seed {seed}: a camp at {at:?}");
            }
        }
    }
}

/// `cargo test --release -p hm-sim a_whole_fleet -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn a_whole_fleet_finds_its_beaches_quickly() {
    let mut sim = strait();
    let ships: Vec<UnitId> = (0..100)
        .map(|k| {
            let id = add(
                &mut sim,
                A,
                UnitKind::TransportCog,
                64.5 + (k % 10) as f32 * 3.0,
                8.5 + (k / 10) as f32 * 3.0,
            );
            load(&mut sim, id, UnitKind::Militia);
            id
        })
        .collect();
    let go = |ships: &[UnitId]| Command::Disembark {
        ships: ships.to_vec(),
        at: FAR,
        only: None,
    };
    let mut time = |ships: &[UnitId]| {
        let clock = std::time::Instant::now();
        for _ in 0..20 {
            sim.command(A, &go(ships)).unwrap();
        }
        clock.elapsed().as_secs_f64() / 20.0
    };
    let (one, all) = (time(&ships[..1]), time(&ships));
    println!("one ship {:.2} ms, a hundred {:.2} ms", one * 1e3, all * 1e3);
}
