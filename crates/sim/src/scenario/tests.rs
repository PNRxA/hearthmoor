use super::*;

const ME: &str = "Player";

fn start(cfg: SimConfig) -> (Sim, CivId) {
    let mut sim = Sim::new(cfg);
    let me = found(&mut sim, ME);
    (sim, me)
}
fn found(sim: &mut Sim, name: &str) -> CivId {
    let spec = CivSpec {
        name: name.into(),
        culture: Culture::Aldermoor,
        controller: Controller::Human,
    };
    sim.spawn_civ(spec).expect("room for one more")
}
fn run(sim: &mut Sim, secs: u64) {
    for _ in 0..secs * ECON_TICKS {
        sim.step();
    }
}
fn trial(sim: &Sim, civ: CivId) -> TrialView {
    sim.own(civ).trial.expect("a scenario")
}

/// The computer rules in the player's place. If it can do it, so can you.
#[test]
fn a_ruler_who_tries_earns_a_medal() {
    for s in Scenario::ALL.iter().filter(|s| s.def().contest.is_some()) {
        let (mut sim, me) = start(SimConfig::scenario(*s));
        sim.set_controller(me, Controller::Ai);
        for _ in 0..61 * 60 {
            run(&mut sim, 1);
            sim.drain_events();
            if trial(&sim, me).over {
                break;
            }
        }
        let end = trial(&sim, me);
        assert!(end.over, "{s:?} takes more than an hour");
        assert!(end.medal.is_some(), "{s:?}: {end:?}");
        assert!(
            end.elapsed as u64 >= 15 * MINUTE,
            "{s:?} is over before it began: {end:?}"
        );
        run(&mut sim, 2);
        assert!(
            !sim.own(me).objectives.is_empty(),
            "{s:?}: the world goes on with new goals"
        );
    }
}

#[test]
fn a_ruler_who_does_nothing_earns_none() {
    for s in [Scenario::HighWalls, Scenario::Ploughless, Scenario::LongWinter] {
        let (mut sim, me) = start(SimConfig::scenario(s));
        while !trial(&sim, me).over {
            run(&mut sim, 5);
        }
        assert_eq!(trial(&sim, me).medal, None, "{s:?}");
    }
}

#[test]
fn medals_are_worth_what_the_table_says() {
    use Medal::*;
    let people = |n| worth(Tally::People, [45, 75, 105], n);
    assert_eq!(
        [people(44), people(45), people(104), people(105)],
        [None, Some(Bronze), Some(Silver), Some(Gold)]
    );
    let place = |n| worth(Tally::Rank, [4, 2, 1], n);
    assert_eq!(
        [place(5), place(4), place(3), place(2), place(1)],
        [None, Some(Bronze), Some(Bronze), Some(Silver), Some(Gold)]
    );
    let race = |min: u64, beaten| race_worth([50, 36, 26], min * MINUTE, beaten);
    assert_eq!(
        [race(26, false), race(27, false), race(51, false)],
        [Some(Gold), Some(Silver), None]
    );
    assert_eq!(
        [race(26, true), race(30, true), race(50, true), race(51, true)],
        [Some(Silver), Some(Bronze), Some(Bronze), None]
    );
    for s in Scenario::ALL {
        let d = s.def();
        let [b, _, g] = d.marks();
        assert!(d.contest.is_none() || b != g, "{s:?}");
        assert!(d.contest.is_some() || s.is_lesson());
        for text in [d.tagline, d.setup, d.goal, d.twist] {
            assert!(
                !text.is_empty() && !text.contains('\u{2014}') && !text.contains("  "),
                "{text}"
            );
        }
        assert!(
            !d.is_race() || d.minutes == b,
            "{s:?}: the clock stops with the last medal"
        );
    }
}

#[test]
fn the_clock_waits_for_somebody() {
    let mut sim = Sim::new(SimConfig::scenario(Scenario::LongWinter));
    assert!(sim.waiting());
    run(&mut sim, 30);
    let me = found(&mut sim, ME);
    assert!(!sim.waiting());
    run(&mut sim, 10);
    assert_eq!(trial(&sim, me).elapsed as u64, 10 * ECON_TICKS);
    assert!(!Sim::new(SimConfig::default()).waiting());
}

