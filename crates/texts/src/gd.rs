//! `Say` in GDScript, and tables under a comment `# translate`.

use crate::{
    Found,
    scan::{Kind, Token, arguments, note},
};
use std::collections::BTreeSet;

fn tokens(source: &str) -> Vec<Token> {
    let c: Vec<char> = source.chars().collect();
    let (mut out, mut i, mut line) = (Vec::new(), 0, 1);
    while i < c.len() {
        let at = line;
        match c[i] {
            '\n' => {
                line += 1;
                i += 1;
            }
            '#' => {
                let from = i;
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
                let text: String = c[from..i].iter().collect();
                out.push(Token {
                    kind: Kind::Comment(text.trim_start_matches('#').trim().into()),
                    line: at,
                });
            }
            q @ ('"' | '\'') => {
                let long = c.get(i + 1) == Some(&q) && c.get(i + 2) == Some(&q);
                i += if long { 3 } else { 1 };
                let mut text = String::new();
                while i < c.len() && !(c[i] == q && (!long || c.get(i + 1) == Some(&q) && c.get(i + 2) == Some(&q))) {
                    line += usize::from(c[i] == '\n');
                    if c[i] == '\\' {
                        i += 1;
                        match c.get(i) {
                            Some('n') => text.push('\n'),
                            Some('t') => text.push('\t'),
                            Some('u') => {
                                let code: String = c[i + 1..].iter().take(4).collect();
                                text.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
                                i += 4;
                            }
                            Some('\n') => line += 1,
                            Some(x) => text.push(*x),
                            None => {}
                        }
                    } else {
                        text.push(c[i]);
                    }
                    i += 1;
                }
                i += if long { 3 } else { 1 };
                out.push(Token {
                    kind: Kind::Str(text),
                    line: at,
                });
            }
            x if x.is_alphanumeric() || x == '_' => {
                let from = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
                out.push(Token {
                    kind: Kind::Word(c[from..i].iter().collect()),
                    line: at,
                });
            }
            x if x.is_whitespace() => i += 1,
            x => {
                out.push(Token {
                    kind: Kind::Sign(x),
                    line: at,
                });
                i += 1;
            }
        }
    }
    out
}

/// A text in quotes, or several with a plus between them.
fn literal(arg: &[Token]) -> Option<String> {
    let mut out = String::new();
    for (i, t) in arg.iter().enumerate() {
        if i % 2 == 0 {
            out.push_str(t.text()?);
        } else if !t.is('+') {
            return None;
        }
    }
    (arg.len() % 2 == 1).then_some(out)
}

/// Whether a string in a table is for people. Ids are small and have no spaces, and the looks of the theme have names of their own.
fn is_prose(text: &str) -> bool {
    const LOOKS: [&str; 10] = [
        "Muted", "Dim", "Bad", "Info", "Amber", "Head", "Title", "Big", "Display", "Shadowed",
    ];
    let looks = LOOKS.contains(&text) || text.starts_with("Ink") || !text.contains(' ') && text.ends_with("Button");
    let begins = text.trim_start().chars().next();
    !looks && (begins.is_some_and(char::is_uppercase) || text.trim().contains(' '))
}

/// Names, which are the same everywhere, and words for the engine.
const NAMES: [&str; 21] = [
    "Hearthmoor",
    "Perpetua Quill",
    "godot-rust (gdext)",
    "Jersey 10, Jersey 15, Jacquard 24",
    "Fusion Pixel",
    "Xbox",
    "PlayStation",
    "Nintendo",
    "Steam Deck",
    "SteamDeck",
    "steam deck",
    "Master",
    "Music",
    "Ambience",
    "Sfx",
    "GridContainer",
    "Meter",
    "Label",
    "Button",
    "ABC",
    "%d ms",
];

/// Everything in quotes that looks like English for players, with its line. Whoever asks knows which of it is on the list of texts, and
/// what is left was forgotten. `looks` are the names of the theme.
pub fn bare(source: &str, looks: &BTreeSet<String>) -> Vec<(usize, String)> {
    /// These want to know what a text looks like, or tell a developer something.
    const ASIDE: [&str; 15] = [
        "contains",
        "begins_with",
        "ends_with",
        "trim_prefix",
        "trim_suffix",
        "get_slice",
        "find_children",
        "get_environment",
        "create_from_string",
        "push_error",
        "push_warning",
        "print",
        "printerr",
        "assert",
        "set_meta",
    ];
    let code: Vec<Token> = tokens(source).into_iter().filter(|t| t.comment().is_none()).collect();
    let mut open: Vec<Option<&str>> = Vec::new();
    let mut out = Vec::new();
    for (i, t) in code.iter().enumerate() {
        match &t.kind {
            Kind::Sign('(' | '[' | '{') => open.push(i.checked_sub(1).and_then(|b| code[b].word())),
            Kind::Sign(')' | ']' | '}') => drop(open.pop()),
            Kind::Str(s) => {
                let aside = open.last().copied().flatten().is_some_and(|f| ASIDE.contains(&f));
                // `t("...")` without its `Say` works, but nothing looks for texts there.
                let unseen = i > 1
                    && code[i - 1].is('(')
                    && matches!(code[i - 2].word(), Some("t" | "n"))
                    && (i < 4 || code[i - 4].word() != Some("Say"));
                let named = aside || NAMES.contains(&s.as_str()) || looks.contains(s);
                if unseen || !named && is_english(s) {
                    out.push((t.line, s.clone()));
                }
            }
            _ => {}
        }
    }
    out
}

