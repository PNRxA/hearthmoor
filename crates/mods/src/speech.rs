//! What a mod says in other languages: `lang/de.po`, in the format of the game itself.

use crate::{limits, read::Problem, read::Problems};
use hm_words::{po, say};
use std::collections::BTreeSet;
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
    for said in file.entries.iter().filter(|e| !e.text.is_empty()).flat_map(|e| &e.said) {
        let what = if said.chars().any(|c| c.is_control() && c != '\n') {
            say!("This text has invisible control characters in it.")
        } else if said.contains(['[', ']']) {
            say!("Square brackets cannot be used in texts.")
        } else if said.chars().count() > limits::TEXT * 2 {
            let (n, most) = (said.chars().count(), limits::TEXT * 2);
            say!("This text has {n} characters. There is room for {most}.", n, most)
        } else {
            continue;
        };
        problems.push(Problem::new(
            name,
            &said.chars().filter(|c| !c.is_control()).take(30).collect::<String>(),
            what,
        ));
        if problems.len() >= limits::PROBLEMS {
            break;
        }
    }
    if problems.is_empty() { Ok(file) } else { Err(problems) }
}

/// Leaves only what the mod itself says. The words of the game are not its business.
pub fn keep_own<'a>(speech: &mut [po::File], tables: impl Iterator<Item = &'a Table>) {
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
    tables.flat_map(Table::values).for_each(|v| gather(v, &mut own));
    for f in speech {
        f.entries.retain(|e| e.text.is_empty() || own.contains(e.text.trim()));
    }
}
