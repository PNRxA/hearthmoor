//! The wild as Godot dictionaries, and its part of the catalogue.

use crate::dict::{amounts, dict_of, dicts, effects, or_null, strings, texts};
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use hm_words::known;

fn tile(p: TilePos) -> Vector2i {
    Vector2i::new(p.x.into(), p.y.into())
}

pub fn nature(n: &NatureView) -> VarDictionary {
    let hazards = n.hazards.iter().map(|h| {
        let stage = match h.stage {
            HazardStage::Omen => "omen",
            HazardStage::Raging => "raging",
            HazardStage::Aftermath => "aftermath",
        };
        let aid = (h.aid.iter()).map(|a| dict_of! { "to": a.to.0, "cost": amounts(&a.cost), "sent": a.sent });
        dict_of! {
            "id": h.id, "kind": h.kind.id(), "at": tile(h.at), "radius": h.radius, "stage": stage,
            "ticks_left": h.ticks_left, "force": h.force, "exposed": h.exposed, "ready": h.ready, "ours": h.ours,
            "aid": dicts(aid),
        }
    });
    let mut herds = VarDictionary::new();
    for b in Beast::ALL {
        let mine = n.herds.iter().filter(|h| h.kind == *b);
        herds.set(b.id(), mine.map(|h| i64::from(h.heads)).sum::<i64>());
    }
    let legends = n.legends.iter().map(|l| {
        dict_of! {
            "legend": l.legend.id(), "fate": l.fate.id(), "by": or_null(l.by.map(|c| c.0)), "seen": l.seen,
            "last": or_null(l.last.map(tile)), "here": l.walk.is_some(),
        }
    });
    dict_of! {
        "wildness": or_null(n.wildness.map(Wildness::id)), "wind": n.wind, "hazards": dicts(hazards),
        "herds": herds, "legends": dicts(legends), "weathered": n.weathered, "helped": n.helped,
    }
}

pub fn catalog(into: &mut VarDictionary) {
    let hazards = Hazard::ALL.iter().map(|h| {
        let d = h.def();
        dict_of! {
            "id": h.id(), "name": h.word(), "desc": known(d.desc, &[]), "advice": texts(d.advice),
            "helps": strings(d.helps.iter().map(|b| b.id())), "seasons": strings(d.seasons.iter().map(|s| s.id())),
            "warning": d.warning, "lasts": d.lasts,
        }
    });
    into.set("hazards", &dicts(hazards));
    let legends = Legend::ALL.iter().map(|l| {
        let d = l.def();
        dict_of! {
            "id": l.id(), "name": l.word(), "desc": known(d.desc, &[]), "hunted": effects(d.hunted.iter().copied()), "tamed": effects(d.tamed.iter().copied()),
            "spared": effects(d.spared.iter().copied()),
        }
    });
    into.set("legends", &dicts(legends));
    let fates = LegendFate::ALL
        .iter()
        .map(|f| dict_of! { "id": f.id(), "name": f.word(), "desc": "" });
    into.set("legend_fates", &dicts(fates));
    let beasts = Beast::ALL
        .iter()
        .map(|b| dict_of! { "id": b.id(), "name": b.word(), "desc": known(b.def().desc, &[]) });
    into.set("beasts", &dicts(beasts));
    let troubles = Trouble::ALL
        .iter()
        .map(|t| dict_of! { "id": t.id(), "name": t.word(), "desc": known(t.desc(), &[]) });
    into.set("troubles", &dicts(troubles));
    let covers = Cover::ALL
        .iter()
        .map(|k| dict_of! { "id": k.id(), "name": k.word(), "desc": known(k.desc(), &[]) });
    into.set("covers", &dicts(covers));
}
