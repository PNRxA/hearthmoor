//! Plays a world without humans and prints how it went, to tune the pace of the game.
//!
//! `cargo run --release -p hm-sim --example balance -- [seed] [minutes] [ai civs] [steward]`
//!
//! `steward` is the minute at which the extra realm, played by the AI until then, is left to a steward (0: never played).

use hm_content::*;
use hm_protocol::*;
use hm_sim::*;
use std::collections::BTreeMap;
use std::time::Instant;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;

fn main() {
    let arg = |n: usize, d: u64| std::env::args().nth(n).and_then(|a| a.parse().ok()).unwrap_or(d);
    let (seed, minutes, ai, steward) = (arg(1, 1), arg(2, 180), arg(3, 5), arg(4, 0));
    let mut sim = Sim::new(SimConfig {
        seed,
        ai_civs: ai as u16,
        ..Default::default()
    });
    // A player who never shows up, to check that a realm looks after itself for a while.
    let idle = sim
        .spawn_civ(CivSpec {
            name: "Unattended".into(),
            culture: Culture::Aldermoor,
            controller: if steward > 0 { Controller::Ai } else { Controller::Human },
        })
        .expect("room for one more");
    let civs = ai as u16 + 1;
    let mut firsts: BTreeMap<(u16, String), u64> = BTreeMap::new();
    let mut spent = 0.0;
    let mut worst = 0.0f64;
    // Raids and lost squads, per realm.
    let mut trouble: BTreeMap<u16, (u32, u32)> = BTreeMap::new();
    for t in 1..=minutes * MINUTE {
        if t == steward * MINUTE {
            sim.set_controller(idle, Controller::Steward);
        }
        let clock = Instant::now();
        sim.step();
        let ms = clock.elapsed().as_secs_f64() * 1e3;
        spent += ms;
        worst = worst.max(ms);
        for e in sim.drain_events() {
            if let SimEvent::Notice(who, n) = e {
                if let Audience::Civ(c) = who {
                    let t = trouble.entry(c.0).or_default();
                    t.0 += u32::from(n.text.contains("sighted"));
                    t.1 += u32::from(n.text.contains("have fallen"));
                }
                let show = n.kind == NoticeKind::Epic || matches!(who, Audience::All) && n.kind != NoticeKind::Info;
                if show {
                    println!("{:>5.1} min  * {}", t as f64 / MINUTE as f64, n.text);
                }
            }
        }
        if t.is_multiple_of(100) {
            for c in 0..civs {
                note_firsts(&sim, CivId(c), t, &mut firsts);
            }
        }
        let m = t / MINUTE;
        if t.is_multiple_of(MINUTE) && (m <= 10 && m.is_multiple_of(2) || m.is_multiple_of(15)) {
            println!(
                "--- {m} min, {:?}, {:?}",
                sim.world_info().season,
                sim.world_info().weather
            );
            for c in 0..civs {
                line(&sim, CivId(c));
            }
        }
    }
    println!("\nFirsts, in minutes:");
    let mut by_name: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for ((c, what), t) in &firsts {
        let v = by_name.entry(what).or_insert_with(|| vec!["-".into(); civs as usize]);
        v[*c as usize] = format!("{:.1}", *t as f64 / MINUTE as f64);
    }
    for (what, v) in by_name {
        println!(
            "  {what:<28} {}",
            v.iter().map(|s| format!("{s:>7}")).collect::<String>()
        );
    }
    println!("\nraids and notices of lost squads: {trouble:?}");
    let n = (minutes * MINUTE) as f64;
    println!("\nstep: {:.3} ms on average, {worst:.1} ms at worst", spent / n);
    println!(
        "civ {} was the unattended one; save is {} KiB",
        idle.0,
        sim.save().len() / 1024
    );
}

fn note_firsts(sim: &Sim, civ: CivId, t: u64, firsts: &mut BTreeMap<(u16, String), u64>) {
    let own = sim.own(civ);
    let mut note = |what: String| {
        firsts.entry((civ.0, what)).or_insert(t);
    };
    for b in sim.buildings_for(civ).iter().filter(|b| b.owner == civ) {
        if matches!(b.state, BuildingState::Constructing(_)) {
            continue;
        }
        if b.kind == BuildingKind::House && b.tier > 1 {
            note(format!("house tier {}", b.tier));
        }
        note(format!("b {}", b.kind.id()));
    }
    for a in Age::ALL.iter().skip(1) {
        if own.known.len() as u32 >= a.techs_needed() {
            note(format!("age {} {}", a.index(), a.id()));
        }
    }
    if own.known.len() == Tech::COUNT {
        note("all techs".into());
    }
    for p in [20, 50, 100, 200, 300] {
        if own.population >= p {
            note(format!("pop {p:>3}"));
        }
    }
    for u in sim
        .units_for(civ)
        .iter()
        .filter(|u| u.owner == Some(civ) && u.kind.is_ship())
    {
        note(format!("s {}", u.kind.id()));
    }
    for b in sim.buildings_for(civ).iter() {
        let away = b.kind == BuildingKind::TownCenter && sim.capital(civ).is_some_and(|c| !sim.on_foot(c, b.at));
        if b.owner == civ && away {
            note("s island town".into());
        }
    }
    if own.routes.iter().any(|r| r.by_sea) {
        note("s sea route".into());
    }
    if !own.routes.is_empty() {
        note("trade route".into());
    }
}

fn line(sim: &Sim, civ: CivId) {
    let o = sim.own(civ);
    let me = &sim.civs_for(civ)[civ.0 as usize];
    if me.ruler == Ruler::Fallen {
        println!("  {:<12} fallen", me.name);
        return;
    }
    let units = sim.units_for(civ);
    let army = units
        .iter()
        .filter(|u| u.owner == Some(civ) && u.kind.is_military())
        .count();
    let afloat = |k: UnitKind| units.iter().filter(|u| u.owner == Some(civ) && u.kind == k).count();
    let ships: Vec<usize> = (UnitKind::ALL.iter())
        .filter(|k| k.is_ship())
        .map(|k| afloat(*k))
        .collect();
    let by_sea = o.routes.iter().filter(|r| r.by_sea).count();
    let towns = (sim.buildings_for(civ).iter())
        .filter(|b| b.owner == civ && b.kind == BuildingKind::TownCenter)
        .count();
    let s = |r: Resource| format!("{:.0}{:+.0}", o.stock[r.index()], o.rates[r.index()]);
    println!(
        "  {:<12} pop {:>3}/{:<3} jobs {:>3} hap {:>3.0} hea {:>3.0} tech {:>2} kn {:>5.1} cul {:>5.0} towns {towns} army {army:>2} ships {ships:?} routes {}+{by_sea} score {:>5} | \
         gold {} food {} wood {} stone {} plank {} brick {} metal {} tools {} cloth {} cap {:.0}",
        me.name,
        o.population,
        o.housing,
        o.jobs,
        o.happiness,
        o.health,
        o.known.len(),
        o.knowledge_rate,
        o.culture,
        o.routes.len() - by_sea,
        o.score.total(),
        s(Resource::Gold),
        s(Resource::Food),
        s(Resource::Wood),
        s(Resource::Stone),
        s(Resource::Planks),
        s(Resource::Bricks),
        s(Resource::Metal),
        s(Resource::Tools),
        s(Resource::Cloth),
        o.storage,
    );
}
