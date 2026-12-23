//! What a mod says in other languages: `lang/de.po`, in the format of the game itself.

use crate::{
    limits,
    read::{Problem, Problems, unseen},
};
use hm_content::texts::title_inside;
use hm_words::{po, say};
use std::collections::{BTreeMap, BTreeSet};
use toml::{Table, Value};

/// Reads one language. What cannot be used is a problem of the mod, like everything else in it.
pub fn read(name: &str, code: &str, bytes: &[u8]) -> Result<po::File, Problems> {
    let wrong = |what: String| vec![Problem::new(name, "", what)];
    if bytes.len() > limits::FILE {
        let most = limits::FILE / 1024;
        return Err(wrong(say!(
            "This file is too large. It may have {most} KB at most.",
            most
        )));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| wrong(say!("This file is not UTF-8 text.")))?;
    let file = po::File::read(text).map_err(|e| {
        let why = e.to_string();
        wrong(say!("This is not a file of translations: {why}.", why))
    })?;
    if file
        .header("Language")
        .map(|l| l.trim().to_lowercase().replace('_', "-"))
        .as_deref()
        != Some(code)
    {
        return Err(wrong(say!(
            "The file has to be called like the \"Language\" in its first lines."
        )));
    }
    let mut problems = Problems::new();
    let texts = file.entries.iter().filter(|e| !e.text.is_empty());
    for (text, said) in texts.flat_map(|e| e.said.iter().map(move |s| (&e.text, s))) {
        // What is a name in one language is one in the other: as short, and in one line.
        let short = text.chars().count() <= limits::NAME;
        let most = if short { limits::NAME } else { limits::TEXT } * 2;
        let what = if said.chars().any(unseen) {
            say!("This text has invisible control characters in it.")
        } else if said.contains(['[', ']']) {
            say!("Square brackets cannot be used in texts.")
        } else if said.contains('\n') && !text.contains('\n') {
            say!("This text has to stay in one line, like the one it translates.")
        } else if said.chars().count() > most {
            let n = said.chars().count();
            say!("This text has {n} characters. There is room for {most}.", n, most)
        } else {
            continue;
        };
        problems.push(Problem::new(
            name,
            &said
                .chars()
                .filter(|c| !unseen(*c) && *c != '\n')
                .take(30)
                .collect::<String>(),
            what,
        ));
        if problems.len() >= limits::PROBLEMS {
            break;
        }
    }
    if problems.is_empty() { Ok(file) } else { Err(problems) }
}

/// What the buildings or units of a mod are called.
fn names<'a>(v: &'a Value, into: &mut Vec<&'a str>) {
    match v {
        Value::Array(a) => a.iter().for_each(|v| names(v, into)),
        Value::Table(t) => {
            into.extend(t.get("name").and_then(Value::as_str).map(str::trim));
            t.values().for_each(|v| names(v, into));
        }
        _ => {}
    }
}

/// Leaves only what the mod itself says. The words of the game are not its business.
///
/// Within a sentence the game writes "tea house" for a "Tea House". A mod may translate that as well, and otherwise its name is said there.
pub fn keep_own(speech: &mut [po::File], tables: &BTreeMap<String, Table>) {
    fn gather<'a>(v: &'a Value, into: &mut BTreeSet<&'a str>) {
        match v {
            Value::String(s) => drop(into.insert(s.trim())),
            Value::Array(a) => a.iter().for_each(|v| gather(v, into)),
            Value::Table(t) => t.values().for_each(|v| gather(v, into)),
            _ => {}
        }
    }
    if speech.is_empty() {
        return;
    }
    let mut own = BTreeSet::new();
    tables
        .values()
        .flat_map(Table::values)
        .for_each(|v| gather(v, &mut own));
    let mut within = Vec::new();
    for (file, context) in [
        ("buildings.toml", "building, in a sentence"),
        ("units.toml", "unit, in a sentence"),
    ] {
        let mut found = Vec::new();
        let table = tables.get(file).into_iter();
        table.flat_map(Table::values).for_each(|v| names(v, &mut found));
        for name in found {
            for inside in [name.to_lowercase(), title_inside(name)] {
                if inside != name {
                    within.push((name, inside, context));
                }
            }
        }
    }
    for f in speech {
        f.entries.retain(|e| {
            e.text.is_empty() || own.contains(e.text.trim()) || within.iter().any(|w| w.1 == e.text.trim())
        });
        for (name, inside, context) in &within {
            if f.entries.iter().any(|e| e.text.trim() == inside) {
                continue;
            }
            let Some(whole) = f.entries.iter().find(|e| e.text.trim() == *name) else {
                continue;
            };
            let entry = po::Entry {
                context: Some((*context).into()),
                text: inside.clone(),
                ..whole.clone()
            };
            f.entries.push(entry);
        }
    }
}
