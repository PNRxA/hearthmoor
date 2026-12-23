//! Scenarios and the choices for a new world: as Godot dictionaries, and back from them.

use crate::dict::{amounts, dict_of, dicts, or_null, strings, texts};
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use hm_sim::SimConfig;
use hm_words::known;

/// Part of `own()`: how the scenario is going.
pub fn trial(t: &TrialView) -> VarDictionary {
    let other = t
        .other
        .as_ref()
        .map(|(name, value)| dict_of! { "name": name.as_str(), "value": *value });
    dict_of! {
        "scenario": t.scenario.id(), "world": format!("{:016x}", t.world), "elapsed": t.elapsed, "value": t.value, "medal": or_null(t.medal.map(Medal::id)),
        "over": t.over, "waves": t.waves, "next_wave": t.next_wave, "other": or_null(other), "beaten": t.beaten,
    }
}

/// Part of the lobby: how far the scenario has come.
pub fn stage(s: Stage) -> &'static str {
    match s {
        Stage::Waiting => "waiting",
        Stage::Open => "open",
        Stage::Running => "running",
        Stage::Over => "over",
    }
}

fn scenario(s: Scenario) -> VarDictionary {
    let d = s.def();
    let (contest, goal) = match d.contest {
        None => ("none", 0),
        Some(Contest::AtTheBell(_)) => ("bell", 0),
        Some(Contest::Race { goal, .. }) => ("race", goal),
        Some(Contest::Siege(marks)) => ("siege", marks[2]),
    };
    let tally = match d.tally {
        Tally::People => "people",
        Tally::LeastPeople => "least_people",
        Tally::TradeGold => "trade_gold",
        Tally::Rank => "rank",
        Tally::Waves => "waves",
        Tally::Stock(_) => "stock",
        Tally::Buildings(_) => "buildings",
        Tally::Techs => "techs",
        Tally::Land => "land",
        Tally::Camps => "camps",
        Tally::Sites => "sites",
        Tally::Score => "score",
    };
    // What exactly is counted, in a word.
    let of = match d.tally {
        Tally::Stock(r) => r.word(),
        Tally::Buildings(b) => b.word(),
        _ => String::new(),
    };
    // The best result is kept under the English name, whatever language is spoken.
    let of_source = match d.tally {
        Tally::Stock(r) => r.name(),
        Tally::Buildings(b) => b.name(),
        _ => "",
    };
    let marks: PackedInt32Array = d.marks().iter().map(|m| *m as i32).collect();
    dict_of! {
        "id": s.id(), "name": s.word(), "desc": known(d.tagline, &[]), "setup": known(d.setup, &[]), "goal": known(d.goal, &[]), "twist": known(d.twist, &[]), "hint": known(d.hint, &[]),
        "endings": texts(&d.endings), "tally": tally, "of": of, "of_source": of_source, "contest": contest, "amount": goal, "marks": marks,
        "minutes": d.minutes, "rivals": d.rivals, "map": d.map.id(), "size": d.size, "lesson": s.is_lesson(),
        "banned": strings(d.banned.iter().map(|b| b.id())), "gifts": amounts(d.gifts),
    }
}

/// These lists of the catalogue.
pub fn catalogue(into: &mut VarDictionary) {
    macro_rules! choices {
        ($kind:ident) => {
            dicts(
                $kind::ALL
                    .iter()
                    .map(|k| dict_of! { "id": k.id(), "name": k.word(), "desc": known(k.desc(), &[]) }),
            )
        };
    }
    into.set("scenarios", &dicts(Scenario::in_play().map(scenario)));
    into.set(
        "medals",
        &dicts(
            Medal::ALL
                .iter()
                .map(|m| dict_of! { "id": m.id(), "name": m.word(), "desc": "" }),
        ),
    );
    into.set("maps", &choices!(MapKind));
    into.set("temperaments", &choices!(Temperament));
    into.set("raider_mights", &choices!(RaiderMight));
    into.set("paces", &choices!(Pace));
    into.set("wildnesses", &choices!(Wildness));
}

fn choice<T>(opts: &VarDictionary, key: &str, from_id: fn(&str) -> Option<T>) -> Result<Option<T>, String> {
    let Some(value) = opts.get(key).filter(|v| !v.is_nil()) else {
        return Ok(None);
    };
    from_id(&value.to_string())
        .map(Some)
        .ok_or_else(|| format!("\"{key}\" cannot be {value}"))
}

/// Adds what `start_solo` was told about the rules of a new world. A scenario brings a world of its own.
pub fn config(mut sim: SimConfig, opts: &VarDictionary) -> Result<SimConfig, String> {
    if let Some(s) = choice(opts, "scenario", Scenario::from_id)? {
        return Ok(SimConfig::scenario(s));
    }
    let r = &mut sim.rules;
    r.map = choice(opts, "map", MapKind::from_id)?.unwrap_or(r.map);
    r.age = choice(opts, "start_age", Age::from_id)?.unwrap_or(r.age);
    r.temperament = choice(opts, "temperament", Temperament::from_id)?.unwrap_or(r.temperament);
    r.might = choice(opts, "raider_might", RaiderMight::from_id)?.unwrap_or(r.might);
    r.pace = choice(opts, "pace", Pace::from_id)?.unwrap_or(r.pace);
    r.wildness = choice(opts, "wildness", Wildness::from_id)?.or(r.wildness);
    if let Some(v) = opts.get("protection").filter(|v| !v.is_nil()) {
        let minutes: i64 = v.try_to().map_err(|_| format!("\"protection\" cannot be {v}"))?;
        sim.protection_ticks = minutes.clamp(0, 240) as u32 * 60 * TICKS_PER_SECOND;
    }
    Ok(sim)
}
