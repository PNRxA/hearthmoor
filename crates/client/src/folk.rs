//! People as Godot dictionaries, and their part of the catalogue.

use crate::dict::{dict_of, dicts, or_null, shown, strings};
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use hm_words::known;

/// Which `portrait/folk_<n>` shows somebody at their age.
pub(crate) fn face(look: u8, age: u8) -> i64 {
    (usize::from(look) % LOOKS.len() * STAGES + stage(u32::from(age))) as i64
}

fn tie(t: Tie) -> &'static str {
    match t {
        Tie::Partner => "partner",
        Tie::Parent => "parent",
        Tie::Child => "child",
        Tie::Sibling => "sibling",
        Tie::Housemate => "housemate",
    }
}

pub fn passer_by(p: &PasserBy) -> VarDictionary {
    dict_of! {
        "id": p.id.0, "name": p.name, "face": face(p.look, p.age), "age": p.age, "work": or_null(p.work.map(|b| b.0)),
        "home": or_null(p.home.map(|b| b.0)),
    }
}

fn bond(b: &BondView) -> VarDictionary {
    dict_of! {
        "feud": b.feud, "families": strings(b.families.iter().map(String::as_str)), "cause": b.cause,
        "heads": PackedInt32Array::from(b.heads.map(|h| h.0 as i32)), "since": b.since as i64,
    }
}

fn fames(all: &[Fame]) -> Array<GString> {
    strings(all.iter().map(|f| f.id()))
}

fn detail(d: &PersonDetail) -> VarDictionary {
    let kin = d.kin.iter().map(|k| {
        dict_of! { "id": k.id.0, "name": k.name, "face": face(k.look, k.age), "age": k.age, "tie": tie(k.tie) }
    });
    let tale = d
        .tale
        .iter()
        .map(|t| dict_of! { "tick": t.tick as i64, "text": t.text });
    dict_of! {
        "nature": d.nature.id(), "job": d.job, "work": or_null(d.work.map(|b| b.0)), "address": d.address,
        "home": or_null(d.home.map(|b| b.0)), "unit": or_null(d.unit.map(|u| u.0)), "faith": or_null(d.faith.map(Faith::id)),
        "thought": d.thought, "kin": dicts(kin), "bonds": dicts(d.bonds.iter().map(bond)), "tale": dicts(tale),
        "fame": fames(&d.fame), "helps": fames(&d.helps), "pinned": d.pinned,
    }
}

pub fn person(id: PersonId, p: Option<&PersonView>) -> VarDictionary {
    let Some(p) = p else {
        return dict_of! { "id": id.0, "gone": true };
    };
    dict_of! {
        "id": p.id.0, "gone": false, "civ": p.civ.0, "name": p.name, "face": face(p.look, p.age), "age": p.age,
        "detail": or_null(p.detail.as_ref().map(|d| detail(d))),
    }
}

fn notable(n: &NotableView) -> VarDictionary {
    dict_of! {
        "id": n.id.0, "name": n.name, "face": face(n.look, n.age), "age": n.age, "fame": fames(&n.fame),
        "helps": fames(&n.helps), "unit": or_null(n.unit.map(|u| u.0)),
        "at": n.at.map_or(Vector2i::new(-1, -1), crate::dict::tile), "latest": n.latest, "pinned": n.pinned,
    }
}

fn stone(s: &StoneView) -> VarDictionary {
    dict_of! {
        "id": s.id.0, "at": crate::dict::tile(s.at), "statue": s.statue, "name": s.name, "face": face(s.look, s.age),
        "title": s.title, "words": s.words, "age": s.age, "tick": s.tick as i64, "ours": s.ours,
    }
}

fn gazette(g: &GazetteView) -> VarDictionary {
    let lines = |l: &[String]| strings(l.iter().map(String::as_str));
    dict_of! {
        "issue": g.issue, "tick": g.tick as i64, "name": g.name, "motto": g.motto,
        "stories": dicts(g.stories.iter().map(|s| dict_of! { "head": s.0, "body": s.1 })),
        "small": lines(&g.small), "register": lines(&g.register), "letter": g.letter, "ads": lines(&g.ads),
        "weather": g.weather,
    }
}

pub fn folk(f: &FolkView) -> VarDictionary {
    dict_of! {
        "notables": dicts(f.notables.iter().map(notable)), "pins": dicts(f.pins.iter().map(notable)),
        "stones": dicts(f.stones.iter().map(stone)), "bonds": dicts(f.bonds.iter().map(bond)),
        "gazettes": dicts(f.gazettes.iter().map(gazette)), "children": f.children, "elders": f.elders,
        "couples": f.couples, "away": f.away,
    }
}

pub fn natures() -> Array<VarDictionary> {
    dicts((Nature::ALL.iter()).map(|n| dict_of! { "id": n.id(), "name": n.word(), "desc": known(n.desc(), &[]) }))
}

pub fn fame() -> Array<VarDictionary> {
    dicts(Fame::ALL.iter().map(|f| {
        let effects = f.def().effects.iter().map(|e| shown(&e.describe()));
        dict_of! {
            "id": f.id(), "name": f.word(), "desc": known(f.def().desc, &[]), "effects": effects.collect::<Array<GString>>(),
        }
    }))
}
