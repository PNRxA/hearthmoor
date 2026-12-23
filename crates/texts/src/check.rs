//! What a translation could break.

use crate::Found;
use hm_words::{
    Plural,
    po::{Entry, File},
};

/// How many plural forms a language has, by its header.
pub fn forms(file: &File) -> Option<usize> {
    Some(Plural::parse(file.header("Plural-Forms")?)?.forms)
}

/// The places in a text, `{n}`, with those between `<<` and `>>` as well.
fn places(text: &str) -> Vec<&str> {
    let mut all = hm_words::places(text);
    all.sort_unstable();
    all.dedup();
    all
}

/// All but the number that decides the form. "One ship" may say it in a word.
fn others(text: &str) -> Vec<&str> {
    places(text).into_iter().filter(|p| *p != "n").collect()
}

/// Pictures and colours, `[i resource/wood]`.
fn tags(text: &str) -> Vec<&str> {
    let mut all: Vec<&str> = text
        .split('[')
        .skip(1)
        .filter_map(|t| t.split_once(']').map(|(t, _)| t))
        .collect();
    all.sort_unstable();
    all
}

/// "a <<b|c>> d" is well made. Returns how many there are.
fn choices(text: &str) -> Option<usize> {
    let mut parts = text.split("<<");
    let ok = !parts.next()?.contains(">>");
    let mut n = 0;
    for p in parts {
        let (inner, rest) = p.split_once(">>")?;
        if inner.matches('|').count() != 1 || rest.contains(">>") {
            return None;
        }
        n += 1;
    }
    ok.then_some(n)
}

fn dashes(text: &str) -> bool {
    text.contains('\u{2014}') || text.contains(" \u{2013} ") || text.contains("--") && !text.contains("---")
}

fn edges(text: &str) -> (usize, usize) {
    (text.len() - text.trim_start().len(), text.len() - text.trim_end().len())
}

/// What is wrong with an English text.
pub fn of_source(f: &Found) -> Option<&'static str> {
    for t in [Some(&f.text), f.many.as_ref()].into_iter().flatten() {
        if t.trim().is_empty() {
            return Some("is empty");
        }
        if dashes(t) {
            return Some("has a long dash, which the game does not use");
        }
        if edges(t) != (0, 0) {
            return Some("begins or ends with a space or a new line, which translators cannot see. Put it outside");
        }
        if choices(t).is_none() {
            return Some("has a broken <<mouse|gamepad>>");
        }
        if t.contains("%s") || t.contains("%d") {
            return Some("has a place without a name");
        }
    }
    match &f.many {
        Some(m) if others(m) != others(&f.text) => Some("does not have the same places in both forms"),
        Some(m) if !places(m).contains(&"n") => Some("counts something, but does not say {n}"),
        _ => None,
    }
}

/// What is wrong with one translated text.
fn of_entry(e: &Entry) -> Vec<String> {
    let mut out = Vec::new();
    let want = places(e.many.as_ref().unwrap_or(&e.text));
    for s in e.said.iter().filter(|s| !s.is_empty()) {
        let have = places(s);
        for p in &have {
            if !want.contains(p) {
                out.push(format!("{{{p}}} is not in the English text"));
            }
        }
        for p in &want {
            if !have.contains(p) && !(e.many.is_some() && *p == "n") {
                out.push(format!("{{{p}}} is missing"));
            }
        }
        if tags(s) != tags(&e.text) {
            out.push("what stands in [brackets] has to stay as it is".into());
        }
        match (choices(s), choices(&e.text)) {
            (None, _) => out.push("a <<mouse|gamepad>> is broken".into()),
            // Another order of the words may need more or fewer of them.
            (a, b) if (a == Some(0)) != (b == Some(0)) => {
                out.push("it needs <<mouse|gamepad>> where the English text has it, and nowhere else".into());
            }
            _ => {}
        }
        if s.lines().count() != e.text.lines().count() {
            out.push("it needs as many lines as the English text".into());
        }
        if edges(s) != (0, 0) {
            out.push("it begins or ends with a space or a new line".into());
        }
        if dashes(s) {
            out.push("the game does not use long dashes. Use a comma, a colon or a new sentence".into());
        }
        if s.contains('\u{202f}') {
            out.push("use U+00A0 for a space that does not break".into());
        }
    }
    out
}

