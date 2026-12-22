//! Times a crowded world: 16 realms, about a thousand buildings and hundreds of units, partly at war.
//!
//! `cargo run --release -p hm-sim --example stress`

use hm_content::*;
use hm_protocol::*;
use hm_sim::*;
use std::time::Instant;

fn main() {
    let mut sim = Sim::new(SimConfig {
        seed: 3,
        ai_civs: 16,
        protection_ticks: 0,
        ..Default::default()
    });
    let civs = sim.lobby().len() as u16;
    let minute = 60 * TICKS_PER_SECOND;
    for m in 1..=80 {
        let (mut total, mut worst) = (0.0, 0.0f64);
        for _ in 0..minute {
            let t = Instant::now();
            sim.step();
            let ms = t.elapsed().as_secs_f64() * 1e3;
            total += ms;
            worst = worst.max(ms);
        }
        sim.drain_events();
        if m % 10 > 0 {
            continue;
        }
        let t = Instant::now();
        let (mut buildings, mut units, mut seen) = (0, 0, 0);
        for c in (0..civs).map(CivId) {
            let b = sim.buildings_for(c);
            buildings += b.iter().filter(|b| b.owner == c).count();
            let u = sim.units_for(c);
            units += u.iter().filter(|u| u.owner == Some(c)).count();
            seen += b.len() + u.len() + sim.pois_for(c).len() + sim.civs_for(c).len();
            seen += sim.own(c).known.len();
        }
        let views = t.elapsed().as_secs_f64() * 1e3;
        let living = sim.lobby().len();
        println!(
            "{m:>3} min: {living} realms, {buildings} buildings, {units} units; step {:.2} ms (worst {worst:.1}); \
             all views {views:.2} ms ({seen} items)",
            total / f64::from(minute),
        );
    }
}
