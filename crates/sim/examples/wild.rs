//! What the wild does to a world without players: how often each danger strikes, what it costs, and how much of it goes
//! over the wire.
//!
//! `cargo run --release -p hm-sim --example wild -- [seed] [minutes] [ai civs] [gentle|normal|harsh|off]`

use hm_content::*;
use hm_protocol::*;
use hm_sim::*;
use std::collections::BTreeMap;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;

fn main() {
    let arg = |n: usize| std::env::args().nth(n);
    let num = |n: usize, d: u64| arg(n).and_then(|a| a.parse().ok()).unwrap_or(d);
    let (seed, minutes, ai) = (num(1, 10), num(2, 200), num(3, 5) as u16);
    let wildness = arg(4).map_or(Some(Wildness::Normal), |w| Wildness::from_id(&w));
    let mut sim = Sim::new(SimConfig {
        seed,
        ai_civs: ai,
        rules: Rules {
            wildness,
            ..Rules::default()
        },
        ..Default::default()
    });
    let mut seen: BTreeMap<u32, (Hazard, u32)> = BTreeMap::new();
    let mut struck: BTreeMap<Hazard, (u32, u32, u32)> = BTreeMap::new();
    let mut said: BTreeMap<String, u32> = BTreeMap::new();
    let (w, h) = sim.size();
    let look = |sim: &Sim| -> Vec<Tile> {
        (0..h)
            .flat_map(|y| (0..w).map(move |x| TilePos::new(x, y)))
            .map(|p| sim.tile(p))
            .collect()
    };
    let mut tiles = look(&sim);
    let (mut changes, mut rev) = (0u64, sim.tiles_revision());
    let mut peak = 0;
    for t in 1..=minutes * MINUTE {
        sim.step();
        for e in sim.drain_events() {
            if let SimEvent::Notice(_, n) = e {
                let key: String = n
                    .text
                    .split(['.', ':'])
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .take(70)
                    .collect();
                if n.text.contains("olves")
                    || n.text.contains("bear")
                    || n.text.contains("Carts")
                    || n.text.contains("sighting")
                {
                    *said.entry(key).or_default() += 1;
                }
            }
        }
        // As often as the server looks.
        if t.is_multiple_of(2) && sim.tiles_revision() != rev {
            rev = sim.tiles_revision();
            let now = look(&sim);
            let n = now
                .iter()
                .zip(&tiles)
                .filter(|(a, b)| (a.cover, a.feature) != (b.cover, b.feature))
                .count() as u64;
            changes += n;
            peak = peak.max(n);
            tiles = now;
        }
        if t.is_multiple_of(50) {
            for c in 0..sim.lobby().len() as u16 {
                for h in sim.nature_for(CivId(c)).hazards {
                    if h.ours && h.stage == HazardStage::Raging {
                        let s = seen.entry(h.id * 16 + u32::from(c)).or_insert((h.kind, 0));
                        if s.1 == 0 {
                            s.1 = 1;
                            let k = struck.entry(h.kind).or_default();
                            k.0 += 1;
                            k.1 += u32::from(h.exposed);
                            k.2 += u32::from(h.ready);
                        }
                    }
                }
            }
        }
    }
    println!("realms in the way of something, over {minutes} minutes (times, buildings exposed, of them ready):");
    for (k, v) in &struck {
        println!("  {:<12} {:>4} {:>5} {:>5}", k.id(), v.0, v.1, v.2);
    }
    println!("tiles changed by nature and people: {changes}, at most {peak} in one update");
    let regrowing = tiles.iter().filter(|t| t.feature.is_regrowing()).count();
    let trees = tiles.iter().filter(|t| t.feature.is_tree()).count();
    println!("woods at the end: {trees} tiles, {regrowing} growing back");
    for c in sim.lobby() {
        let n = sim.nature_for(c.id);
        let legends: Vec<String> = (n.legends.iter())
            .filter(|l| l.by == Some(c.id))
            .map(|l| format!("{} {}", l.fate.id(), l.legend.name()))
            .collect();
        println!(
            "  {:<12} {:?} pop {:>3} score {:>5}; weathered {}, helped {}; {}",
            c.name,
            c.age,
            c.population,
            c.score,
            n.weathered,
            n.helped,
            legends.join(", ")
        );
        let own = sim.buildings_for(c.id);
        let n = |k: BuildingKind| own.iter().filter(|b| b.owner == c.id && b.kind == k).count();
        println!(
            "      levees {} cisterns {} watches {} foresters {} hunters {}",
            n(BuildingKind::Levee),
            n(BuildingKind::Cistern),
            n(BuildingKind::FireWatch),
            n(BuildingKind::ForesterLodge),
            n(BuildingKind::HuntingLodge)
        );
    }
    println!("{said:#?}");
}
