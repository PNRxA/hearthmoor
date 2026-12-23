use crate::*;

#[test]
fn defs_line_up() {
    use BuildingKind as B;
    // Spot checks that table order matches enum order.
    assert_eq!(B::House.def().size, 2);
    assert!(matches!(B::Farm.def().site, Site::Fertile));
    assert_eq!(B::Mint.def().limit, 3);
    assert_eq!(B::Windmill.def().tech, Some(Tech::Milling));
    assert_eq!(B::Gate.def().tech, Some(Tech::Masonry));
    assert_eq!((B::Levee.def().size, B::Levee.def().radius), (1, 4.0));
    assert_eq!(B::ForesterLodge.def().tech, Some(Tech::Carpentry));
    assert_eq!(B::HuntingLodge.def().recipe.unwrap().outputs[1].0, Resource::Fiber);
    assert_eq!(
        (B::Cistern.def().radius, B::FireWatch.def().radius),
        (CISTERN_REACH, WATCH_REACH)
    );
    assert!(
        B::ALL
            .iter()
            .all(|b| b.is_wonder() == (b.index() >= B::GreatLibrary.index()))
    );
    assert_eq!(B::WorldTree.def().tech, Some(Tech::Enlightenment));
    assert_eq!(UnitKind::Knight.def().tech, Some(Tech::Chivalry));
    assert!(!UnitKind::Raider.def().trainable);
    assert_eq!(B::Shipyard.def().tech, Some(Tech::Sailing));
    assert_eq!(Tech::Shipbuilding.def().requires, [Tech::Sailing]);
    assert_eq!(Tech::Navigation.def().age, Age::Crown);
    assert_eq!(UnitKind::Frigate.def().tech, Some(Tech::Gunpowder));
    assert!(!UnitKind::PirateShip.def().trainable);
    // Everything a shipyard trains floats, and nothing else does.
    for u in UnitKind::ALL.iter().filter(|u| u.def().trainable) {
        assert_eq!(u.is_ship(), B::Shipyard.def().trains.contains(u), "{u:?}");
    }
}

#[test]
fn tech_tree_is_acyclic_and_ordered() {
    for t in Tech::ALL {
        for r in t.def().requires {
            assert!(r.def().age <= t.def().age, "{t:?} requires later {r:?}");
            assert!(r.index() < t.index() || r.def().age == t.def().age);
            let mut stack: Vec<Tech> = r.def().requires.to_vec();
            while let Some(x) = stack.pop() {
                assert_ne!(x, *t, "cycle at {t:?}");
                stack.extend(x.def().requires);
            }
        }
    }
}

#[test]
fn every_age_can_be_reached() {
    for age in Age::ALL {
        let earlier = Tech::ALL.iter().filter(|t| t.def().age < *age).count() as u32;
        assert!(
            earlier >= age.techs_needed(),
            "{age:?} needs more techs than exist before it"
        );
    }
}

#[test]
fn trainers_and_units_agree() {
    for u in UnitKind::ALL {
        let trained = BuildingKind::ALL.iter().any(|b| b.def().trains.contains(u));
        assert_eq!(trained, u.def().trainable, "{u:?}");
    }
}

#[test]
fn ids_are_unique() {
    let mut ids: Vec<_> = BuildingKind::every().map(|b| b.id()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), BuildingKind::COUNT);
}

#[test]
fn every_tenet_has_two_sides() {
    for t in Tenet::ALL {
        let d = t.def();
        let good = |e: &Effect| hm_words::english(&e.describe()).starts_with('+') != matches!(e, Effect::Upkeep(_));
        if d.effects.is_empty() {
            assert!(d.rule.contains(", but "), "{t:?} is all good");
        } else {
            assert!(d.effects.iter().any(good) && !d.effects.iter().all(good), "{t:?}");
        }
    }
}

#[test]
fn only_the_last_errand_is_done_at_home() {
    let (last, abroad) = Mission::ALL.split_last().unwrap();
    assert!(!last.abroad() && !last.def().harmful && abroad.iter().all(|m| m.abroad()));
    assert!(AGENT_LESSONS.is_sorted() && AGENT_NAMES.len() <= 256 && AGENT_QUIRKS.len() <= 256);
}
