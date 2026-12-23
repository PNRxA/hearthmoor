use crate::*;

fn german() -> Catalog {
    let file = po::File::read(
        r#"
msgid ""
msgstr ""
"Language: de\n"
"X-Name: Deutsch\n"
"X-Checked: yes\n"
"X-Decimal: ,\n"
"X-Thousands: .\n"
"Plural-Forms: nplurals=2; plural=(n != 1);\n"

#. The building.
#: a.rs
msgctxt "building"
msgid "Market"
msgstr "Markt"

msgid "{realm} has taken {town}."
msgstr "{town} ist an {realm} gefallen."

msgid "{n} ship"
msgid_plural "{n} ships"
msgstr[0] "{n} Schiff"
msgstr[1] "{n} Schiffe"

#, fuzzy
msgid "Peace"
msgstr "Erbse"

#~ msgid "Gone"
#~ msgstr "Weg"
"#,
    )
    .unwrap();
    Catalog::from_po(&file).unwrap()
}

#[test]
fn messages_come_out_in_any_language() {
    let de = german();
    assert!(de.checked && Catalog::source().checked && !Catalog::pseudo().checked);
    let m = say!(
        "{realm} has taken {town}.",
        town = "Oakhearth",
        realm = String::from("Aldermoor")
    );
    assert_eq!(english(&m), "Aldermoor has taken Oakhearth.");
    assert_eq!(read(&m, &de), "Oakhearth ist an Aldermoor gefallen.");
    for (n, en, german) in [
        (1, "1 ship", "1 Schiff"),
        (12_345, "12,345 ships", "12.345 Schiffe"),
        (0, "0 ships", "0 Schiffe"),
    ] {
        let m = say!(n => "{n} ship", "{n} ships");
        assert_eq!((english(&m).as_str(), read(&m, &de).as_str()), (en, german));
    }
    assert_eq!(read(&say!(in "building"; "Market"), &de), "Markt");
    assert_eq!(read(&say!("Market"), &de), "Market");
    assert_eq!(read(&say!("Peace"), &de), "Peace", "nobody has looked at it yet");
    assert_eq!(read(&say!("Gone"), &de), "Gone");
}

#[test]
fn messages_stand_in_messages_and_in_text() {
    let de = german();
    let ships = say!(2 => "{n} ship", "{n} ships");
    let m = say!(
        "{realm} has taken {town}.",
        realm = "A",
        town = say!(in "building"; "Market")
    );
    assert_eq!(
        read(&format!("{ships}: {m}!"), &de),
        "2 Schiffe: Markt ist an A gefallen.!"
    );
    assert_eq!(
        english("An old line, from before {n}."),
        "An old line, from before {n}."
    );
    let list = ["a".to_string(), say!(in "building"; "Market"), "c".into()];
    assert_eq!(english(&words(&list)), "a, Market and c");
    assert_eq!(english(&many(&list)), "a, Market, c");
    assert_eq!(english(&words::<&str>(&[])), "");
}

#[test]
fn numbers_are_written_as_usual() {
    let de = german();
    let m = say!(
        "{a} {b} {c}",
        a = num(1234.56, 1),
        b = signed(-0.01, 1),
        c = signed(3.0_f32, 0)
    );
    assert_eq!(english(&m), "1,234.6 +0.0 +3");
    assert_eq!(read(&m, &de), "1.234,6 +0,0 +3");
    let spanish = Style {
        decimal: ",".into(),
        thousands: ".".into(),
        first_group: 2,
    };
    let write = |n: &str| {
        let mut out = String::new();
        spanish.write(n, &mut out);
        out
    };
    assert_eq!((write("1234"), write("12345")), ("1234".into(), "12.345".into()));
}

#[test]
fn places_that_nobody_fills_are_left() {
    let m = known("Press {cam} with {name} { and }", &[("name", &"Tom")]);
    assert_eq!(english(&m), "Press {cam} with Tom { and }");
    assert_eq!(places("Press {cam} with {name} { and {x"), ["cam", "name"]);
    assert_eq!(known("", &[]), "");
}

#[test]
fn a_name_cannot_pose_as_a_message() {
    // Names never have control characters, and texts lose them here.
    assert_eq!(english(&known("a\u{e}b\u{1e}c", &[])), "abc");
}

#[test]
fn broken_messages_do_no_harm() {
    let whole = say!(3 => "{n} ship of {name}", "{n} ships of {name}", name = say!(in "x"; "Tom {a}", a = num(1.5, 1)));
    let chars: Vec<char> = whole.chars().collect();
    for i in 0..chars.len() {
        for part in [&chars[..i], &chars[i..], &[&chars[..i], &chars[i + 1..]].concat()[..]] {
            let out = english(&part.iter().collect::<String>());
            assert!(!out.contains(|c: char| c.is_control()), "{out:?}");
        }
    }
    english(&"\u{e}".repeat(100_000));
    // Every level doubles what is in it.
    let mut m = "x".repeat(100);
    for _ in 0..30 {
        m = known("{a}{a}", &[("a", &m)]);
    }
    assert!(english(&m).len() < 200_000);
}

