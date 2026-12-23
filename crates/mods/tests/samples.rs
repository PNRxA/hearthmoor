//! What comes with the game is in order, can be played, and shows what the guide says it shows.

use hm_content::*;
use hm_mods::{Kind, Library, Loadout, MapFile, check, samples};
use hm_protocol::{Command, Ruler};
use hm_sim::*;

fn library() -> Library {
    // Nothing is there, so everything comes from the samples.
    Library::new("/nowhere/at/all")
}

fn founder(sim: &mut Sim) -> hm_protocol::CivId {
    let spec = CivSpec {
        name: "Player".into(),
        culture: Culture::Rivermark,
        controller: Controller::Human,
    };
    sim.spawn_civ(spec).expect("room for the player")
}

#[test]
fn everything_is_in_order() {
    let l = library();
    for kind in Kind::ALL {
        for e in l.list(kind) {
            assert_eq!(e.problems, Vec::<String>::new(), "{}", e.id);
            assert!(e.sample && !e.name.is_empty() && !e.about.is_empty(), "{e:?}");
        }
    }
    for id in samples::ids(Kind::Map) {
        let m = l.map(id).unwrap();
        assert_eq!(check::obstacle(&m), None, "{id}");
        let again = MapFile::read(id, m.write().as_bytes()).unwrap();
        assert_eq!(again, m, "{id} changes when it is written");
    }
}

/// Runs the example mod and scenario for half an hour with the computer in the player's place.
#[test]
fn the_example_scenario_can_be_played() {
    let l = library()
        .loadout(&["ferry_tales".into()], Some("lamplighters"), None)
        .unwrap();
    let _open = book::borrow(l.book().unwrap());
    let cfg = l.config(SimConfig::default());
    let mut sim = l.world(cfg);
    assert_eq!(sim.size(), (192, 144));
    let names: Vec<String> = sim.lobby().iter().map(|c| c.name.clone()).collect();
    assert_eq!(names[..2], ["Kettle Rock", "The Long Pier"]);
    let me = founder(&mut sim);
    // The first starting place was kept, although four realms had to settle before.
    assert_eq!(sim.capital(me), Some(l.map().unwrap().starts[0]));
    assert!(sim.own(me).known.contains(&Tech::Sailing));
    sim.set_controller(me, Controller::Ai);
    let mut said = Vec::new();
    for _ in 0..41 * 60 * TICKS_PER_SECOND {
        sim.step();
        for e in sim.drain_events() {
            if let SimEvent::Notice(Audience::Civ(c), n) = e
                && c == me
            {
                said.push(n.text);
            }
        }
    }
    let heard = |t: &str| said.iter().any(|s| s.contains(t));
    assert!(heard("The first lantern is lit"), "{said:?}");
    assert!(heard("The lantern on the next island has gone out"));
    let t = sim.own(me).trial.unwrap();
    assert!(t.over && t.value > 0, "{t:?}");
    // And it can be kept and taken up again with the same book, but with no other.
    let bytes = sim.save();
    assert!(Sim::load(&bytes).is_ok());
    let _closed = book::borrow(None);
    assert!(matches!(Sim::load(&bytes), Err(LoadError::OtherMods)));
}

/// Two worlds with different mods, side by side on two threads and in turns on one, are what each of them is alone.
#[test]
fn two_worlds_two_books() {
    fn run(l: &Loadout, minutes: u32) -> (Vec<u8>, f32) {
        let _open = book::borrow(l.book().unwrap());
        let mut sim = l.world(SimConfig {
            width: 128,
            height: 128,
            ai_civs: 3,
            ..Default::default()
        });
        for _ in 0..minutes * 60 * TICKS_PER_SECOND {
            sim.step();
        }
        (sim.save(), BuildingKind::Well.def().cost[0].1)
    }
    let with = library().loadout(&["ferry_tales".into()], None, None).unwrap();
    let without = Loadout::default();
    let alone = (run(&with, 6), run(&without, 6));
    let together = std::thread::scope(|s| {
        let a = s.spawn(|| run(&with, 6));
        let b = s.spawn(|| run(&without, 6));
        (a.join().unwrap(), b.join().unwrap())
    });
    assert!(alone == together, "a world has seen the other's book");
    assert_ne!(alone.0.1, alone.1.1);
    // In turns.
    let books = [with.book().unwrap(), None];
    let mut sims: Vec<Sim> = (books.iter())
        .map(|b| {
            let _open = book::borrow(*b);
            Sim::new(SimConfig {
                width: 128,
                height: 128,
                ai_civs: 3,
                ..Default::default()
            })
        })
        .collect();
    for _ in 0..6 * 60 * TICKS_PER_SECOND {
        for (b, sim) in books.iter().zip(&mut sims) {
            let _open = book::borrow(*b);
            sim.step();
        }
    }
    assert!(sims[0].save() == alone.0.0 && sims[1].save() == alone.1.0);
}