/// A word with a capital letter, or several words of which one is longer than two letters. Places and markup do not count.
fn is_english(text: &str) -> bool {
    let (mut plain, mut depth) = (String::new(), 0);
    for c in text.chars() {
        depth += i32::from(matches!(c, '{' | '['));
        if depth == 0 {
            plain.push(c);
        }
        depth -= i32::from(matches!(c, '}' | ']') && depth > 0);
    }
    let words: Vec<&str> = plain
        .split(|c: char| !c.is_alphabetic() && c != '\'' && c != '%')
        .filter(|w| !w.is_empty() && !w.starts_with('%'))
        .collect();
    let small = |w: &&str| w.chars().any(char::is_lowercase);
    let capital = plain.starts_with(char::is_uppercase) && words.first().is_some_and(|w| w.len() > 1 && small(w));
    let several = plain.contains(' ') && words.iter().any(|w| w.len() > 2 && small(w));
    // `hero %d` is how a window remembers where the focus was.
    let place = text.strip_suffix(" %d").or_else(|| text.strip_suffix(' '));
    let place = place.is_some_and(|w| w.chars().all(|c| c.is_ascii_lowercase()));
    !place && (capital || several)
}

/// Where `clip_text` is set by hand. `Ui.clip` also sees to it that a text which is cut ends in an ellipsis.
pub fn clipped(source: &str) -> Vec<usize> {
    let code: Vec<Token> = tokens(source).into_iter().filter(|t| t.comment().is_none()).collect();
    let set = code
        .windows(3)
        .filter(|t| t[0].word() == Some("clip_text") && t[1].is('='));
    set.filter(|t| t[2].word() == Some("true")).map(|t| t[0].line).collect()
}

/// The names in the theme: everything in quotes there that is one word.
pub fn looks(theme: &str) -> BTreeSet<String> {
    let all = tokens(theme);
    let texts = all.iter().filter_map(Token::text);
    texts
        .filter(|t| t.chars().all(char::is_alphanumeric))
        .map(String::from)
        .collect()
}

/// The contexts in which `Say.known` looks for texts, with their lines. Each must be on a table somewhere, or players read English.
pub fn contexts(source: &str) -> Vec<(usize, String)> {
    let code: Vec<Token> = tokens(source).into_iter().filter(|t| t.comment().is_none()).collect();
    let mut out = Vec::new();
    for (i, t) in code.windows(4).enumerate() {
        if t[0].word() == Some("Say") && t[1].is('.') && t[2].word() == Some("known") && t[3].is('(') {
            let context = arguments(&code, i + 4).0.get(2).and_then(|a| literal(a));
            out.extend(context.map(|c| (t[0].line, c)));
        }
    }
    out
}

