//! Finds every text of the game, for translators. See `docs/TRANSLATING.md`.
//!
//! Texts stand in three places: the tables of `hm-content`, `say!` and `mark!` in Rust, and `Say` in GDScript. [`collect`] gathers
//! them into the template `game/lang/hearthmoor.pot`, [`merge`] brings a language up to date with it, and [`check`] looks for what a
//! translation could break.

mod check;
mod font;
mod gd;
mod rust;
mod scan;

pub use check::check;
pub use font::Font;

use hm_words::po::{Entry, File};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

/// One text as it was found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub context: Option<String>,
    pub text: String,
    pub many: Option<String>,
    pub note: String,
}

/// Where the repository is.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("a crate lies in crates/")
        .into()
}
pub fn folder() -> PathBuf {
    root().join("game/lang")
}
pub fn template() -> PathBuf {
    folder().join("hearthmoor.pot")
}

/// The files of all languages.
pub fn languages() -> Vec<PathBuf> {
    let mut all: Vec<_> = fs::read_dir(folder())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "po"))
        .collect();
    all.sort();
    all
}

/// Every text there is, as a template, and what is wrong with how it is written.
pub fn collect() -> (File, Vec<String>) {
    let mut all = Gather::default();
    for t in hm_content::texts::all() {
        all.add(
            Found {
                context: t.context.map(String::from),
                text: t.text,
                many: None,
                note: t.note,
            },
            "crates/content",
        );
    }
    let root = root();
    let mut files = Vec::new();
    for folder in ["crates", "game/ui", "game/scenes"] {
        walk(&root.join(folder), &mut files);
    }
    files.sort();
    let (mut asked, mut bare) = (Vec::new(), Vec::new());
    let looks = gd::looks(&fs::read_to_string(root.join("game/ui/core/theme_builder.gd")).unwrap_or_default());
    for path in files {
        let name = path.strip_prefix(&root).expect("it was found there");
        let name = name.to_string_lossy().replace('\\', "/");
        // Texts of tests are nobody's business, and those of these two are about texts.
        let about =
            name.starts_with("crates/texts/") || name.starts_with("crates/words/") && !name.ends_with("message.rs");
        if about || name.contains("/tests/") || name.ends_with("/tests.rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap_or_default();
        if name.ends_with(".toml") {
            continue;
        }
        let (found, trouble) = match path.extension().and_then(|e| e.to_str()) {
            Some("rs") => {
                // Everything that the world says to players comes from here. Elsewhere there are logs and errors for developers.
                if name.starts_with("crates/sim/") {
                    bare.extend(rust::bare(&source).into_iter().map(|b| (name.clone(), b)));
                }
                rust::texts(&source)
            }
            _ => {
                if !name.ends_with("theme_builder.gd") {
                    bare.extend(gd::bare(&source, &looks).into_iter().map(|b| (name.clone(), b)));
                }
                if !name.ends_with("core/ui.gd") {
                    let clipped = gd::clipped(&source).into_iter();
                    let how = "clip_text cuts a text without a sign. Use Ui.clip";
                    all.trouble.extend(clipped.map(|line| format!("{name}:{line}: {how}")));
                }
                asked.extend(gd::contexts(&source).into_iter().map(|c| (name.clone(), c)));
                gd::texts(&source)
            }
        };
        all.trouble.extend(trouble.into_iter().map(|t| format!("{name}:{t}")));
        for f in found {
            all.add(f, &name);
        }
    }
    for (name, (line, context)) in asked {
        if !all.entries.iter().any(|e| e.context.as_ref() == Some(&context)) {
            all.trouble
                .push(format!("{name}:{line}: no text has the context {context:?}"));
        }
    }
    // Lines of a table are texts of their own.
    let mut known: BTreeSet<&str> = BTreeSet::new();
    for e in &all.entries {
        known.extend(
            [e.text.as_str()]
                .into_iter()
                .chain(e.many.as_deref())
                .chain(e.context.as_deref()),
        );
    }
    let forgotten = bare.into_iter().filter(|(_, (_, text))| {
        let lines = text.contains('\n') && text.split('\n').all(|l| l == "---" || known.contains(l));
        !lines && !known.contains(text.as_str())
    });
    let forgotten: Vec<String> = forgotten
        .map(|(name, (line, text))| {
            format!("{name}:{line}: players would read {text:?} in English. Use Say, or say! in Rust")
        })
        .collect();
    all.trouble.extend(forgotten);
    examples(&root, &mut all);
    let mut entries = vec![Entry {
        said: vec![
            "Project-Id-Version: Hearthmoor\nMIME-Version: 1.0\nContent-Type: text/plain; charset=UTF-8\nContent-Transfer-Encoding: 8bit\n"
                .into(),
        ],
        notes: vec!["Made by hm-texts. Read docs/TRANSLATING.md first.".into()],
        ..Entry::default()
    }];
    entries.extend(all.entries);
    (File { entries }, all.trouble)
}

/// What the maps, scenarios and mods say that come with the game as examples.
fn examples(root: &Path, all: &mut Gather) {
    /// These are texts. Everything else in quotes is an id or a name of somebody.
    const TEXTS: [&str; 15] = [
        "name", "about", "tagline", "setup", "goal", "twist", "hint", "text", "result", "nothing", "bronze", "silver",
        "gold", "tale", "warning",
    ];
    fn gather(v: &toml::Table, origin: &str, all: &mut Gather) {
        for (key, v) in v {
            match v {
                toml::Value::String(s) if TEXTS.contains(&key.as_str()) => all.add(
                    Found {
                        text: s.trim().into(),
                        note: "in an example that comes with the game".into(),
                        ..Found::default()
                    },
                    origin,
                ),
                // Realms have names of their own.
                toml::Value::Table(t) if key != "realm" => gather(t, origin, all),
                toml::Value::Array(a) if key != "realm" => {
                    a.iter()
                        .filter_map(|v| v.as_table())
                        .for_each(|t| gather(t, origin, all));
                }
                _ => {}
            }
        }
    }
    let mut files = Vec::new();
    walk(&root.join("crates/mods/samples"), &mut files);
    files.sort();
    for path in files {
        let name = path.strip_prefix(root).expect("it was found there");
        let name = name.to_string_lossy().replace('\\', "/");
        match fs::read_to_string(&path).unwrap_or_default().parse::<toml::Table>() {
            Ok(t) => gather(&t, &name, all),
            Err(e) => all.trouble.push(format!("{name}: {e}")),
        }
    }
}

fn walk(folder: &Path, into: &mut Vec<PathBuf>) {
    for e in fs::read_dir(folder).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, into);
        } else if p.extension().is_some_and(|e| e == "rs" || e == "gd" || e == "toml") {
            into.push(p);
        }
    }
}

