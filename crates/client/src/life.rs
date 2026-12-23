//! Governors, towns, deeds and the chronicle as Godot dictionaries, and their part of the catalogue.

use crate::dict::{amounts, dict_of, dicts, effects, or_null, strings};
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use hm_words::{known, known_in};

fn described(list: impl IntoIterator<Item = Effect>, local: bool) -> Array<VarDictionary> {
    effects(list.into_iter().filter(|e| e.is_local() == local))
}

fn governor(g: &GovernorView) -> VarDictionary {
    let all = || governor_effects(g.character, g.level);
    let plea = g.plea.map(|(p, left)| dict_of! { "plea": p.id(), "ticks_left": left });
    dict_of! {
        "id": g.id, "name": g.name, "face": g.face, "trait": g.character.id(), "quirk": g.quirk, "level": g.level,
        "progress": g.progress, "town": or_null(g.town.map(|t| t.0)), "loyalty": g.loyalty, "plea": or_null(plea),
        "days_served": g.days_served,
        "local": described(all(), true), "realm": described(all(), false),
    }
}

fn town(t: &TownView) -> VarDictionary {
    let work = t.work.map(|(w, done)| {
        let id = match w {
            TownWork::Hall => "hall",
            TownWork::Project(p) => p.id(),
        };
        dict_of! { "id": id, "progress": done }
    });
    let at = usize::from(t.rank);
    let from = at.checked_sub(1).map_or(0.0, |r| FOCUS_RENOWN[r]);
    let progress = (FOCUS_RENOWN.get(at)).map_or(1.0, |to| ((t.renown - from) / (to - from)).clamp(0.0, 1.0));
    dict_of! {
        "town": t.town.0, "focus": or_null(t.focus.map(Focus::id)), "rank": t.rank, "renown": t.renown,
        "weight": t.weight, "needed": FOCUS_WEIGHT.get(at).copied().unwrap_or(0), "progress": progress,
        "change_fee": FOCUS_CHANGE * f32::from(t.rank + 1),
        "hall": t.hall, "done": strings(t.done.iter().map(|p| p.id())), "work": or_null(work), "share": t.share,
    }
}

pub fn life(l: &LifeView) -> VarDictionary {
    let deeds = l.deeds.iter().map(|d| {
        dict_of! {
            "deed": d.deed.id(), "holder": or_null(d.holder.map(|c| c.0)), "progress": d.progress, "goal": d.goal,
        }
    });
    dict_of! {
        "governors": dicts(l.governors.iter().map(governor)),
        "candidates": dicts(l.candidates.iter().map(governor)),
        "candidates_ticks": l.candidates_ticks,
        "seats": l.seats,
        "fee": l.fee,
        "towns": dicts(l.towns.iter().map(town)),
        "saga": l.saga,
        "saga_progress": l.saga_progress,
        "deeds": dicts(deeds),
        "about": l.about,
    }
}

fn event_kind(k: ChronicleKind) -> &'static str {
    match k {
        ChronicleKind::Founded => "founded",
        ChronicleKind::Town => "town",
        ChronicleKind::Age => "age",
        ChronicleKind::Wonder => "wonder",
        ChronicleKind::War => "war",
        ChronicleKind::Peace => "peace",
        ChronicleKind::Conquest => "conquest",
        ChronicleKind::Fallen => "fallen",
        ChronicleKind::Deed => "deed",
        ChronicleKind::Governor => "governor",
        ChronicleKind::Feast => "feast",
        ChronicleKind::Era => "era",
        ChronicleKind::Faith => "faith",
        ChronicleKind::Agent => "agent",
        ChronicleKind::People => "people",
        ChronicleKind::Wild => "wild",
        ChronicleKind::Heroes => "heroes",
    }
}

pub fn chronicle(c: &ChronicleView) -> VarDictionary {
    let past = c.past.iter().map(|e| {
        dict_of! { "era": e.era, "winner": e.winner.0, "winner_name": e.winner_name, "ended": e.ended as i64 }
    });
    let lines = c.lines.iter().map(|l| {
        let score: PackedFloat32Array = l.points.iter().map(|p| p.0 as f32).collect();
        let people: PackedFloat32Array = l.points.iter().map(|p| p.1 as f32).collect();
        dict_of! { "civ": l.civ.0, "skip": l.skip, "score": score, "population": people }
    });
    let events = c.events.iter().map(|e| {
        dict_of! {
            "tick": e.tick as i64, "civ": or_null(e.civ.map(|c| c.0)), "kind": event_kind(e.kind), "text": e.text,
        }
    });
    dict_of! {
        "era": c.era, "past": dicts(past), "every": c.every, "lines": dicts(lines), "events": dicts(events),
    }
}

pub fn traits() -> Array<VarDictionary> {
    dicts(GovernorTrait::ALL.iter().map(|t| {
        let all = || t.def().effects.iter().copied();
        dict_of! {
            "id": t.id(), "name": t.word(), "desc": known(t.def().desc, &[]),
            "local": described(all(), true), "realm": described(all(), false),
        }
    }))
}

pub fn focuses() -> Array<VarDictionary> {
    dicts(Focus::ALL.iter().map(|f| {
        let ranks = (1..=FOCUS_RANKS as u8).map(|r| {
            dict_of! {
                "local": described(f.effects(r), true), "realm": described(f.effects(r), false),
                "weight": FOCUS_WEIGHT[usize::from(r) - 1],
            }
        });
        let fits = BuildingKind::in_play().filter(|k| f.weight(*k) > 0);
        dict_of! {
            "id": f.id(), "name": f.word(), "desc": known(f.def().desc, &[]), "wants": known(f.def().wants, &[]), "ranks": dicts(ranks),
            "buildings": strings(fits.map(|k| k.id())),
        }
    }))
}

pub fn halls() -> Array<VarDictionary> {
    dicts(HALLS.iter().enumerate().map(|(i, h)| {
        dict_of! {
            "id": format!("hall_{}", i + 1), "name": h.word(), "desc": known(h.desc, &[]), "cost": amounts(h.cost), "secs": h.secs,
            "age": h.age.id(), "level": i as i64 + 1, "beds": HALL_BEDS, "storage": HALL_STORAGE, "culture": HALL_CULTURE,
        }
    }))
}

pub fn projects() -> Array<VarDictionary> {
    dicts(Project::ALL.iter().map(|p| {
        let d = p.def();
        let all = || d.effects.iter().copied();
        let (culture, prestige) = d.again.unwrap_or((0.0, 0));
        dict_of! {
            "id": p.id(), "name": p.word(), "desc": known(d.desc, &[]), "hall": d.hall, "cost": amounts(d.cost), "secs": d.secs,
            "local": described(all(), true), "realm": described(all(), false),
            "again": d.again.is_some(), "culture": culture, "prestige": prestige,
        }
    }))
}

pub fn saga() -> Array<VarDictionary> {
    dicts(SAGA.iter().enumerate().map(|(i, s)| {
        dict_of! {
            "id": format!("chapter_{}", i + 1), "name": known_in(texts::CHAPTER, s.title, &[]), "desc": known(s.desc, &[]), "age": s.age.id(), "goal": s.amount,
            "prestige": s.prestige,
        }
    }))
}
