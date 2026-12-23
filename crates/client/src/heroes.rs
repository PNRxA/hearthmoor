//! Heroes, relics and expeditions as Godot dictionaries, and their part of the catalogue.

use crate::dict::{dict_of, dicts, or_null, shown, strings, tile};
use crate::folk::face;
use crate::mirror::Mirror;
use godot::prelude::*;
use hm_content::*;
use hm_protocol::*;
use hm_words::{known, known_in};

fn crafts(all: &[u8; Craft::COUNT]) -> VarDictionary {
    let mut d = VarDictionary::new();
    for c in Craft::ALL {
        d.set(c.id(), i64::from(all[c.index()]));
    }
    d
}

fn hero(h: &HeroView) -> VarDictionary {
    let mut gear = VarDictionary::new();
    for s in Slot::ALL {
        gear.set(s.id(), &or_null(h.gear[s.index()].map(Relic::id)));
    }
    let (post, with) = match h.post {
        HeroPost::Home => ("home", None),
        HeroPost::Leading(u) => ("leading", Some(u.0)),
        HeroPost::Away(t) => ("away", Some(t)),
    };
    dict_of! {
        "id": h.id.0, "name": h.name, "face": face(h.look, h.age), "age": h.age, "calling": h.calling.id(),
        "level": h.level, "xp": h.xp, "next": h.next,
        "before": if h.level > 1 { HERO_LESSONS[usize::from(h.level) - 2] } else { 0 },
        "crafts": crafts(&h.crafts), "knacks": strings(h.knacks.iter().map(|k| k.id())),
        "offer": h.offer.map_or_else(Array::new, |o| strings(o.iter().map(|k| k.id()))),
        "gear": gear, "post": post, "with": or_null(with), "hurt_until": h.hurt_until as i64, "story": h.story,
        "trips": h.trips, "since": h.since as i64,
    }
}

fn member(m: &TripMember) -> VarDictionary {
    dict_of! {
        "civ": m.civ.0, "id": m.id.0, "name": m.name, "face": face(m.look, m.age), "age": m.age,
        "calling": m.calling.id(), "level": m.level, "hurt": m.hurt,
    }
}

fn page(p: &TripPage) -> VarDictionary {
    dict_of! { "scene": p.scene.id(), "choice": p.choice, "won": p.won, "text": p.text, "finds": p.finds }
}

fn trip(t: &TripView) -> VarDictionary {
    let stage = match t.stage {
        TripStage::Gathering => "gathering",
        TripStage::Walking => "walking",
        TripStage::Deciding => "deciding",
        TripStage::Resting => "resting",
        TripStage::Returning => "returning",
    };
    let odds = t.odds.iter().map(|o| {
        dict_of! { "chance": o.chance, "who": o.who, "why": strings(o.why.iter().map(String::as_str)) }
    });
    dict_of! {
        "id": t.id, "civ": t.civ.0, "ally": or_null(t.ally.map(|c| c.0)), "quest": t.quest.id(), "depth": t.depth,
        "party": dicts(t.party.iter().map(member)), "kit": strings(t.kit.iter().map(|k| k.id())), "stage": stage,
        "since": t.since as i64, "until": t.until as i64, "step": t.step, "steps": t.steps,
        "scene": or_null(t.scene.map(Scene::id)), "other": t.other, "odds": dicts(odds),
        "advice": or_null(t.advice), "pages": dicts(t.pages.iter().map(page)), "haul": t.haul,
    }
}

pub fn heroes(h: &HeroesView) -> VarDictionary {
    let asking = h.asking.as_ref().map(|a| {
        dict_of! {
            "person": or_null(a.person.map(|p| p.0)), "name": a.name, "face": face(a.look, a.age), "age": a.age,
            "calling": a.calling.id(), "story": a.story, "fee": a.fee, "until": a.until as i64,
        }
    });
    let relics = h.relics.iter().map(|r| {
        let (place, with) = match r.place {
            RelicPlace::Stored => ("stored", None),
            RelicPlace::Carried(p) => ("carried", Some(p.0)),
            RelicPlace::Shown(b) => ("shown", Some(b.0)),
        };
        dict_of! { "relic": r.relic.id(), "place": place, "with": or_null(with), "works": r.works }
    });
    let sites = h.sites.iter().map(|s| {
        dict_of! {
            "id": s.id, "quest": s.quest.id(), "at": tile(s.at), "depth": s.depth, "spent": s.spent, "way": s.way,
            "needs": s.needs,
        }
    });
    let ways = h.ways.iter().map(|w| {
        dict_of! {
            "quest": w.quest.id(), "depth": w.depth, "way": w.way, "needs": w.needs, "rests_until": w.rests_until as i64,
        }
    });
    let invites = h.invites.iter().map(|i| {
        dict_of! {
            "id": i.id, "civ": i.civ.0, "quest": i.quest.id(), "depth": i.depth,
            "party": dicts(i.party.iter().map(member)), "until": i.until as i64,
        }
    });
    let past = h.past.iter().map(|p| {
        dict_of! {
            "id": p.id, "quest": p.quest.id(), "tick": p.tick as i64, "names": p.names, "haul": p.haul, "lost": p.lost,
            "pages": dicts(p.pages.iter().map(page)),
        }
    });
    dict_of! {
        "on": h.on, "most": h.most, "heroes": dicts(h.heroes.iter().map(hero)), "asking": or_null(asking),
        "relics": dicts(relics), "shelves": h.shelves.iter().map(|b| i64::from(b.0)).collect::<Array<i64>>(),
        "sites": dicts(sites), "ways": dicts(ways), "trips": dicts(h.trips.iter().map(trip)),
        "invites": dicts(invites), "pieces": h.pieces, "past": dicts(past), "fire": h.fire, "done": h.done,
    }
}