#[derive(Default)]
struct Gather {
    entries: Vec<Entry>,
    places: BTreeMap<(Option<String>, String), usize>,
    trouble: Vec<String>,
}

impl Gather {
    fn add(&mut self, f: Found, origin: &str) {
        if let Some(why) = check::of_source(&f) {
            self.trouble.push(format!("{origin}: {:?}: {why}", f.text));
        }
        let at = *self
            .places
            .entry((f.context.clone(), f.text.clone()))
            .or_insert_with(|| {
                self.entries.push(Entry {
                    context: f.context.clone(),
                    text: f.text.clone(),
                    many: f.many.clone(),
                    said: vec![String::new(); if f.many.is_some() { 2 } else { 1 }],
                    ..Entry::default()
                });
                self.entries.len() - 1
            });
        let e = &mut self.entries[at];
        if e.many != f.many {
            self.trouble.push(format!(
                "{origin}: {:?} has another plural in {}",
                f.text,
                e.origins.join(", ")
            ));
        }
        if !f.note.is_empty() && !e.notes.contains(&f.note) {
            e.notes.push(f.note);
        }
        if !e.origins.iter().any(|o| o == origin) {
            e.origins.push(origin.into());
        }
    }
}

/// How much two texts have in common, in percent of their words.
fn alike(a: &str, b: &str) -> usize {
    let (a, mut b): (Vec<_>, Vec<_>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    let all = a.len() + b.len();
    let same = a
        .iter()
        .filter(|w| b.iter().position(|x| x == *w).map(|i| b.swap_remove(i)).is_some());
    same.count() * 200 / all.max(1)
}

/// Brings a language up to date with the template. What it says already stays, also for texts that are gone, in case they come back.
pub fn merge(template: &File, old: &File) -> File {
    let mut head = old
        .entries
        .iter()
        .find(|e| e.text.is_empty() && e.context.is_none())
        .cloned()
        .unwrap_or_default();
    // Nobody has checked a language that does not say so.
    if let Some(h) = head.said.first_mut().filter(|_| old.header("X-Checked").is_none()) {
        if !h.is_empty() && !h.ends_with('\n') {
            h.push('\n');
        }
        h.push_str("X-Checked: no\n");
    }
    let forms = check::forms(old).unwrap_or(1);
    let known: BTreeMap<_, _> = old
        .entries
        .iter()
        .filter(|e| !e.text.is_empty())
        .map(|e| (e.key(), e))
        .collect();
    let there: BTreeSet<_> = template.entries.iter().map(Entry::key).collect();
    let mut gone: Vec<&Entry> = old
        .entries
        .iter()
        .filter(|e| {
            !e.text.is_empty() && !there.contains(&e.key()) && !e.is_fuzzy() && e.said.iter().all(|s| !s.is_empty())
        })
        .collect();
    let mut entries = vec![head];
    for t in &template.entries {
        if t.text.is_empty() {
            continue;
        }
        let mut e = t.clone();
        e.said = vec![String::new(); if t.many.is_some() { forms } else { 1 }];
        if let Some(k) = known.get(&t.key()) {
            e.remarks.clone_from(&k.remarks);
            e.flags.clone_from(&k.flags);
            e.before.clone_from(&k.before);
            if k.many.is_some() == t.many.is_some() && k.said.len() == e.said.len() {
                e.said.clone_from(&k.said);
                if k.many != t.many && k.is_done() {
                    e.flags.push("fuzzy".into());
                }
            }
        }
        // A text that is new, or only changed a little: then the old translation is a good start.
        if e.said.iter().all(String::is_empty) {
            let fits = |k: &&Entry| k.many.is_some() == t.many.is_some() && k.said.len() == e.said.len();
            let like = gone.iter().enumerate().filter(|(_, k)| fits(k));
            let best = like
                .map(|(i, k)| (alike(&k.text, &t.text), i))
                .filter(|b| b.0 >= 70)
                .max_by_key(|b| b.0);
            if let Some((_, i)) = best {
                let k = gone.swap_remove(i);
                e.said.clone_from(&k.said);
                e.before = k.as_before();
                e.flags = vec!["fuzzy".into()];
            }
        }
        entries.push(e);
    }
    for k in &old.entries {
        if !k.text.is_empty() && !there.contains(&k.key()) && k.said.iter().any(|s| !s.is_empty()) {
            entries.push(Entry {
                obsolete: true,
                notes: Vec::new(),
                origins: Vec::new(),
                ..k.clone()
            });
        }
    }
    File { entries }
}

/// The header of a new language: its code, what it calls itself, its plural rule and how it writes numbers.
pub const RULES: &[(&str, &str, &str, &str, &str)] = &[
    ("de", "Deutsch", "nplurals=2; plural=(n != 1);", ",", "."),
    ("fr", "Français", "nplurals=2; plural=(n > 1);", ",", "space"),
    ("es", "Español", "nplurals=2; plural=(n != 1);", ",", "."),
    ("pt-BR", "Português (Brasil)", "nplurals=2; plural=(n > 1);", ",", "."),
    ("it", "Italiano", "nplurals=2; plural=(n != 1);", ",", "."),
    ("nl", "Nederlands", "nplurals=2; plural=(n != 1);", ",", "."),
    (
        "pl",
        "Polski",
        "nplurals=3; plural=(n==1 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);",
        ",",
        "space",
    ),
    (
        "cs",
        "Čeština",
        "nplurals=3; plural=(n==1) ? 0 : (n>=2 && n<=4) ? 1 : 2;",
        ",",
        "space",
    ),
    (
        "ru",
        "Русский",
        "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<10 || n%100>=20) ? 1 : 2);",
        ",",
        "space",
    ),
    ("zh-CN", "简体中文", "nplurals=1; plural=0;", ".", ","),
    ("ja", "日本語", "nplurals=1; plural=0;", ".", ","),
];

/// A language nobody has begun yet, with nothing in it.
pub fn begin(code: &str) -> Option<File> {
    let (code, name, plural, decimal, thousands) = RULES.iter().find(|r| r.0 == code)?;
    // These write "1000" but "10 000".
    let first = if matches!(*code, "es" | "pl") {
        "X-First-Group: 2\n"
    } else {
        ""
    };
    let head = format!(
        "Project-Id-Version: Hearthmoor\nLanguage: {code}\nX-Name: {name}\nMIME-Version: 1.0\nContent-Type: text/plain; charset=UTF-8\nContent-Transfer-Encoding: 8bit\nPlural-Forms: {plural}\nX-Decimal: {decimal}\nX-Thousands: {thousands}\n{first}X-Checked: no\n"
    );
    Some(File {
        entries: vec![Entry {
            said: vec![head],
            ..Entry::default()
        }],
    })
}
