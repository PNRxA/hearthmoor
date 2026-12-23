use super::*;
use crate::{BuildingKind, Culture, Season};

/// Every line there is, with the table it comes from.
fn all() -> Vec<(String, &'static str)> {
    let mut out: Vec<(String, &'static str)> = Vec::new();
    let mut add = |from: String, lines: &[&'static str]| out.extend(lines.iter().map(|l| (from.clone(), *l)));
    for c in Cue::ALL {
        add(format!("cue {c:?}"), c.lines());
    }
    for n in Nature::ALL {
        add(format!("nature {n:?}"), n.lines());
        add(format!("nature {n:?}"), &[n.desc()]);
    }
    for c in Chapter::ALL {
        add(format!("chapter {c:?}"), c.lines());
    }
    for f in Fame::ALL {
        add(format!("fame {f:?}"), f.def().epitaphs);
        add(format!("fame {f:?}"), &[f.def().desc, f.def().news]);
    }
    let mut jobs: Vec<&'static str> = Vec::new();
    for k in BuildingKind::ALL {
        let j = job_in(*k);
        if !jobs.contains(&j.title) {
            jobs.push(j.title);
            add(format!("job {}", j.title), j.lines);
        }
    }
    add("job".into(), BUILDER.lines);
    for j in [&JOBLESS, &GOVERNOR, &AGENT, &HERO, &MARCHER] {
        add("job".into(), j.lines);
    }
    for n in News::ALL {
        for s in n.stories() {
            add(format!("news {n:?}"), &[s.0, s.1]);
        }
    }
    for s in QUIET {
        add("quiet".into(), &[s.0, s.1]);
    }
    for l in Letter::ALL {
        add(format!("letter {l:?}"), l.lines());
    }
    for s in Season::ALL {
        add("weather".into(), forecasts(*s));
    }
    for (name, list) in [
        ("mastheads", MASTHEADS),
        ("mottoes", MOTTOES),
        ("small news", SMALL_NEWS),
        ("ads", ADS),
        ("epitaphs", EPITAPHS),
        ("fallen", EPITAPHS_FALLEN),
        ("plinths", PLINTHS),
        ("feast", AT_THE_FEAST),
        ("feuds", FEUD_CAUSES),
        ("friends", FRIEND_CAUSES),
        ("pins", PIN_DIED),
        ("taken", TAKEN),
        ("offices", &[NO_LONGER_WAITING, TOOK_OVER_ERRANDS]),
        ("book", BOOK_DIED),
        ("book", BOOK_STATUE),
        ("pins", PIN_FELL),
        ("pins", PIN_LEFT),
        ("born", REGISTER_BORN),
        ("wed", REGISTER_WED),
        ("died", REGISTER_DIED),
        ("came", REGISTER_CAME),
    ] {
        add(name.into(), list);
    }
    out
}

#[test]
fn lines_are_fit_to_print() {
    let lines = all();
    assert!(lines.len() > 700, "{} lines", lines.len());
    let known = [
        "name", "other", "town", "realm", "thing", "place", "family", "faith", "n",
    ];
    let mut seen = std::collections::BTreeSet::new();
    for (from, l) in &lines {
        assert!(
            !l.contains(['\u{2014}', '\u{2013}', '\t']) && !l.contains("  "),
            "{from}: {l}"
        );
        assert!(l.trim() == *l && l.len() > 2, "{from}: {l}");
        assert!(l.len() < 230, "{from} is too long for a card: {l}");
        assert!(seen.insert(*l), "{from} is there twice: {l}");
        for part in l.split('{').skip(1) {
            let key = part.split('}').next().unwrap();
            assert!(known.contains(&key), "{from}: nobody fills in {{{key}}}: {l}");
        }
        // Anybody may turn out to be the subject.
        for word in l.split(|c: char| !c.is_alphabetic()) {
            let gendered = ["he", "him", "his", "himself", "herself", "hers"];
            assert!(!gendered.contains(&word.to_lowercase().as_str()), "{from}: {l}");
        }
    }
}

#[test]
fn nobody_has_to_say_the_same_thing_twice_in_a_row() {
    for c in Cue::ALL {
        assert!(c.lines().len() >= 2, "{c:?}");
    }
    for n in Nature::ALL {
        assert!(n.lines().len() >= 4, "{n:?}");
    }
    for k in BuildingKind::ALL {
        assert!(job_in(*k).lines.len() >= 2, "{k:?}");
    }
}

#[test]
fn names_and_looks_hold_together() {
    for c in Culture::ALL {
        let n = c.names();
        for list in [n.women, n.men, n.families] {
            assert!((35..=256).contains(&list.len()), "{c:?}");
            let mut all = list.to_vec();
            all.sort();
            all.dedup();
            assert_eq!(all.len(), list.len(), "{c:?} has a name twice");
        }
    }
    assert!(LOOKS.iter().any(|l| l.woman) && LOOKS.iter().any(|l| !l.woman));
    for l in LOOKS {
        assert!(l.figures.iter().all(|f| usize::from(*f) < FIGURES));
    }
    assert_eq!([stage(3), stage(15), stage(59), stage(60)], [0, 1, 1, 2]);
}

#[test]
fn famous_people_help_only_a_little() {
    for f in Fame::ALL {
        for e in f.def().effects {
            let text = hm_words::english(&e.describe());
            let n: f32 = text[1..].split(['%', ' ']).next().unwrap().parse().unwrap();
            assert!(text.starts_with('+') && (1.0..=3.0).contains(&n), "{f:?}: {text}");
        }
        assert!(f.def().epitaphs.len() >= 2);
    }
}

#[test]
fn filling_in() {
    let with = [("name", "Tom"), ("n", "4")];
    let say = |line| hm_words::english(&fill(line, &with));
    assert_eq!(say("{name} is {n}, says {name}."), "Tom is 4, says Tom.");
    assert_eq!(say("{who}? {"), "{who}? {");
    assert_eq!(say("plain"), "plain");
}
