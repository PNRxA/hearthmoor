//! Walks through a town and talks to people: who lives there, what they think, and what the gazette says. For reading
//! the texts in `crates/content/src/folk` as players get to see them.
//!
//! `cargo run --release -p hm-sim --example folk -- [seed] [minutes] [people] [every n minutes]`

use hm_content::*;
use hm_protocol::*;
use hm_sim::*;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;

fn main() {
    let arg = |n: usize, d: u64| std::env::args().nth(n).and_then(|a| a.parse().ok()).unwrap_or(d);
    let (seed, minutes, people, every) = (arg(1, 1), arg(2, 60), arg(3, 8), arg(4, u64::MAX));
    let mut sim = Sim::new(SimConfig {
        seed,
        ai_civs: 4,
        ..Default::default()
    });
    let me = CivId(0);
    for t in 1..=minutes * MINUTE {
        sim.step();
        // Computer realms print nothing, so somebody has to be there for the end of a season.
        if t % TICKS_PER_SEASON > TICKS_PER_SEASON - 50 || t % TICKS_PER_SEASON < 60 {
            sim.set_controller(me, Controller::Steward);
        } else {
            sim.set_controller(me, Controller::Ai);
        }
        for e in sim.drain_events() {
            if let SimEvent::Notice(Audience::Civ(c), n) = e
                && c == me
                && every < u64::MAX
            {
                println!("{:>6.1} min  {}", t as f64 / MINUTE as f64, n.text);
            }
        }
        if t % MINUTE == 0 && (t / MINUTE).is_multiple_of(every) {
            show(&sim, me, people);
        }
    }
    show(&sim, me, people);
    for g in sim.folk_view(me).gazettes {
        println!("\n=== {} === no. {} === {}", g.name, g.issue, g.motto);
        for (head, body) in g.stories {
            println!("  ## {head}\n     {body}");
        }
        for line in g.small.iter().chain(&g.register) {
            println!("  * {line}");
        }
        println!("  \u{201c}{}\u{201d}", g.letter);
        for line in &g.ads {
            println!("  - {line}");
        }
        println!("  {}", g.weather);
    }
}

fn show(sim: &Sim, me: CivId, people: u64) {
    let v = sim.folk_view(me);
    let own = sim.own(me);
    println!(
        "\n{} people: {} children, {} elderly, {} couples, {} away; happiness {:.0}",
        own.population, v.children, v.elders, v.couples, v.away, own.happiness
    );
    for n in &v.notables {
        let fame: Vec<&str> = n.fame.iter().map(|f| f.name()).collect();
        println!("  * {}, {}: {}. {}", n.name, n.age, fame.join(", "), n.latest);
    }
    for s in v.stones.iter().filter(|s| s.ours) {
        println!("  + {} ({}), {}: \"{}\"", s.name, s.age, s.title, s.words);
    }
    for b in &v.bonds {
        let what = if b.feud { "against" } else { "with" };
        println!("  = {} {what} {}, over {}", b.families[0], b.families[1], b.cause);
    }
    let homes: Vec<BuildingId> = (sim.buildings_for(me).iter())
        .filter(|b| b.owner == me && b.kind == BuildingKind::House)
        .map(|b| b.id)
        .collect();
    for i in 0..people as usize {
        let Some(h) = homes.get(i * 7 % homes.len().max(1)) else {
            return;
        };
        let there = sim.folk_places(me, &[*h]);
        let Some(p) = there.first().and_then(|p| p.people.get(i % p.people.len().max(1))) else {
            continue;
        };
        let Some(p) = sim.person(me, p.id) else { continue };
        let Some(d) = p.detail else { continue };
        println!("\n{}, {}. {}. {}. {}", p.name, p.age, d.nature.name(), d.job, d.address);
        println!("  \u{201c}{}\u{201d}", d.thought);
        for k in d.kin.iter().take(6) {
            println!("  {:?}: {}, {}", k.tie, k.name, k.age);
        }
        for t in &d.tale {
            let (year, day) = (t.tick / TICKS_PER_YEAR + 1, t.tick % TICKS_PER_YEAR / TICKS_PER_SEASON);
            println!("  {} of year {year}: {}", Season::ALL[day as usize].name(), t.text);
        }
    }
}
