//! Lets the computer play the scenarios and prints how it fared, to tune worlds and medals.
//!
//! `cargo run --release -p hm-sim --example scenario -- [id or all] [seeds to try from the table's own, default 1] [verbose: 1]`

use hm_content::*;
use hm_protocol::*;
use hm_sim::*;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;

fn main() {
    let arg = |n: usize| std::env::args().nth(n);
    let which = arg(1).unwrap_or("all".into());
    let seeds: u64 = arg(2).and_then(|a| a.parse().ok()).unwrap_or(1);
    let talk = arg(3).is_some();
    for s in Scenario::ALL.iter().filter(|s| which == "all" || which == s.id()) {
        for k in 0..seeds {
            for culture in [Culture::Aldermoor, Culture::Rivermark, Culture::Ironhold] {
                play(*s, k, culture, talk);
            }
        }
    }
}

fn play(s: Scenario, k: u64, culture: Culture, talk: bool) {
    let cfg = SimConfig::scenario(s);
    let mut sim = Sim::new(SimConfig {
        seed: cfg.seed + k,
        ..cfg
    });
    let me = sim
        .spawn_civ(CivSpec {
            name: "Player".into(),
            culture,
            controller: Controller::Human,
        })
        .expect("room for the player");
    sim.set_controller(me, Controller::Ai);
    let minutes = if s.def().minutes > 0 {
        u64::from(s.def().minutes) + 1
    } else {
        40
    };
    let mut course = String::new();
    for t in 1..=minutes * MINUTE {
        sim.step();
        for e in sim.drain_events() {
            if let SimEvent::Notice(who, n) = e
                && talk
                && (who == Audience::Civ(me) || n.kind == NoticeKind::Epic)
            {
                println!("{:>5.1}  {}", t as f64 / MINUTE as f64, n.text);
            }
        }
        let v = sim.own(me).trial.expect("a scenario");
        if t.is_multiple_of(5 * MINUTE) {
            course += &format!(" {}", v.value);
        }
        if v.over || t == minutes * MINUTE {
            let o = sim.own(me);
            println!(
                "{:<13} seed {:>2} {:<10} {:>5.1} min  value {:>4}  {:?}  beaten {}  other {:?}  pop {} score {} |{course}",
                s.id(),
                cfg.seed + k,
                culture.name(),
                f64::from(v.elapsed) / MINUTE as f64,
                v.value,
                v.medal,
                v.beaten,
                v.other,
                o.population,
                o.score.total(),
            );
            return;
        }
    }
}
