use hm_content::*;
use hm_sim::*;

fn world() -> Sim {
    let mut sim = Sim::new(SimConfig {
        seed: 7,
        width: 128,
        height: 128,
        ai_civs: 3,
        raiders: true,
        protection_ticks: 1200,
        ..Default::default()
    });
    sim.spawn_civ(CivSpec {
        name: "Tester".into(),
        culture: Culture::Starfall,
        controller: Controller::Steward,
    });
    sim
}

fn run(sim: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        sim.step();
        sim.drain_events();
    }
}

#[test]
fn same_seed_same_world() {
    let (mut a, mut b) = (world(), world());
    run(&mut a, 3000);
    run(&mut b, 3000);
    assert!(a.save() == b.save());
}

/// Saves at awkward moments, between the staggered updates, and checks that nothing drifts.
#[test]
fn a_loaded_world_continues_identically() {
    let mut a = world();
    for ticks in [1, 6, 1493, 3007, 4500] {
        run(&mut a, ticks);
        let bytes = a.save();
        let mut b = Sim::load(&bytes).expect("a fresh save loads");
        assert!(b.save() == bytes, "round trip at tick {}", a.tick());
        run(&mut b, 1200);
        run(&mut a, 1200);
        assert!(a.save() == b.save(), "diverged by tick {}", a.tick());
    }
}

#[test]
fn damaged_saves_are_refused_without_panic() {
    let mut a = world();
    run(&mut a, 300);
    let good = a.save();
    assert!(matches!(Sim::load(b"hello"), Err(LoadError::NotASave)));
    assert!(matches!(Sim::load(b"HMSV"), Err(LoadError::NotASave)));
    let mut old = good.clone();
    old[4] ^= 0xff;
    let error = Sim::load(&old).err().expect("another version is refused");
    assert!(matches!(error, LoadError::Version { .. }));
    assert!(hm_words::english(&error.to_string()).contains("made by a different version of Hearthmoor"));
    for cut in (8..good.len()).step_by(good.len() / 60) {
        assert!(Sim::load(&good[..cut]).is_err());
    }
    // Flipped bytes may go unnoticed, but must never bring the loader down.
    for i in 0..60 {
        let mut bad = good.clone();
        let at = 8 + (i * 7919 * 13) % (bad.len() - 8);
        bad[at] ^= 1 << (i % 8);
        if let Ok(s) = Sim::load(&bad) {
            s.world_info();
        }
    }
}
