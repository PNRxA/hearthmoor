//! `say!` and `mark!`.

use crate::{
    Found,
    scan::{Kind, Token, arguments, note},
};

fn tokens(source: &str) -> Vec<Token> {
    let c: Vec<char> = source.chars().collect();
    let (mut out, mut i, mut line) = (Vec::new(), 0, 1);
    while i < c.len() {
        let at = line;
        let mut push = |kind| out.push(Token { kind, line: at });
        match c[i] {
            '\n' => {
                line += 1;
                i += 1;
            }
            '/' if c.get(i + 1) == Some(&'/') => {
                let from = i;
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
                let text: String = c[from..i].iter().collect();
                push(Kind::Comment(text.trim_start_matches('/').trim().into()));
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                    line += usize::from(c[i] == '\n');
                    i += 1;
                }
                i += 2;
            }
            'r' | 'b' if raw(&c, i).is_some() => {
                let (from, hashes) = raw(&c, i).expect("just seen");
                let end = |j: usize| c[j] == '"' && (1..=hashes).all(|k| c.get(j + k) == Some(&'#'));
                let mut j = from;
                while j < c.len() && !end(j) {
                    line += usize::from(c[j] == '\n');
                    j += 1;
                }
                push(Kind::Str(c[from..j.min(c.len())].iter().collect()));
                i = j + 1 + hashes;
            }
            '"' => {
                let (text, end, lines) = quoted(&c, i + 1);
                push(Kind::Str(text));
                i = end;
                line += lines;
            }
            // A letter in quotes, or the name of a lifetime.
            '\'' => {
                i += if c.get(i + 1) == Some(&'\\') {
                    3 + c[i + 3..].iter().position(|x| *x == '\'').unwrap_or(0) + 1
                } else if c.get(i + 2) == Some(&'\'') {
                    3
                } else {
                    1
                };
            }
            x if x.is_alphanumeric() || x == '_' => {
                let from = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
                push(Kind::Word(c[from..i].iter().collect()));
            }
            x if x.is_whitespace() => i += 1,
            x => {
                push(Kind::Sign(x));
                i += 1;
            }
        }
    }
    out
}

/// Where the text of a raw string begins, and how many `#` it has.
fn raw(c: &[char], mut i: usize) -> Option<(usize, usize)> {
    if i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_') {
        return None;
    }
    i += usize::from(c[i] == 'b');
    if c.get(i) != Some(&'r') {
        return None;
    }
    let hashes = c[i + 1..].iter().take_while(|x| **x == '#').count();
    (c.get(i + 1 + hashes) == Some(&'"')).then_some((i + 2 + hashes, hashes))
}

/// The text, where it ends and how many lines it has gone on for.
fn quoted(c: &[char], mut i: usize) -> (String, usize, usize) {
    let (mut out, mut lines) = (String::new(), 0);
    while i < c.len() && c[i] != '"' {
        lines += usize::from(c[i] == '\n');
        if c[i] != '\\' {
            out.push(c[i]);
            i += 1;
            continue;
        }
        i += 2;
        match c.get(i - 1) {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('u') => {
                let end = c[i..].iter().position(|x| *x == '}').map_or(c.len(), |n| i + n);
                let code: String = c[(i + 1).min(end)..end].iter().collect();
                out.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
                i = end + 1;
            }
            // The text goes on where the next line begins to say something.
            Some('\n') => {
                lines += 1;
                while c.get(i).is_some_and(|x| x.is_whitespace()) {
                    lines += usize::from(c[i] == '\n');
                    i += 1;
                }
            }
            Some(x) => out.push(*x),
            None => {}
        }
    }
    (out, i + 1, lines)
}

