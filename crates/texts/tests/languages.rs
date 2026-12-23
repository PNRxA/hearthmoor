//! The files for translators fit the game, and the fonts have every letter they need.

use hm_texts::{Font, check, collect, languages, root, template};
use hm_words::{Catalog, po::File};
use std::{collections::BTreeSet, fs};

fn read(path: &std::path::Path) -> File {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    File::read(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn the_template_has_every_text_and_no_other() {
    let (all, trouble) = collect();
    assert!(trouble.is_empty(), "{}", trouble.join("\n"));
    // Through its written form, where empty notes and the like are gone.
    let all = File::read(&all.write()).unwrap();
    let there = read(&template());
    let keys = |f: &File| -> BTreeSet<String> { f.entries.iter().map(|e| format!("{:?}", e.key())).collect() };
    let (want, have) = (keys(&all), keys(&there));
    let run = "Run `cargo run --release -p hm-texts -- update`";
    assert!(
        want == have,
        "{run}. Missing: {:#?}, not used: {:#?}",
        want.difference(&have).collect::<Vec<_>>(),
        have.difference(&want).collect::<Vec<_>>()
    );
    assert!(all == there, "Notes or plurals have changed. {run}");
}

#[test]
fn every_language_fits_the_game() {
    let template = read(&template());
    let mut wrong = Vec::new();
    for path in languages() {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let file = read(&path);
        if let Err(e) = Catalog::from_po(&file) {
            wrong.push(format!("{name}: {e}"));
        }
        if file.header("Language").map(str::trim) != Some(&name) {
            wrong.push(format!("{name}: the file has to be called like its Language"));
        }
        wrong.extend(check(&template, &file).into_iter().map(|w| format!("{name}: {w}")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn font(name: &str) -> Font {
    let path = root().join("game/assets/fonts").join(name);
    Font::read(&fs::read(&path).unwrap()).unwrap_or_else(|| panic!("{name} cannot be read"))
}

/// What the languages that are planned need besides plain English: letters and signs.
const LETTERS: [(&str, &str); 6] = [
    ("German", "ÄÖÜäöüßẞ„“‚‘»«"),
    ("French", "ÀÂÆÇÉÈÊËÎÏÔŒÙÛÜŸàâæçéèêëîïôœùûüÿ«»’"),
    ("Spanish", "ÁÉÍÑÓÚÜáéíñóúü¿¡«»ºª"),
    ("Portuguese", "ÀÁÂÃÇÉÊÍÓÔÕÚÜàáâãçéêíóôõúüºª“”"),
    ("Polish", "ĄĆĘŁŃÓŚŹŻąćęłńóśźż„”"),
    (
        "Russian",
        "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя«»„“№",
    ),
];
const SIGNS: &str = " \u{a0}!\"#%&'()*+,-./0123456789:;<=>?@[\\]_{|}~°·×…–‘’“”€";

#[test]
fn the_fonts_have_the_letters_of_the_planned_languages() {
    let plain: String = ('A'..='Z').chain('a'..='z').collect();
    // The font for great titles has no Cyrillic, and hands it on to the one for headings.
    for (name, cyrillic) in [
        ("HearthmoorBody.ttf", true),
        ("HearthmoorHeading.ttf", true),
        ("HearthmoorDisplay.ttf", false),
        ("PixelifySans.ttf", false),
    ] {
        let f = font(name);
        for (language, letters) in LETTERS.iter().chain(&[("English", plain.as_str()), ("signs", SIGNS)]) {
            if *language == "Russian" && !cyrillic || name == "PixelifySans.ttf" && *language == "signs" {
                continue;
            }
            let missing = f.missing(letters);
            assert!(missing.is_empty(), "{name} lacks {missing:?} for {language}");
        }
        let missing = f.missing(&hm_words::dress_up(&plain));
        assert!(missing.is_empty(), "{name} lacks {missing:?} for the made-up language");
    }
}

/// Every letter that is written anywhere: the fonts for reading have it, or the one for the large scripts.
#[test]
fn the_fonts_have_every_letter_that_is_written() {
    let body = [font("HearthmoorBody.ttf"), font("HearthmoorHeading.ttf")];
    let mut wrong = Vec::new();
    for path in languages().into_iter().chain([template()]) {
        let file = read(&path);
        let large: Vec<Font> = match file.header("Language").and_then(|l| l.trim().split('-').next()) {
            Some("zh") => vec![font("HearthmoorSC.ttf")],
            Some("ja") => vec![font("HearthmoorJP.ttf")],
            _ => Vec::new(),
        };
        let mut lacks = BTreeSet::new();
        for e in &file.entries {
            let texts = e.said.iter().chain([&e.text]).chain(&e.many);
            for t in texts.filter(|_| !e.text.is_empty()) {
                for f in &body {
                    let missing = f.missing(t);
                    lacks.extend(missing.into_iter().filter(|c| !large.iter().any(|l| l.has(*c))));
                }
            }
        }
        if !lacks.is_empty() {
            wrong.push(format!("{}: no font has {lacks:?}", path.display()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The interface plays a fanfare for some notices, which it knows by their English text.
#[test]
fn notices_with_a_sound_are_still_called_that() {
    let hud = fs::read_to_string(root().join("game/ui/hud/hud.gd")).unwrap();
    let body = hud
        .split("func _on_notice(")
        .nth(1)
        .unwrap()
        .split("\nfunc ")
        .next()
        .unwrap();
    let template = read(&template());
    let mut seen = 0;
    for line in body.lines().filter(|l| l.contains("which.") || l.contains("which in")) {
        for part in line.split('"').skip(1).step_by(2) {
            let mut all = template
                .entries
                .iter()
                .flat_map(|e| std::iter::once(&e.text).chain(&e.many));
            assert!(all.any(|t| t.contains(part)), "no notice says {part:?}");
            seen += 1;
        }
    }
    assert!(seen > 5);
}

/// Translators save with other programs, and the English changes under their hands.
#[test]
fn an_update_loses_nothing() {
    let text = |body: &str| {
        File::read(&format!(
            "msgid \"\"\nmsgstr \"\"\n\"Language: de\\n\"\n\"Plural-Forms: nplurals=2; plural=(n != 1);\\n\"\n{body}"
        ))
        .unwrap()
    };
    let template = text(
        r#"
#. a new note
msgctxt "building"
msgid "Market"
msgstr ""

msgid "Remove this guest at once and for ever"
msgstr ""

msgid "{n} ship"
msgid_plural "{n} ships"
msgstr[0] ""
msgstr[1] ""

msgid "Something new"
msgstr ""
"#,
    );
    let old = text(
        r#"
# asked the author
msgid "Remove this guest at once for ever"
msgstr "Diesen Gast sofort entfernen"

msgid "{n} ship"
msgid_plural "{n} ships"
msgstr[0] "{n} "
"Schiff"
msgstr[1] "{n} Schiffe"

#: game/x.gd
msgctxt "building"
msgid "Market"
msgstr "Markt"

#~ msgid "Long gone"
#~ msgstr "Lange weg"
"#,
    );
    let new = hm_texts::merge(&template, &old);
    let find = |t: &str| new.entries.iter().find(|e| e.text == t).unwrap();
    assert_eq!(
        new.header("X-Checked"),
        Some("no"),
        "nobody has said that it was checked"
    );
    assert!(find("Market").is_done() && find("Market").said == ["Markt"] && find("Market").notes == ["a new note"]);
    assert_eq!(find("{n} ship").said, ["{n} Schiff", "{n} Schiffe"]);
    assert!(find("Something new").said == [""] && find("Something new").flags.is_empty());
    let changed = find("Remove this guest at once and for ever");
    assert!(
        changed.is_fuzzy() && changed.said == ["Diesen Gast sofort entfernen"],
        "a guess, which the game does not use"
    );
    assert_eq!(changed.before, ["msgid \"Remove this guest at once for ever\""]);
    assert!(
        ["Remove this guest at once for ever", "Long gone"]
            .iter()
            .all(|t| find(t).obsolete)
    );
    // Once more, from what was written.
    let again = hm_texts::merge(&template, &File::read(&new.write()).unwrap());
    assert_eq!(again.write(), new.write());

    let checked = File::read(
        &old.write()
            .replace("\"Language: de", "\"X-Checked: yes\\n\"\n\"Language: de"),
    )
    .unwrap();
    assert_eq!(hm_texts::merge(&template, &checked).header("X-Checked"), Some("yes"));
}

#[test]
fn a_new_language_is_not_checked_yet() {
    for (code, ..) in hm_texts::RULES {
        let head = hm_texts::begin(code).unwrap();
        assert_eq!(head.header("X-Checked"), Some("no"));
        assert!(!Catalog::from_po(&head).unwrap().checked);
    }
}
