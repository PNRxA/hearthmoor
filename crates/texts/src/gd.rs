//! `Say` in GDScript, and tables under a comment `# translate`.

use crate::{
    Found,
    scan::{Kind, Token, arguments, note},
};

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
}