/// Without the modules of tests.
fn shipped(all: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::with_capacity(all.len());
    let mut i = 0;
    while i < all.len() {
        let test = all[i].is('#')
            && all.get(i + 2).and_then(Token::word) == Some("cfg")
            && all.get(i + 4).and_then(Token::word) == Some("test")
            && all.get(i + 5).is_some_and(|t| t.is(')'));
        if !test {
            out.push(all[i].clone());
            i += 1;
            continue;
        }
        // Whatever it stands on ends with its brackets, or with a semicolon.
        i += 7;
        while i < all.len() && !all[i].is('{') && !all[i].is(';') {
            i += 1;
        }
        if all.get(i).is_some_and(|t| t.is('{')) {
            let mut depth = 0;
            while i < all.len() {
                depth += i32::from(all[i].is('{')) - i32::from(all[i].is('}'));
                i += 1;
                if depth == 0 {
                    break;
                }
            }
        } else {
            i += 1;
        }
    }
    out
}

/// Whole sentences outside of `say!` and `mark!`, with their lines: a capital letter and at least three words.
pub fn bare(source: &str) -> Vec<(usize, String)> {
    let all = shipped(tokens(source));
    let texts = all.iter().filter_map(|t| t.text().map(|s| (t.line, s)));
    texts
        .filter(|(_, s)| s.starts_with(char::is_uppercase) && s.split(' ').filter(|w| w.len() > 1).count() >= 3)
        .map(|(line, s)| (line, s.to_string()))
        .collect()
}

/// Everything in `say!` and `mark!`, and where one of them holds something else than a text.
pub fn texts(source: &str) -> (Vec<Found>, Vec<String>) {
    let all = shipped(tokens(source));
    let code: Vec<Token> = all.iter().filter(|t| t.comment().is_none()).cloned().collect();
    let (mut out, mut trouble) = (Vec::new(), Vec::new());
    for i in 0..code.len().saturating_sub(3) {
        if !matches!(code[i].word(), Some("say" | "mark")) || !code[i + 1].is('!') || !code[i + 2].is('(') {
            continue;
        }
        let (args, _) = arguments(&code, i + 3);
        let mut args = args.into_iter();
        let mut first = args.next().unwrap_or_default();
        let mut found = Found {
            note: note(&all, code[i].line),
            ..Found::default()
        };
        if let [a, b] = first
            && a.word() == Some("in")
        {
            found.context = b.text().map(String::from);
            first = args.next().unwrap_or_default();
        }
        let arrow = first.windows(2).position(|w| w[0].is('=') && w[1].is('>'));
        let one = if let Some(at) = arrow {
            found.many = args.next().and_then(|a| a[0].text()).map(String::from);
            first.get(at + 2)
        } else {
            first.first()
        };
        match one.and_then(Token::text) {
            Some(t) if arrow.is_none() || found.many.is_some() => {
                found.text = t.into();
                out.push(found);
            }
            _ => trouble.push(format!("{}: this has to be a text in quotes", code[i].line)),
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
            r#"
            // translators: about "bread"
            let a = say!("One \
                line, {n}", n = f("x", 'c'));
            let b = say!(in "verb"; "Hold");
            let c = say!(list.len(), => );
            let d = say!(all.iter().map(|x| x.1).sum::<i32>() => "{n} ship", "{n} ships", place = 1);
            const E: &str = mark!("Later \"on\"");
            #[cfg(test)]
            mod tests { fn no() { say!("Never"); } }
            fn after<'a>() { say!(in "c"; 3 => "a", "b"); say!(text) }
            "#,
        );
        let short = |f: &Found| {
            (
                f.context.clone().unwrap_or_default(),
                f.text.clone(),
                f.many.clone().unwrap_or_default(),
            )
        };
        let want = [
            ("", "One line, {n}", ""),
            ("verb", "Hold", ""),
            ("", "{n} ship", "{n} ships"),
            ("", "Later \"on\"", ""),
            ("c", "a", "b"),
        ];
        assert_eq!(
            found.iter().map(short).collect::<Vec<_>>(),
            want.map(|(a, b, c)| (a.into(), b.into(), c.into()))
        );
        assert_eq!(found[0].note, "about \"bread\"");
        assert_eq!(trouble.len(), 2, "{trouble:?}");
    }
}
