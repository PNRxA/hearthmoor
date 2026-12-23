use super::*;
use hm_words::english;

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
                told += &english(&n.text);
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
    // Whoever comes later is a friend too, but it is a chain of two links.
    let before = trial(&sim, me).value;
    let third = found(&mut sim, "Third");
    assert_eq!(sim.relation(third, me), Relation::Allied);
    assert_eq!(sim.relation(third, seat), Relation::Allied);
    sim.fall(third);
    run(&mut sim, 2);
    assert!(sim.own(third).trial.is_none());
    assert!(trial(&sim, me).value >= before.min(6), "{:?}", trial(&sim, me));
    // If one of the two falls, nobody is left standing.
    sim.fall(seat);
    run(&mut sim, 2);
    assert_eq!(trial(&sim, me).value, 0);
    assert!(!trial(&sim, me).over && trial(&sim, seat).over);
}

fn contests() -> impl Iterator<Item = Scenario> {
    Scenario::ALL.iter().copied().filter(|s| !s.is_lesson())
}
fn news(sim: &mut Sim) -> String {
    let told = sim.drain_events().into_iter().filter_map(|e| match e {
        SimEvent::Notice(_, n) => Some(english(&n.text) + "\n"),
        _ => None,
    });
    told.collect()
}

#[test]
fn those_who_are_there_at_the_start_take_part() {
    for s in contests() {
        let (mut sim, me) = start(SimConfig::scenario(s));
        assert_eq!(sim.stage(), Some(Stage::Open));
        run(&mut sim, 90);
        let friend = found(&mut sim, "Friend");
        let two = s == Scenario::TwoHearths;
        assert_eq!(
            sim.own(friend).trial.is_none(),
            two,
            "{s:?}: only the kept town is the partner's"
        );
        run(&mut sim, 40);
        assert_eq!(sim.stage(), Some(if two { Stage::Open } else { Stage::Running }));
        let late = found(&mut sim, "Late");
        assert!(news(&mut sim).contains("no medal in it for you"), "{s:?}");
        run(&mut sim, 5);
        assert!(sim.own(late).trial.is_none(), "{s:?}");
        assert!(!sim.sworn_off(late, BuildingKind::Farm));
        assert!(!trial(&sim, me).over);
    }
}

#[test]
fn latecomers_are_in_nobodys_result() {
    for s in contests() {
        let (mut sim, me) = start(SimConfig::scenario(s));
        run(&mut sim, 3 * 60);
        let late = found(&mut sim, "Late");
        let c = usize::from(late.0);
        run(&mut sim, 1);
        let before = trial(&sim, me);
        // As much of everything as anybody could count.
        sim.civs[c].life.foreign_gold = 99_999.0;
        sim.civs[c].score.wealth = 99_999;
        sim.civs[c].pop = if s == Scenario::TwoHearths { 1 } else { 900 };
        let t = sim.trial.clone().expect("a scenario");
        assert_eq!(sim.tally(&t, usize::from(me.0)), before.value, "{s:?}");
        assert!(!sim.is_rival(&t, c));
        run(&mut sim, 1);
        assert!(!trial(&sim, me).beaten, "{s:?}");
    }
}

#[test]
fn a_throne_brings_no_medal() {
    let (mut sim, me) = start(SimConfig::scenario(Scenario::LastEmber));
    run(&mut sim, 60);
    let rival = CivId(0);
    sim.set_controller(rival, Controller::Human);
    run(&mut sim, 2);
    assert_eq!(sim.own(rival).trial, None);
    assert_eq!(trial(&sim, me).value, 5, "a rival stays a rival, whoever rules it");
}

/// Ends every run as if the bell had rung.
fn ring(sim: &mut Sim) {
    let now = sim.tick;
    let t = sim.trial.as_mut().expect("a scenario");
    t.runs.values_mut().for_each(|r| r.done = Some((None, now)));
    assert_eq!(sim.stage(), Some(Stage::Over));
}