pub fn texts(source: &str) -> (Vec<Found>, Vec<String>) {
    let all = tokens(source);
    let code: Vec<Token> = all.iter().filter(|t| t.comment().is_none()).cloned().collect();
    let (mut out, mut trouble) = (Vec::new(), Vec::new());
    for i in 0..code.len().saturating_sub(4) {
        if code[i].word() != Some("Say") || !code[i + 1].is('.') || !code[i + 3].is('(') || i > 0 && code[i - 1].is('.')
        {
            continue;
        }
        let which = code[i + 2].word().unwrap_or_default();
        // Which argument is the context, the text and the plural.
        let (context, text, many) = match which {
            "t" => (None, 0, None),
            "c" => (Some(0), 1, None),
            "n" => (None, 1, Some(2)),
            "cn" => (Some(0), 2, Some(3)),
            _ => continue,
        };
        let (args, _) = arguments(&code, i + 4);
        let get = |at: usize| args.get(at).and_then(|a| literal(a));
        let (Some(text), false, false) = (
            get(text),
            context.is_some_and(|c| get(c).is_none()),
            many.is_some_and(|m| get(m).is_none()),
        ) else {
            trouble.push(format!("{}: Say.{which} takes texts in quotes", code[i].line));
            continue;
        };
        out.push(Found {
            context: context.and_then(get),
            text,
            many: many.and_then(get),
            note: note(&all, code[i].line),
        });
    }
    for (i, t) in all.iter().enumerate() {
        let Some(rest) = t.comment().and_then(|c| c.strip_prefix("translate")) else {
            continue;
        };
        if !(rest.is_empty() || rest.starts_with([' ', ':'])) {
            continue;
        }
        let rest = rest.trim_start();
        let by_line = rest.strip_prefix("lines");
        let rest = by_line.unwrap_or(rest).trim_start();
        let (context, note) = match rest.strip_prefix('"').and_then(|r| r.split_once('"')) {
            Some((c, note)) => (Some(c.to_string()), note),
            None => (None, rest),
        };
        let note = note.trim_start_matches(':').trim();
        let (mut depth, mut before) = (0, t.line + 1);
        for t in all[i + 1..].iter().filter(|t| t.comment().is_none()) {
            if depth == 0 && t.line > before {
                break;
            }
            before = t.line;
            match &t.kind {
                Kind::Sign('(' | '[' | '{') => depth += 1,
                Kind::Sign(')' | ']' | '}') => depth -= 1,
                Kind::Str(s) if is_prose(s) => {
                    let parts: Vec<&str> = if by_line.is_some() {
                        s.split('\n').filter(|l| *l != "---").collect()
                    } else {
                        vec![s]
                    };
                    out.extend(parts.into_iter().map(|p| Found {
                        context: context.clone(),
                        text: p.into(),
                        many: None,
                        note: note.into(),
                    }));
                }
                _ => {}
            }
        }
    }
    (out, trouble)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_found_in_all_their_forms() {
        let (found, trouble) = texts(
            r##"
# translate "a tie": before a name
const TIES := {"child": "Child of", "kin": ["Kin", "Muted", "icon/kin"],
	"long": "of the same house"}
const NOT := "This is not"
# translate lines
const PAGE := "One.\n---\nTwo."
func f():
	# translators: on a button
	x.text = Say.t("Go") + Say.c("verb", "Hold (%d" % [1]) # Say.t("no")
	Say.n(a.size(), "{n} ship", "{n} ships", {n = f(1, 2)})
	Say.t("Long " + "one", {a = Say.t("In it")})
	Say.t("a" if b else "c")
"##,
        );
        let short: Vec<_> = found
            .iter()
            .map(|f| {
                (
                    f.context.as_deref().unwrap_or(""),
                    f.text.as_str(),
                    f.many.as_deref().unwrap_or(""),
                )
            })
            .collect();
        assert_eq!(
            short,
            [
                ("", "Go", ""),
                ("", "{n} ship", "{n} ships"),
                ("", "Long one", ""),
                ("", "In it", ""),
                ("a tie", "Child of", ""),
                ("a tie", "Kin", ""),
                ("a tie", "of the same house", ""),
                ("", "One.", ""),
                ("", "Two.", ""),
            ]
        );
        assert_eq!(
            (found[0].note.as_str(), found[4].note.as_str()),
            ("on a button", "before a name")
        );
        assert_eq!(trouble.len(), 2, "{trouble:?}");
        let asked = contexts(
            "\tvar a := Say.known(str(X[b]), {n = 1}, \"a tie\")\n\tSay.known(c)\n\t# Say.known(d, {}, \"no\")\n",
        );
        assert_eq!(asked, [(1, "a tie".to_string())]);
    }

    #[test]
    fn english_that_nobody_can_translate_is_noticed() {
        let look = |line: &str| -> Vec<String> {
            let found = bare(line, &looks("x(\"Muted\")"));
            found.into_iter().map(|f| f.1).collect()
        };
        for (line, text) in [
            ("name + (\" (swap)\" if taken else \"\")", " (swap)"),
            ("Pad.second(b, \"10 fewer\", add)", "10 fewer"),
            ("c.get(\"name\", \"A friend\")", "A friend"),
            ("Ui.label(\"Good\")", "Good"),
            ("\"{n} of them\" % n", "{n} of them"),
            ("return t(\"“{text}”\", {text = x})", "“{text}”"),
        ] {
            assert_eq!(look(line), [text], "{line}");
        }
        for line in [
            "b.set_meta(\"nav_id\", \"to hero %d\" % id)",
            "Ui.label(\"\", \"Muted\") # Good",
            "\"[i ui/star] {name}: %s\" % x",
            "if which.contains(\" has completed \"):",
            "\"II\" + \"res://ui/x.gd\" + \"%d:%02d\"",
        ] {
            assert!(look(line).is_empty(), "{line}");
        }
        assert_eq!(
            clipped("a.clip_text = true\nb.clip_text = false\nif c.clip_text == true:"),
            [1]
        );
    }
}