#[test]
fn winter_stays_until_the_bell() {
    let (mut sim, me) = start(SimConfig::scenario(Scenario::LongWinter));
    let minutes = u64::from(Scenario::LongWinter.def().minutes);
    let mut told = String::new();
    for _ in 0..minutes * 60 - 5 {
        assert_eq!(sim.world_info().season, Season::Winter);
        run(&mut sim, 1);
        for e in sim.drain_events() {
            if let SimEvent::Notice(_, n) = e {
                told += &n.text;
            }
        }
    }
    assert!(told.contains("The calendar is under the snow"));
    run(&mut sim, 10);
    assert!(trial(&sim, me).over);
    assert_ne!(sim.world_info().season, Season::Winter);
}

#[test]
fn an_oath_binds_only_the_founder() {
    let (mut sim, me) = start(SimConfig::scenario(Scenario::Ploughless));
    sim.learn(usize::from(me.0), Tech::Agriculture, true);
    sim.learn(0, Tech::Agriculture, true);
    let at = sim.capital(me).expect("a town");
    let farm = |sim: &Sim, civ| sim.check_build(civ, BuildingKind::Farm, at);
    assert_eq!(farm(&sim, me), Err(CommandError::Sworn));
    assert_ne!(farm(&sim, CivId(0)), Err(CommandError::Sworn));
}

#[test]
fn a_garrison_starts_behind_its_wall() {
    let (sim, me) = start(SimConfig::scenario(Scenario::HighWalls));
    let count = |k| {
        sim.buildings
            .iter()
            .filter(|b| b.owner == me && b.kind == k && b.done)
            .count()
    };
    assert!(count(BuildingKind::Wall) > 40);
    assert!(count(BuildingKind::Gate) >= 2, "{} gates", count(BuildingKind::Gate));
    assert!(count(BuildingKind::Barracks) == 1 && count(BuildingKind::ArcheryRange) == 1);
    // Outlaws have to come through it.
    let hall = sim.capital(me).expect("a town").center();
    let out = Pos::new(hall.x + 20.0, hall.y);
    if let Some(out) = sim.open_spot(None, out) {
        let end = sim
            .path_for(None, out, hall, units::PATH_NODES)
            .and_then(|p| p.last().copied());
        assert!(end.is_none_or(|e| e.dist(hall) > 8.0), "a hole in the wall");
    }
}

#[test]
fn friends_share_a_league() {
    let (mut sim, me) = start(SimConfig::scenario(Scenario::TwoHearths));
    let seat = sim.open_seat().expect("a town for a friend");
    assert_eq!(sim.relation(me, seat), Relation::Allied);
    assert!(sim.civs[usize::from(seat.0)].pop < sim.civs[usize::from(me.0)].pop);
    assert!(sim.civs[usize::from(seat.0)].temp(TempKind::Mud).is_some());
    run(&mut sim, 5);
    let seen = trial(&sim, me);
    assert_eq!(seen.value, sim.civs[usize::from(seat.0)].pop, "the smaller one counts");
    assert_eq!(seen.other.map(|o| o.1), Some(seen.value));
    assert_eq!(sim.own(seat).trial, None, "the computer plays for no medal");
    sim.set_controller(seat, Controller::Human);
    assert_eq!(sim.open_seat(), None);
    run(&mut sim, 2);
    assert_eq!(trial(&sim, seat).value, trial(&sim, me).value);
    // A third one founds a town of their own and is just as welcome.
    let third = found(&mut sim, "Third");
    assert_eq!(sim.relation(third, me), Relation::Allied);
    assert_eq!(sim.relation(third, seat), Relation::Allied);
    // If one falls, nobody is left standing.
    sim.fall(third);
    run(&mut sim, 2);
    assert_eq!(trial(&sim, me).value, 0);
}

#[test]
fn an_ember_starts_last_and_works_harder() {
    let (mut sim, me) = start(SimConfig::scenario(Scenario::LastEmber));
    run(&mut sim, 30);
    let c = usize::from(me.0);
    assert_eq!(trial(&sim, me).value, 5);
    assert!(sim.civs[c].temp(TempKind::NothingToLose).is_some());
    assert!(sim.civs[c].tech_count() < sim.civs[0].tech_count());
    assert!(sim.own(me).modifiers.iter().any(|m| m.0 == "Nothing left to lose"));
}

