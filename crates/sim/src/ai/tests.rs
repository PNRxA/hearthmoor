use super::*;
use crate::{CivSpec, Controller, SimConfig};

fn world(seed: u64, ai_civs: u16) -> Sim {
    Sim::new(SimConfig {
        seed,
        width: 160,
        height: 160,
        ai_civs,
        ..Default::default()
    })
}

fn run(sim: &mut Sim, minutes: u64) {
    for _ in 0..minutes * MINUTE {
        sim.step();
        sim.drain_events();
    }
}

/// Lets `ruler` act for a human-controlled civ and returns every order with its outcome.
fn rule(sim: &mut Sim, civ: CivId, steward: bool, minutes: u64) -> Vec<(Command, Result<(), CommandError>)> {
    let mut memory = Memory::default();
    let mut log = Vec::new();
    for t in 0..minutes * MINUTE {
        sim.step();
        if t % 20 == 0 {
            let orders = think(sim, civ, steward, &mut memory);
            assert!(orders.len() <= 14, "too many orders at once: {orders:?}");
            for order in orders {
                let result = sim.command(civ, &order);
                log.push((order, result));
            }
        }
    }
    log
}

fn human(sim: &mut Sim) -> CivId {
    let spec = CivSpec {
        name: "Test".into(),
        culture: Culture::Aldermoor,
        controller: Controller::Human,
    };
    sim.spawn_civ(spec).expect("room")
}

#[test]
fn realms_grow() {
    let mut sim = world(3, 3);
    run(&mut sim, 25);
    for c in 0..3 {
        let own = sim.own(CivId(c));
        assert!(own.population >= 40, "civ {c} has only {} people", own.population);
        assert!(own.known.len() >= 6, "civ {c} knows only {:?}", own.known);
        assert!(own.happiness > 35.0);
        let mine: Vec<_> = sim
            .buildings_for(CivId(c))
            .into_iter()
            .filter(|b| b.owner == CivId(c))
            .collect();
        for kind in [
            BuildingKind::House,
            BuildingKind::LumberCamp,
            BuildingKind::Well,
            BuildingKind::Shrine,
        ] {
            assert!(mine.iter().any(|b| b.kind == kind), "civ {c} never built a {kind:?}");
        }
    }
}

#[test]
fn orders_are_mostly_sensible() {
    let mut sim = world(5, 1);
    let civ = human(&mut sim);
    let log = rule(&mut sim, civ, false, 20);
    let refused = log.iter().filter(|l| l.1.is_err()).count();
    assert!(log.len() > 40);
    assert!(refused * 12 < log.len(), "{refused} of {} orders refused", log.len());
}

#[test]
fn same_world_same_decisions() {
    let play = || {
        let mut sim = world(9, 2);
        run(&mut sim, 6);
        sim.save()
    };
    assert!(play() == play());
}

#[test]
fn stewards_are_conservative() {
    let mut sim = world(4, 2);
    let civ = human(&mut sim);
    rule(&mut sim, civ, false, 12);
    let before = sim.own(civ);
    let log = rule(&mut sim, civ, true, 15);
    for (order, _) in &log {
        let bold = matches!(
            order,
            Command::DeclareWar { .. }
                | Command::BreakPact { .. }
                | Command::FoundTown { .. }
                | Command::Demolish { .. }
                | Command::RemoveRoad { .. }
                | Command::Disband { .. }
                | Command::SendGift { .. }
                | Command::Respond { accept: false, .. }
                | Command::Train {
                    unit: UnitKind::Settler,
                    ..
                }
        );
        let pact = matches!(order, Command::Propose { deal, .. } if *deal != Deal::Peace);
        assert!(!bold && !pact, "a steward ordered {order:?}");
    }
    let after = sim.own(civ);
    assert!(after.population * 4 >= before.population * 3);
    assert!(after.stock[Resource::Food.index()] > 0.0);
}

#[test]
fn streets_stay_clear() {
    let mut sim = world(6, 1);
    run(&mut sim, 15);
    let me = CivId(0);
    let mut memory = Memory::default();
    let mind = Mind::new(&sim, me, false, &mut memory).unwrap();
    for b in mind.mine.iter().filter(|b| matches!(b.kind.def().site, Site::Any)) {
        for (x, y) in square(b.kind, b.at) {
            let nearest = mind
                .towns
                .iter()
                .min_by(|a, c| {
                    let p = center(b.kind, b.at);
                    a.center.dist(p).total_cmp(&c.center.dist(p))
                })
                .unwrap();
            assert!(!nearest.street(x, y), "{:?} stands on a street", b.kind);
        }
    }
}

#[test]
fn fair_swaps_only() {
    let mut sim = world(8, 1);
    run(&mut sim, 5);
    let mut memory = Memory::default();
    let mind = Mind::new(&sim, CivId(0), false, &mut memory).unwrap();
    // Three gold for every wood is a bargain; the reverse is robbery.
    let (gold, wood) = ((Resource::Gold, 60), (Resource::Wood, 20));
    assert!(mind.worth(&[gold]) > mind.worth(&[wood]) * 1.2);
    assert!(!mind.can_spare(&[(Resource::Food, 100_000)]));
}

#[test]
fn unknown_or_fallen_civs_do_nothing() {
    let sim = world(2, 1);
    let mut memory = Memory::default();
    assert!(think(&sim, CivId(77), false, &mut memory).is_empty());
    assert!(think(&sim, CivId(77), true, &mut memory).is_empty());
}