pub fn parties(all: &[PartyView], tick: f64) -> Array<VarDictionary> {
    dicts(all.iter().map(|p| {
        let at = p.walk.pos(tick);
        let faces: Array<i64> = p.looks.iter().map(|l| face(l[0], l[1])).collect();
        dict_of! { "id": p.id, "civ": p.civ.0, "pos": Vector2::new(at.x, at.y), "faces": faces }
    }))
}

pub fn cost(m: &Mirror, quest: &str, depth: i64, heroes: &Array<i64>, kit: &Array<GString>) -> VarDictionary {
    let Some(q) = Quest::from_id(quest) else {
        return VarDictionary::new();
    };
    let who: Vec<i64> = heroes.iter_shared().collect();
    let kit: Vec<Kit> = (kit.iter_shared())
        .filter_map(|k| Kit::from_id(&k.to_string()))
        .collect();
    let going = m.heroes.heroes.iter().filter(|h| who.contains(&i64::from(h.id.0)));
    let gifts = going.flat_map(|h| {
        let worn = h.gear.iter().flatten().flat_map(|r| r.def().gifts);
        h.knacks.iter().map(|k| &k.def().gift).chain(worn)
    });
    let thrift: f32 = gifts.map(|g| if let Gift::Thrift(v) = g { *v } else { 0.0 }).sum();
    let mine = m.civs.iter().find(|c| Some(c.id) == m.my_civ);
    let age = mine.map_or(Age::Hearth, |c| c.age);
    let [gold, food] = trip_cost(age, q, depth.clamp(1, 3) as u8, who.len(), &kit, thrift);
    dict_of! { "gold": gold, "food": food }
}

pub fn catalog(into: &mut VarDictionary) {
    let plain = Craft::ALL
        .iter()
        .map(|c| dict_of! { "id": c.id(), "name": c.word(), "desc": known(c.desc(), &[]) });
    into.set("crafts", &dicts(plain));
    let callings = Calling::ALL.iter().map(|c| {
        let d = c.def();
        let rungs = d.knacks.iter().map(|k| strings(k.iter().map(|k| k.id())).to_variant());
        dict_of! {
            "id": c.id(), "name": c.word(), "desc": known(d.desc, &[]), "crafts": crafts(&d.crafts), "main": d.main.id(),
            "knacks": rungs.collect::<VarArray>(),
        }
    });
    into.set("callings", &dicts(callings));
    let knacks = Knack::ALL
        .iter()
        .map(|k| dict_of! { "id": k.id(), "name": k.word(), "desc": known(k.def().desc, &[]), "gain": known(k.def().gain, &[]) });
    into.set("knacks", &dicts(knacks));
    let kits = Kit::ALL
        .iter()
        .map(|k| dict_of! { "id": k.id(), "name": k.word(), "desc": known(k.def().desc, &[]), "gain": known(k.def().gain, &[]) });
    into.set("kits", &dicts(kits));
    let slots = Slot::ALL
        .iter()
        .map(|s| dict_of! { "id": s.id(), "name": s.word(), "desc": "" });
    into.set("slots", &dicts(slots));
    let relics = Relic::ALL.iter().map(|r| {
        let d = r.def();
        let shown = d.shown.iter().map(|e| shown(&e.describe()));
        dict_of! {
            "id": r.id(), "name": r.word(), "desc": known(d.desc, &[]), "slot": d.slot.id(), "gain": known(d.gain, &[]),
            "shown": shown.collect::<Array<GString>>(),
        }
    });
    into.set("relics", &dicts(relics));
    let quests = Quest::ALL.iter().map(|q| {
        let d = q.def();
        dict_of! {
            "id": q.id(), "name": q.word(), "desc": known(d.desc, &[]), "crafts": strings(d.crafts.iter().map(|c| c.id())),
            "on_map": q.on_map(),
        }
    });
    into.set("quests", &dicts(quests));
    let scenes = Scene::ALL.iter().map(|s| {
        let d = s.def();
        let choices = d.choices.iter().map(|c| {
            dict_of! {
                "label": known_in(texts::ANSWER, c.label, &[]), "craft": or_null(c.craft.map(Craft::id)), "kit": or_null(c.kit.map(Kit::id)),
                "deadly": c.deadly,
            }
        });
        dict_of! { "id": s.id(), "name": s.word(), "desc": known(d.text, &[]), "choices": dicts(choices) }
    });
    into.set("scenes", &dicts(scenes));
    let rules = dict_of! {
        "party": PARTY_MOST as i64, "kit": KIT_MOST as i64, "pieces": MAP_PIECES, "shelf": SHELF_AT_WORK as i64,
        "retires": HERO_RETIRES, "fire_age": FIRST_FIRE_AGE.id(), "worth": RELIC_WORTH,
        "levels": HERO_LEVELS as i64, "kit_helps": KIT_HELPS, "joint": JOINT_MOST as i64,
        "fire_party": FIRE_PARTY as i64, "fire_level": FIRE_LEVEL,
    };
    into.set("road", &rules);
}