#[test]
fn a_scenario_survives_a_save() {
    for s in Scenario::ALL {
        let (mut sim, me) = start(SimConfig::scenario(*s));
        sim.set_controller(me, Controller::Ai);
        run(&mut sim, 5 * 60);
        let mut copy = Sim::load(&sim.save()).expect("a good save");
        assert_eq!(copy.scenario(), Some(*s));
        for sim in [&mut sim, &mut copy] {
            run(sim, 60);
        }
        assert_eq!(copy.own(me), sim.own(me), "{s:?}");
        assert!(trial(&copy, me).elapsed as u64 >= 6 * MINUTE);
    }
}

#[test]
fn the_guided_game_goes_as_the_adviser_says() {
    let (mut sim, me) = start(SimConfig::scenario(Scenario::FirstHearth));
    let (c, friend) = (usize::from(me.0), CivId(0));
    assert!(!sim.own(me).objectives.is_empty(), "lessons are on");
    run(&mut sim, 30);
    assert!(!sim.civs[c].knows(Tech::Trade));
    sim.introduce(me, friend);
    run(&mut sim, 2);
    assert!(sim.civs[c].knows(Tech::Trade), "the neighbour shares what they know");
    run(&mut sim, 200);
    assert_eq!(
        trial(&sim, me).waves,
        0,
        "nobody comes before there is somebody to meet them"
    );
    let door = sim.capital(me).expect("a town").center();
    for _ in 0..2 {
        let at = sim
            .open_spot(Some(me), Pos::new(door.x, door.y + 3.0))
            .expect("open ground");
        sim.add_unit(UnitKind::Militia, Some(me), at);
    }
    run(&mut sim, 2);
    assert_eq!((trial(&sim, me).waves, sim.raiding(me)), (1, 1));
    run(&mut sim, 10);
    assert_eq!(sim.raiding(me), 1, "they mean it");
    run(&mut sim, 5 * 60);
    assert_eq!(
        trial(&sim, me).value,
        1,
        "it is over in a few minutes, one way or another"
    );
    assert!(sim.civs[c].next_raid < u64::MAX && !trial(&sim, me).over);
    assert_eq!(sim.relation(me, friend), Relation::Neutral);
}

#[test]
fn realms_keep_the_pace_of_their_world() {
    let mut people = Vec::new();
    for pace in Pace::ALL {
        let beats: u32 = (0..12).map(|n| pace.beats(n)).sum();
        assert_eq!(beats as f32, 12.0 * pace.rate());
        let (mut sim, me) = start(SimConfig {
            seed: 3,
            width: 160,
            height: 160,
            ai_civs: 0,
            rules: Rules {
                pace: *pace,
                ..Rules::default()
            },
            ..SimConfig::default()
        });
        sim.set_controller(me, Controller::Ai);
        run(&mut sim, 12 * 60);
        let own = sim.own(me);
        people.push(own.score.total());
    }
    assert!(people[0] < people[1] && people[1] < people[2], "{people:?}");
}

#[test]
fn everyone_starts_in_the_chosen_age() {
    for age in Age::ALL {
        let (sim, me) = start(SimConfig {
            seed: 3,
            width: 160,
            height: 160,
            ai_civs: 2,
            rules: Rules {
                age: *age,
                ..Rules::default()
            },
            ..SimConfig::default()
        });
        for c in &sim.civs {
            assert_eq!(c.age, *age, "{}", c.name);
        }
        let own = sim.own(me);
        assert!(
            own.population <= own.housing,
            "{age:?}: {} in {}",
            own.population,
            own.housing
        );
    }
}

#[test]
fn gentle_rivals_keep_the_peace_and_raiders_vary() {
    let calm = Rules {
        temperament: Temperament::Gentle,
        might: RaiderMight::Timid,
        ..Rules::default()
    };
    let (mut sim, _) = start(SimConfig {
        seed: 6,
        width: 160,
        height: 160,
        ai_civs: 4,
        rules: calm,
        ..SimConfig::default()
    });
    for _ in 0..50 * 60 {
        run(&mut sim, 1);
        for e in sim.drain_events() {
            if let SimEvent::Notice(_, n) = e {
                assert!(!n.text.contains("declared war"), "{}", n.text);
            }
        }
    }
    assert!(RaiderMight::Bold.bands() > 1.0 && RaiderMight::Bold.rest() < 1.0);
}
