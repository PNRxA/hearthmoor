//! gettext `.po` files, read and written. Any editor for translations knows them, such as Poedit or Weblate.

use std::fmt::Write;

/// One text and its translation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    /// What the translator writes to others, `# `.
    pub remarks: Vec<String>,
    /// What we tell the translator, `#. `.
    pub notes: Vec<String>,
    /// Where it is used, `#: `.
    pub origins: Vec<String>,
    /// `#, `, such as `fuzzy`: a guess that somebody has to look at. It is not used in the game.
    pub flags: Vec<String>,
    /// The text before it was changed, `#| `, for those that are fuzzy.
    pub before: Vec<String>,
    pub context: Option<String>,
    pub text: String,
    /// For a number of things. `text` is then for one of them.
    pub many: Option<String>,
    /// One for each plural form of the language, or just one.
    pub said: Vec<String>,
    /// No longer used by the game, `#~ `.
    pub obsolete: bool,
}

impl Entry {
    pub fn key(&self) -> (Option<&str>, &str) {
        (self.context.as_deref(), &self.text)
    }
    pub fn is_fuzzy(&self) -> bool {
        self.flags.iter().any(|f| f == "fuzzy")
    }
    /// Its English as `before` has it.
    pub fn as_before(&self) -> Vec<String> {
        let mut out = String::new();
        let texts = [
            ("msgctxt", &self.context),
            ("msgid", &Some(self.text.clone())),
            ("msgid_plural", &self.many),
        ];
        for (word, text) in texts {
            if let Some(t) = text {
                let _ = write!(out, "{word} ");
                quote(t, "", &mut out);
            }
        }
        out.lines().map(String::from).collect()
    }
    /// Whether the game can use it.
    pub fn is_done(&self) -> bool {
        !self.obsolete && !self.is_fuzzy() && !self.said.is_empty() && self.said.iter().all(|s| !s.is_empty())
    }
}

/// The first entry is the header, with an empty text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct File {
    pub entries: Vec<Entry>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Error {
    pub line: usize,
    pub what: &'static str,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.what)
    }
}
impl std::error::Error for Error {}

/// Which part of an entry a line in quotes goes on with.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Nothing,
    Context,
    Text,
    Many,
    Said(usize),
}

impl File {
    pub fn read(source: &str) -> Result<Self, Error> {
        let mut entries = Vec::new();
        let mut now = Entry::default();
        let mut part = Part::Nothing;
        for (i, line) in source.lines().enumerate() {
            let bad = |what| Error { line: i + 1, what };
            let mut line = line.trim().trim_start_matches('\u{feff}');
            let old = line.strip_prefix("#~");
            if let Some(rest) = old {
                line = rest.trim_start();
                if line.starts_with('|') {
                    continue;
                }
            }
            let starts = line.is_empty() || line.starts_with('#') || line.starts_with("msgctxt") || {
                line.starts_with("msgid") && !line.starts_with("msgid_plural") && part != Part::Context
            };
            if starts && matches!(part, Part::Said(_)) {
                entries.push(std::mem::take(&mut now));
                part = Part::Nothing;
            }
            if line.is_empty() {
                continue;
            }
            if let Some(rest) = line.strip_prefix('#') {
                let (list, text) = match rest.chars().next() {
                    Some('.') => (&mut now.notes, &rest[1..]),
                    Some(':') => (&mut now.origins, &rest[1..]),
                    Some('|') => (&mut now.before, &rest[1..]),
                    Some(',') => {
                        now.flags.extend(rest[1..].split(',').map(|f| f.trim().to_string()));
                        continue;
                    }
                    _ => (&mut now.remarks, rest),
                };
                list.push(text.strip_prefix(' ').unwrap_or(text).to_string());
                continue;
            }
            now.obsolete |= old.is_some();
            let quoted = if line.starts_with('"') {
                line
            } else {
                let at = line.find('"').ok_or(bad("a text in quotes is missing"))?;
                part = match line[..at].trim() {
                    "msgctxt" => Part::Context,
                    "msgid" => Part::Text,
                    "msgid_plural" => Part::Many,
                    "msgstr" => Part::Said(0),
                    word => {
                        let n = word.strip_prefix("msgstr[").and_then(|w| w.strip_suffix(']'));
                        let n: usize = n.and_then(|n| n.parse().ok()).ok_or(bad("unknown word"))?;
                        if n != now.said.len() {
                            return Err(bad("the plural forms are not in order"));
                        }
                        Part::Said(n)
                    }
                };
                match part {
                    Part::Context => now.context = Some(String::new()),
                    Part::Many => now.many = Some(String::new()),
                    Part::Said(_) => now.said.push(String::new()),
                    _ => {}
                }
                &line[at..]
            };
            let text = unquote(quoted).ok_or(bad("the quotes or a backslash are wrong"))?;
            match part {
                Part::Nothing => return Err(bad("this text belongs to nothing")),
                Part::Context => now.context.get_or_insert_default().push_str(&text),
                Part::Text => now.text.push_str(&text),
                Part::Many => now.many.get_or_insert_default().push_str(&text),
                Part::Said(n) => now.said[n].push_str(&text),
            }
        }
        if matches!(part, Part::Said(_)) {
            entries.push(now);
        } else if part != Part::Nothing {
            return Err(Error {
                line: source.lines().count(),
                what: "the last text has no msgstr",
            });
        }
        Ok(Self { entries })
    }