#[test]
fn a_spent_scenario_is_an_ordinary_world() {
    for s in contests() {
        let (mut sim, me) = start(SimConfig::scenario(s));
        run(&mut sim, 5 * 60);
        ring(&mut sim);
        run(&mut sim, 1);
        let (before, season) = (trial(&sim, me), sim.season());
        sim.drain_events();
        let late = found(&mut sim, "Late");
        assert_eq!((sim.stage(), sim.season()), (Some(Stage::Over), season), "{s:?}");
        run(&mut sim, 5);
        assert_eq!(sim.own(late).trial, None);
        assert!(
            !sim.own(late).objectives.is_empty(),
            "{s:?}: a beginner gets a beginner's goals"
        );
        assert_eq!(trial(&sim, me), before);
        let told = news(&mut sim);
        assert!(
            !told.contains("medal") && !told.contains("thaw") && !told.contains("Attack"),
            "{told}"
        );
        assert!(!sim.sworn_off(me, BuildingKind::Farm), "an oath ends with its scenario");
        assert_eq!(sim.open_seat(), None);
    }
}

#[test]
fn no_truce_ends_that_never_was() {
    let mut sim = Sim::new(SimConfig {
        protection_ticks: 0,
        ai_civs: 1,
        ..SimConfig::default()
    });
    run(&mut sim, 5);
    found(&mut sim, ME);
    run(&mut sim, 5);
    assert!(!news(&mut sim).contains("protection has ended"));
}

#[test]
fn the_lesson_has_one_pupil() {
    let (mut sim, me) = start(SimConfig::scenario(Scenario::FirstHearth));
    let friend = CivId(0);
    assert!(!news(&mut sim).contains("60 minutes"), "raiders come sooner than that");
    run(&mut sim, 60);
    sim.set_controller(friend, Controller::Human);
    let guest = found(&mut sim, "Guest");
    assert_eq!((&sim.own(friend).trial, &sim.own(guest).trial), (&None, &None));
    assert!(sim.civs[usize::from(guest.0)].next_raid < u64::MAX);
    sim.introduce(me, friend);
    run(&mut sim, 2);
    assert!(sim.civs[usize::from(me.0)].knows(Tech::Trade));
    run(&mut sim, 22 * 60);
    assert_eq!((trial(&sim, me).waves, trial(&sim, me).value), (1, 1));
    assert!(!news(&mut sim).contains("protection has ended"));
    // Whoever loses everything may start over, and is taught again.
    sim.fall(me);
    let again = found(&mut sim, ME);
    assert!(sim.own(me).trial.is_none());
    assert_eq!((trial(&sim, again).waves, trial(&sim, again).value), (0, 0));
    sim.introduce(again, friend);
    run(&mut sim, 22 * 60);
    assert!(sim.civs[usize::from(again.0)].knows(Tech::Trade));
    assert_eq!((trial(&sim, again).waves, trial(&sim, again).value), (1, 1));
    assert!(sim.civs[usize::from(again.0)].next_raid < u64::MAX);
}

#[test]
fn an_ember_starts_last_and_works_harder() {
    let (mut sim, me) = start(SimConfig::scenario(Scenario::LastEmber));
    run(&mut sim, 1);
    let c = usize::from(me.0);
    assert_eq!(trial(&sim, me).value, 5);
    assert!(sim.civs[c].temp(TempKind::NothingToLose).is_some());
    assert!(sim.civs[c].tech_count() < sim.civs[0].tech_count());
    assert!(
        sim.own(me)
            .modifiers
            .iter()
            .any(|m| english(&m.0) == "Nothing left to lose")
    );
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
                assert!(!english(&n.text).contains("declared war"), "{}", n.text);
            }
        }
    }
    assert!(RaiderMight::Bold.bands() > 1.0 && RaiderMight::Bold.rest() < 1.0);
}
