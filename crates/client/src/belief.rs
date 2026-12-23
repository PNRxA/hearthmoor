//! Faiths and agents as Godot dictionaries, and their part of the catalogue.

use crate::dict::{dict_of, dicts, effects, or_null, strings, texts};
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use hm_words::known;

/// The colour each faith has on the map and in bars.
pub const fn color(f: Faith) -> [u8; 3] {
    match f {
        Faith::KeptFlame => [0xdd, 0x56, 0x33],
        Faith::LongRiver => [0x43, 0x94, 0xb5],
        Faith::QuietOrchard => [0x86, 0xb3, 0x4f],
        Faith::ManyDoors => [0xa5, 0x86, 0xdd],
        Faith::PatientStone => [0xd1, 0x7f, 0x9b],
        Faith::WiderSky => [0xfb, 0xdf, 0x6b],
    }
}

/// The same for players who cannot tell some colours apart. They differ in brightness as well, whatever kind it is.
pub const fn safe_color(f: Faith) -> [u8; 3] {
    match f {
        Faith::KeptFlame => [0xd5, 0x5e, 0x00],
        Faith::LongRiver => [0x2e, 0x78, 0xc0],
        Faith::QuietOrchard => [0x60, 0xdc, 0xb4],
        Faith::ManyDoors => [0x34, 0x1a, 0x62],
        Faith::PatientStone => [0x9a, 0x52, 0x7c],
        Faith::WiderSky => [0xf0, 0xe4, 0x42],
    }
}

fn why(e: &Option<CommandError>) -> String {
    e.as_ref().map(CommandError::word).unwrap_or_default()
}

pub fn faith(v: &FaithView) -> VarDictionary {
    let creeds = v.creeds.iter().map(|c| {
        dict_of! {
            "faith": c.faith.id(), "tenets": strings(c.tenets.iter().map(|t| t.id())), "founder": c.founder.0,
            "keeper": or_null(c.keeper.map(|k| k.0)), "cradle": c.cradle, "towns": c.towns, "followers": c.followers,
        }
    });
    let towns = v.towns.iter().map(|t| {
        let shares = t.shares.iter().map(|(f, s)| dict_of! { "faith": f.id(), "share": *s });
        let voices = t.voices.iter().map(|(f, s)| dict_of! { "faith": f.id(), "voice": *s });
        dict_of! {
            "town": t.town.0, "keeps": or_null(t.keeps.map(Faith::id)), "shares": dicts(shares), "voices": dicts(voices),
        }
    });
    dict_of! {
        "creeds": dicts(creeds),
        "towns": dicts(towns),
        "ours": or_null(v.ours.map(Faith::id)),
        "founded": or_null(v.founded.map(Faith::id)),
        "stance": v.stance.unwrap_or_default().id(),
        "stance_wait": v.stance_wait,
        "need_culture": v.need_culture,
        "fee": v.fee,
        "refusal": why(&v.refusal),
        "abroad": v.abroad,
        "letter_gold": v.letters.0,
        "letter_culture": v.letters.1,
    }
}

fn agent(a: &AgentView) -> VarDictionary {
    let (state, by, ransom) = match a.state {
        AgentState::Learning => ("learning", None, 0),
        AgentState::Home => ("home", None, 0),
        AgentState::Away => ("away", None, 0),
        AgentState::Working => ("working", None, 0),
        AgentState::Settled => ("settled", None, 0),
        AgentState::Waiting => ("waiting", None, 0),
        AgentState::Returning => ("returning", None, 0),
        AgentState::Captive { by, ransom } => ("captive", Some(by.0), ransom),
    };
    dict_of! {
        "id": a.id, "name": a.name, "face": a.face, "quirk": a.quirk, "level": a.level, "done": a.done,
        "lessons": a.lessons, "state": state, "by": or_null(by), "ransom": ransom, "ticks_left": a.ticks_left,
        "mission": or_null(a.mission.map(Mission::id)), "town": or_null(a.town.map(|t| t.0)), "place": a.place,
    }
}

/// `{mission: [percent for each level]}`
fn table(rows: &[[u8; AGENT_LEVELS]]) -> VarDictionary {
    let mut d = VarDictionary::new();
    for (m, row) in Mission::ALL.iter().zip(rows) {
        let row: PackedInt32Array = row.iter().map(|v| i32::from(*v)).collect();
        d.set(m.id(), &row.to_variant());
    }
    d
}

pub fn agents(v: &AgentsView) -> VarDictionary {
    let captives = v.captives.iter().map(|c| {
        dict_of! {
            "agent": c.agent, "name": c.name, "face": c.face, "from": c.from.0, "ransom": c.ransom,
            "ticks_left": c.ticks_left,
        }
    });
    let targets = v.targets.iter().map(|t| {
        let factors = t
            .factors
            .iter()
            .map(|(text, v)| dict_of! { "text": text.clone(), "value": *v });
        dict_of! {
            "town": t.town.0, "name": t.name, "owner": t.owner.0, "odds": table(&t.odds), "risk": table(&t.risk),
            "factors": dicts(factors), "refusal": why(&t.refusal), "harm_refusal": why(&t.harm_refusal),
            "fresh": t.fresh, "wait": t.wait,
        }
    });
    dict_of! {
        "agents": dicts(v.agents.iter().map(agent)),
        "captives": dicts(captives),
        "targets": dicts(targets),
        "most": v.most,
        "fee": v.fee,
        "refusal": why(&v.refusal),
        "peace": v.peace,
    }
}

pub fn faiths() -> Array<VarDictionary> {
    dicts((Faith::ALL.iter()).map(|f| {
        let [r, g, b] = color(*f);
        let [sr, sg, sb] = safe_color(*f);
        dict_of! {
            "id": f.id(), "name": f.word(), "desc": known(f.def().desc, &[]), "saying": known(f.def().saying, &[]),
            "color": Color::from_rgba8(r, g, b, 255), "safe_color": Color::from_rgba8(sr, sg, sb, 255),
        }
    }))
}

pub fn tenets() -> Array<VarDictionary> {
    dicts((Tenet::ALL.iter()).map(|t| {
        let effects = effects(t.def().effects.iter().copied());
        dict_of! { "id": t.id(), "name": t.word(), "desc": known(t.def().desc, &[]), "effects": effects, "rule": known(t.def().rule, &[]) }
    }))
}

pub fn stances() -> Array<VarDictionary> {
    dicts((FaithStance::ALL.iter()).map(|s| {
        dict_of! {
            "id": s.id(), "name": s.word(), "desc": known(s.desc(), &[]), "rules": texts(s.rules()),
        }
    }))
}

pub fn missions() -> Array<VarDictionary> {
    dicts((Mission::ALL.iter()).map(|m| {
        let d = m.def();
        dict_of! {
            "id": m.id(), "name": m.word(), "desc": known(d.desc, &[]), "gain": known(d.gain, &[]), "secs": d.secs, "cost": d.cost,
            "harmful": d.harmful, "abroad": m.abroad(),
        }
    }))
}