    /// A line of the header, such as `Language`.
    pub fn header(&self, name: &str) -> Option<&str> {
        let head = self
            .entries
            .iter()
            .find(|e| e.text.is_empty() && e.context.is_none() && !e.obsolete)?;
        head.said.first()?.lines().find_map(|l| {
            let (key, value) = l.split_once(':')?;
            key.trim()
                .eq_ignore_ascii_case(name)
                .then_some(value.strip_prefix(' ').unwrap_or(value))
        })
    }

    pub fn write(&self) -> String {
        let mut out = String::new();
        for e in &self.entries {
            if !out.is_empty() {
                out.push('\n');
            }
            for (sign, list) in [("#", &e.remarks), ("#.", &e.notes), ("#:", &e.origins)] {
                for l in list {
                    let _ = writeln!(out, "{}", format!("{sign} {l}").trim_end());
                }
            }
            if !e.flags.is_empty() {
                let _ = writeln!(out, "#, {}", e.flags.join(", "));
            }
            for l in &e.before {
                let _ = writeln!(out, "#| {l}");
            }
            let old = if e.obsolete { "#~ " } else { "" };
            let mut put = |word: &str, text: &str| {
                let _ = write!(out, "{old}{word} ");
                quote(text, old, &mut out);
            };
            if let Some(c) = &e.context {
                put("msgctxt", c);
            }
            put("msgid", &e.text);
            match &e.many {
                Some(m) => {
                    put("msgid_plural", m);
                    for (i, s) in e.said.iter().enumerate() {
                        put(&format!("msgstr[{i}]"), s);
                    }
                }
                None => put("msgstr", e.said.first().map_or("", String::as_str)),
            }
        }
        out
    }
}

fn unquote(line: &str) -> Option<String> {
    let inner = line.trim_end().strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return None,
            '\\' => out.push(match chars.next()? {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                c @ ('"' | '\\') => c,
                _ => return None,
            }),
            c => out.push(c),
        }
    }
    Some(out)
}

/// One line, or one for each line of the text.
fn quote(text: &str, old: &str, out: &mut String) {
    let escape = |t: &str| {
        t.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\t', "\\t")
            .replace('\r', "\\r")
    };
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    if lines.len() < 2 {
        let _ = writeln!(out, "\"{}\"", escape(text));
        return;
    }
    out.push_str("\"\"\n");
    for l in lines {
        let _ = writeln!(out, "{old}\"{}\"", escape(l));
    }
}