/// The server may be a stranger's. On the old way of reading, each of these took from seconds to an hour or became gigabytes.
#[test]
fn no_text_takes_long_to_read() {
    let start = std::time::Instant::now();
    let long = 4 << 20;
    let places = (0..20_000).map(|i| format!("\u{1e}a{i}\u{1f}")).collect::<String>();
    for text in [
        "{".repeat(long),
        format!("{}\u{1e}a\u{1f}{}", "{a}".repeat(1_000), "x".repeat(10_000)),
        "{a".repeat(long / 2),
        "{a}".repeat(long / 3),
        format!("{}{places}", "{a}".repeat(10_000)),
        "a\u{1d}".repeat(long / 2),
        "\u{e}".repeat(long),
        "\u{1e}n\u{1f}\u{5}1".repeat(long / 5),
    ] {
        let read = english(&format!("\u{e}{text}\u{f}"));
        assert!(read.len() <= 8 * 1024, "{}", read.len());
    }
    for text in ["{", "[", "{[", "{a} ["] {
        dress_up(&text.repeat(long / text.len()));
    }
    // A translation that is nothing but places, said very often.
    let mut de = german();
    let entry = po::Entry {
        text: "a".into(),
        said: vec!["{x}".repeat(34)],
        ..Default::default()
    };
    de.add(&po::File { entries: vec![entry] });
    let often = "\u{e}a\u{f}".repeat(2_000);
    for _ in 0..long / often.len() {
        read(&often, &de);
    }
    // Every level doubles what is in it, and there are as many of them as one frame from a server can hold.
    let mut m = "x".to_string();
    for _ in 0..30 {
        m = known("{a}{a}", &[("a", &m)]);
    }
    let all: usize = (0..long / m.len()).map(|_| english(&m).len()).sum();
    assert!(all < 40 * long, "{all}");
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
}

#[test]
fn long_lists_are_read_to_their_end() {
    let all: Vec<_> = (0..32).map(|i| format!("{i:я>100}")).collect();
    let list = english(&words(&all));
    assert!(all.iter().all(|a| list.contains(a.as_str())), "{list}");
}

#[test]
fn a_translation_is_not_a_book() {
    let mut de = german();
    let said = |n: usize| vec!["x".repeat(n)];
    let entry = |text: &str, n| po::Entry {
        text: text.into(),
        said: said(n),
        ..Default::default()
    };
    de.add(&po::File {
        entries: vec![entry("a", 105), entry("b", 104)],
    });
    assert_eq!(read(&say!("a"), &de), "a");
    assert_eq!(read(&say!("b"), &de).len(), 104);
}

#[test]
fn plural_rules_of_many_languages() {
    let rule = |r: &str, ns: &[u32]| -> Vec<usize> {
        let p = Plural::parse(r).unwrap();
        ns.iter().map(|n| p.form(f64::from(*n))).collect()
    };
    let slavic =
        "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);";
    assert_eq!(
        rule(slavic, &[1, 2, 5, 11, 12, 21, 22, 25, 111]),
        [0, 1, 2, 2, 2, 0, 1, 2, 2]
    );
    let polish = "nplurals=3; plural=(n==1 ? 0 : n%10>=2 && n%10<=4 && (n%100<12 || n%100>14) ? 1 : 2);";
    assert_eq!(rule(polish, &[1, 2, 5, 12, 21, 22]), [0, 1, 2, 2, 2, 1]);
    assert_eq!(rule("nplurals=2; plural=(n > 1);", &[0, 1, 2]), [0, 0, 1]);
    assert_eq!(rule("nplurals=1; plural=0;", &[0, 1, 2]), [0, 0, 0]);
    assert_eq!(Plural::default().form(1.5), 1);
    // More than any whole number.
    assert_eq!(Plural::default().form(f64::INFINITY), 1);
    for bad in [
        "",
        "nplurals=2;",
        "nplurals=2; plural=(n",
        "nplurals=0; plural=0",
        "nplurals=2; plural=m",
    ] {
        assert_eq!(Plural::parse(bad), None, "{bad}");
    }
    assert_eq!(
        Plural::parse(&format!("nplurals=2; plural={}n", "(".repeat(100_000))),
        None
    );
    assert_eq!(
        Plural::parse(&format!("nplurals=2; plural={}n", "!".repeat(100_000))),
        None
    );
}

#[test]
fn files_survive_reading_and_writing() {
    let file = po::File {
        entries: vec![
            po::Entry {
                said: vec!["Language: de\nX-Name: Deutsch\n".into()],
                ..Default::default()
            },
            po::Entry {
                remarks: vec!["mine".into()],
                notes: vec!["About \"this\"".into()],
                origins: vec!["a.gd".into()],
                flags: vec!["fuzzy".into()],
                before: vec!["msgid \"b\"".into()],
                context: Some("c".into()),
                text: "two\nlines \\ \"x\"".into(),
                many: Some("many".into()),
                said: vec!["1".into(), "2\t".into()],
                obsolete: false,
            },
            po::Entry {
                text: "old\nline".into(),
                said: vec!["alt".into()],
                obsolete: true,
                ..Default::default()
            },
        ],
    };
    assert_eq!(po::File::read(&file.write()).unwrap(), file);
    assert_eq!(file.header("X-Name"), Some("Deutsch"));
    for bad in [
        "msgid \"a",
        "msgstr",
        "\"a\"",
        "msgid \"a\"",
        "msgid \"\\q\"\nmsgstr \"\"",
        "msgid \"a\"\nmsgstr[1] \"\"",
    ] {
        assert!(po::File::read(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_pseudo_language_is_longer_and_keeps_its_places() {
    let text = "Realm ({panel_realm}): <<Click|Point at>> the [b]hall[/b] of {town}, please";
    let out = dress_up(text);
    assert_eq!(places(&out), places(text));
    assert!(out.contains("[b]") && out.contains("<<") && out.contains("|") && out.contains(">>"));
    let letters = |t: &str| t.chars().filter(|c| c.is_alphabetic()).count() as f32;
    assert!(
        letters(&dress_up("A long sentence about the harvest."))
            >= 1.35 * letters("A long sentence about the harvest.")
    );
    assert_eq!(read(&say!("Hi {name}", name = "Tom"), &Catalog::pseudo()), "Ĥî Tom");
}