#[test]
#[should_panic(expected = "another book is open")]
fn a_world_refuses_to_run_with_another_book() {
    let l = library().loadout(&["ferry_tales".into()], None, None).unwrap();
    let mut sim = Sim::new(SimConfig::default());
    let _open = book::borrow(l.book().unwrap());
    sim.step();
}

/// An added building is built, works, serves and trains, and one that does not exist is refused.
#[test]
fn added_things_work() {
    let l = library()
        .loadout(&["ferry_tales".into()], None, Some("four_rivers"))
        .unwrap();
    let _open = book::borrow(l.book().unwrap());
    let named = |n: &str| BuildingKind::in_play().find(|k| k.name() == n).unwrap();
    let (bakery, boathouse) = (named("Ferry Bakery"), named("Ferry Boathouse"));
    assert!(bakery.is_spare() && UnitKind::Added1.exists() && !UnitKind::Added2.exists());
    let mut sim = l.world(SimConfig {
        ai_civs: 3,
        ..Default::default()
    });
    let me = founder(&mut sim);
    let at = sim.capital(me).unwrap();
    for kind in [BuildingKind::Added8, BuildingKind::Added3] {
        let refused = sim.command(me, &Command::Build { kind, at });
        assert_eq!(refused, Err(hm_protocol::CommandError::Invalid));
    }
    assert!(boathouse.def().trains == [UnitKind::Added1]);
    // Computer realms put up bakeries once they can.
    let mut built = false;
    for _ in 0..80 * 60 {
        for _ in 0..TICKS_PER_SECOND {
            sim.step();
        }
        sim.drain_events();
        let others = (0..sim.lobby().len() as u16).map(hm_protocol::CivId);
        built = others.filter(|c| *c != me).any(|c| {
            let all = sim.buildings_for(c);
            all.iter()
                .any(|b| b.owner == c && b.kind == bakery && b.state == hm_protocol::BuildingState::Working)
        });
        if built {
            break;
        }
    }
    assert!(built, "nobody has built a bakery");
    assert!(sim.lobby().iter().any(|c| c.ruler == Ruler::Ai));
}

#[test]
fn stories_say_what_they_do() {
    let l = library().loadout(&["ferry_tales".into()], None, None).unwrap();
    let _open = book::borrow(l.book().unwrap());
    let hints = |name: &str| -> Vec<String> {
        let d = Dilemma::in_play().find(|d| d.name() == name).unwrap();
        d.def().options.iter().map(|o| hm_words::english(o.1)).collect()
    };
    assert_eq!(
        hints("The Ferryman's Purse"),
        [
            "-40 wood, -25 gold, +3 happiness, +10% trade income for 12 minutes, This may have a sequel",
            "+30 gold, -8% trade income for 6 minutes"
        ]
    );
    assert_eq!(
        hints("What the Ferryman Knew")[1],
        "50% chance: +90 gold. Otherwise: Raiders come for you"
    );
    assert!(Dilemma::OldTree.def().text.contains("road to the ferry"));
    assert!(Culture::Rivermark.names().women.contains(&"Oarlind"));
}

#[test]
fn there_is_no_twentieth_place() {
    let with = |marks: &str| {
        let text = format!(
            "format = 1\nname = \"Ranks\"\n[contest]\ncounts = \"rank\"\nkind = \"at_the_bell\"\nminutes = 30\nmarks = {marks}\n"
        );
        let s = hm_mods::scenario::Source::read("ranks.toml", text.as_bytes()).unwrap();
        library().gather(Vec::new(), Some(s), None)
    };
    assert!(with("[16, 2, 1]").is_ok());
    let bad = with("[20, 10, 5]").err().unwrap();
    assert!(bad.iter().any(|p| p.field.contains("marks")), "{bad:?}");
}
