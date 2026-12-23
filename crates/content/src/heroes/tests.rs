use super::*;
use std::collections::BTreeSet;

fn gifts() -> Vec<(&'static str, &'static str, Vec<Gift>)> {
    let mut out: Vec<_> = Knack::ALL
        .iter()
        .map(|k| (k.id(), k.def().gain, vec![k.def().gift]))
        .collect();
    out.extend(
        Relic::ALL
            .iter()
            .map(|r| (r.id(), r.def().gain, r.def().gifts.to_vec())),
    );
    out
}

/// What is promised in words is what the rule says, number for number.
#[test]
fn words_match_the_gifts() {
    let pct = |v: f32| format!("{:.0}%", v * 100.0);
    for (id, gain, gifts) in gifts() {
        for g in gifts {
            let must: Vec<String> = match g {
                Gift::Craft(c, n) => vec![format!("+{n} {}", c.id())],
                Gift::Crafts(n) => vec![format!("+{n} to every craft")],
                Gift::Squad { attack, hp, speed } => [(attack, "harder"), (hp, "more health"), (speed, "faster")]
                    .iter()
                    .filter(|(v, _)| *v > 0.0)
                    .flat_map(|(v, w)| [pct(*v), w.to_string(), "squad they lead".into()])
                    .collect(),
                Gift::Home(e) => {
                    assert!(gain.starts_with(&hm_words::english(&e.describe())), "{id}: {gain}");
                    vec!["while at home".into()]
                }
                Gift::Thrift(v) => vec![pct(v), "less food and gold".into()],
                Gift::Swift(v) => vec![pct(v), "travels".into()],
                Gift::Haul(v) => vec![pct(v), "more gold and goods".into()],
                Gift::Keen(v) => vec![pct(v), "more experience".into()],
                Gift::Teach(v) => vec![pct(v), "others".into()],
                Gift::Tough => vec!["half the time".into()],
                Gift::Nurse(v) => vec![pct(v), "wounds".into()],
                Gift::Escape => vec!["Never dies".into()],
            };
            for m in must {
                assert!(gain.contains(&m), "{id} should say {m}: {gain}");
            }
        }
    }
    for k in Kit::ALL {
        assert!(k.def().gain.contains(&format!("+{:.0}%", KIT_HELPS * 100.0)), "{k:?}");
    }
    assert!(Kit::Remedies.def().gain.contains(&pct(REMEDIES_SPARE)));
}

#[test]
fn relics_do_little() {
    for r in Relic::ALL {
        let d = r.def();
        assert!(!d.shown.is_empty() && !d.gifts.is_empty(), "{r:?}");
        for e in d.shown {
            let v = match *e {
                Effect::Happiness(v) | Effect::Health(v) | Effect::Vision(v) => v / 100.0,
                Effect::FoodOutput(v)
                | Effect::GatherOutput(v)
                | Effect::IndustryOutput(v)
                | Effect::GoldIncome(v)
                | Effect::Knowledge(v)
                | Effect::Culture(v)
                | Effect::PopGrowth(v)
                | Effect::Storage(v)
                | Effect::BuildSpeed(v)
                | Effect::UnitAttack(v)
                | Effect::UnitSpeed(v)
                | Effect::TradeIncome(v) => v,
                other => panic!("{r:?}: is {other:?} modest?"),
            };
            assert!(v > 0.0 && v <= 0.04, "{r:?}");
        }
    }
    for s in Slot::ALL {
        assert!(Relic::ALL.iter().filter(|r| r.def().slot == *s).count() >= 5, "{s:?}");
    }
}

#[test]
fn every_scene_has_a_careful_way_and_is_used_once() {
    let mut used: Vec<Scene> = Scene::TRAIL.to_vec();
    used.push(Scene::OtherLanterns);
    for q in Quest::ALL {
        used.extend(q.def().scenes);
    }
    assert_eq!(used.len(), Scene::COUNT);
    assert_eq!(used.iter().collect::<BTreeSet<_>>().len(), Scene::COUNT);
    for s in Scene::ALL {
        let [a, b, last] = &s.def().choices;
        for c in [a, b] {
            assert!(c.craft.is_some() && (3..=8).contains(&c.hard), "{s:?}: {}", c.label);
            assert!(!c.win.text.is_empty() && !c.lose.text.is_empty());
            assert!(!c.win.finds.contains(&Find::Wound), "{s:?}: {}", c.label);
            if c.deadly {
                assert!(c.lose.finds.contains(&Find::Wound), "{s:?}: {}", c.label);
            }
        }
        assert!(a.craft != b.craft, "{s:?} asks the same thing twice");
        assert!(
            last.craft.is_none() && !last.deadly && !last.win.finds.contains(&Find::Wound),
            "{s:?}"
        );
    }
    // Each kit is of use somewhere, and so is each craft.
    let choices = || Scene::ALL.iter().flat_map(|s| &s.def().choices);
    for k in Kit::ALL {
        assert!(choices().filter(|c| c.kit == Some(*k)).count() >= 3, "{k:?}");
    }
    for k in Craft::ALL {
        assert!(choices().filter(|c| c.craft == Some(*k)).count() >= 7, "{k:?}");
    }
}

#[test]
fn every_knack_can_be_learnt() {
    let mut offered = BTreeSet::new();
    for c in Calling::ALL {
        for pair in c.def().knacks {
            assert!(pair[0] != pair[1]);
            offered.extend(pair);
        }
    }
    assert_eq!(offered.len(), Knack::COUNT);
}

#[test]
fn lines_are_fit_to_print() {
    let mut lines: Vec<&str> = vec![];
    for s in Scene::ALL {
        lines.push(s.def().text);
        for c in &s.def().choices {
            lines.extend([c.label, c.win.text]);
            if c.craft.is_some() {
                lines.push(c.lose.text);
            }
        }
    }
    for q in Quest::ALL {
        lines.extend([q.def().desc, q.def().rumour, q.def().fades]);
    }
    lines.extend(Relic::ALL.iter().map(|r| r.def().desc));
    lines.extend(Knack::ALL.iter().map(|k| k.def().desc));
    lines.extend(Calling::ALL.iter().map(|k| k.def().desc));
    lines.extend(Kit::ALL.iter().map(|k| k.def().desc));
    lines.extend(Craft::ALL.iter().map(|k| k.desc()));
    lines.extend(ASKS.iter().chain(&STRANGERS).copied().flatten());
    lines.extend(HERO_STONES);
    let known = ["name", "town", "realm"];
    let mut seen = BTreeSet::new();
    for l in lines {
        assert!(!l.contains(['\u{2014}', '\u{2013}', '\t']) && !l.contains("  "), "{l}");
        assert!(l.trim() == l && (3..260).contains(&l.len()), "{} letters: {l}", l.len());
        assert!(seen.insert(l), "twice: {l}");
        for part in l.split('{').skip(1) {
            let key = part.split('}').next().unwrap();
            assert!(known.contains(&key), "nobody fills in {{{key}}}: {l}");
        }
    }
}