/// Everything wrong with a language, one line for each. An empty translation is no mistake: the game says it in English.
pub fn check(template: &File, file: &File) -> Vec<String> {
    let mut out = Vec::new();
    for h in ["Language", "X-Name", "Plural-Forms"] {
        if file.header(h).is_none_or(|v| v.trim().is_empty()) {
            out.push(format!("the header says no {h}"));
        }
    }
    let Some(forms) = forms(file) else {
        out.push("the header has no Plural-Forms that can be understood".into());
        return out;
    };
    let mut seen = std::collections::BTreeSet::new();
    let there: std::collections::BTreeMap<_, _> = template.entries.iter().map(|e| (e.key(), e)).collect();
    for e in file.entries.iter().filter(|e| !e.obsolete && !e.text.is_empty()) {
        let short: String = e.text.chars().take(60).collect();
        let mut say = |what: &str| out.push(format!("{short:?}: {what}"));
        if !seen.insert(e.key()) {
            say("is there twice");
        }
        match there.get(&e.key()) {
            None => say("is not a text of the game any more. Run `hm-texts update`"),
            Some(t) if t.many != e.many => say("has another plural in the game. Run `hm-texts update`"),
            _ => {}
        }
        if e.many.is_some() && e.said.len() != forms {
            say(&format!("needs {forms} plural forms"));
        }
        let some = e.said.iter().filter(|s| !s.is_empty()).count();
        if some != 0 && some != e.said.len() {
            say("has only some of its plural forms");
        }
        if !e.is_fuzzy() {
            of_entry(e).iter().for_each(|w| say(w));
        }
    }
    for t in &template.entries {
        if !t.text.is_empty() && !seen.contains(&t.key()) {
            out.push(format!("{:?}: is missing. Run `hm-texts update`", t.text));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(body: &str) -> File {
        let head = "msgid \"\"\nmsgstr \"Language: pl\\nX-Name: Polski\\nPlural-Forms: nplurals=3; plural=(n==1 ? 0 : n<5 ? 1 : 2);\\n\"\n\n";
        File::read(&format!("{head}{body}")).unwrap()
    }

    #[test]
    fn mistakes_are_found() {
        let template = file(
            "msgid \"Hi {name}\"\nmsgstr \"\"\n\nmsgid \"<<Click|Press>> [i ui/x] it\"\nmsgstr \"\"\n\nmsgid \"{n} ship\"\nmsgid_plural \"{n} ships\"\nmsgstr[0] \"\"\n",
        );
        let of = |body: &str| check(&template, &file(body));
        let rest = "msgid \"Hi {name}\"\nmsgstr \"\"\n\nmsgid \"{n} ship\"\nmsgid_plural \"{n} ships\"\nmsgstr[0] \"statek\"\nmsgstr[1] \"{n} statki\"\nmsgstr[2] \"{n} statków\"\n\n";
        assert_eq!(
            of(&format!(
                "{rest}msgid \"<<Click|Press>> [i ui/x] it\"\nmsgstr \"[i ui/x] <<a|b>> d <<|c>>\"\n"
            )),
            [""; 0]
        );
        for (body, what) in [
            (
                "msgid \"<<Click|Press>> [i ui/x] it\"\nmsgstr \"<<a|b>> [i ui/y]\"\n",
                "brackets",
            ),
            (
                "msgid \"<<Click|Press>> [i ui/x] it\"\nmsgstr \"a [i ui/x]\"\n",
                "it needs <<",
            ),
            (
                "msgid \"<<Click|Press>> [i ui/x] it\"\nmsgstr \"<<a|b>> [i ui/x] {c}\"\n",
                "{c} is not in",
            ),
            (
                "msgid \"<<Click|Press>> [i ui/x] it\"\nmsgstr \"<<a|b>> [i ui/x]\u{2014}\"\n",
                "dashes",
            ),
            ("msgid \"Bye\"\nmsgstr \"\"\n", "not a text of the game"),
        ] {
            let found = of(&format!("{rest}{body}"));
            assert!(found.iter().any(|f| f.contains(what)), "{what}: {found:?}");
        }
        let found = of(
            "msgid \"Hi {name}\"\nmsgstr \"Hej\"\n\nmsgid \"{n} ship\"\nmsgid_plural \"{n} ships\"\nmsgstr[0] \"a\"\nmsgstr[1] \"b\"\n",
        );
        assert!(found.iter().any(|f| f.contains("{name} is missing")));
        assert!(found.iter().any(|f| f.contains("needs 3 plural forms")));
    }
}
