//! Reading what people wrote. A [`Page`] is a table that knows which file it is in and where, so that every complaint can say so. A
//! mistake does not stop the reading: whoever made it wants to hear about all of them at once.

use crate::limits;
use hm_content::{Amount, Resource};
use hm_words::{english, say};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    fmt,
};
use toml::{Table, Value};

/// Something that is wrong, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Empty if it is about no file in particular.
    pub file: String,
    /// `building.bakery.cost`, or empty for the whole file.
    pub field: String,
    /// A whole sentence, as a message.
    pub what: String,
}

impl Problem {
    pub fn new(file: &str, field: &str, what: impl Into<String>) -> Self {
        Self {
            file: file.into(),
            field: field.into(),
            what: what.into(),
        }
    }
    pub fn plain(what: impl Into<String>) -> Self {
        Self::new("", "", what)
    }
    /// Where it is and what it is, as a message.
    pub fn said(&self) -> String {
        let mut out = String::new();
        for part in [&self.file, &self.field].into_iter().filter(|p| !p.is_empty()) {
            out = out + part + ": ";
        }
        out + &self.what
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&english(&self.said()))
    }
}

pub type Problems = Vec<Problem>;

/// The complaints so far.
#[derive(Default)]
pub struct Desk(RefCell<Problems>);

impl Desk {
    pub fn complain(&self, p: Problem) {
        let mut all = self.0.borrow_mut();
        if all.len() < limits::PROBLEMS && !all.contains(&p) {
            all.push(p);
        }
    }
    pub fn is_clear(&self) -> bool {
        self.0.borrow().is_empty()
    }
    /// What was read, unless there was something wrong with it.
    pub fn sign<T>(self, done: T) -> Result<T, Problems> {
        let all = self.0.into_inner();
        if all.is_empty() { Ok(done) } else { Err(all) }
    }
}

/// Definitions have to last as long as the game, see `hm_content::book`. A dry pen only adds up what they would take: everything is read
/// once with a dry pen, and written with ink only if nothing was wrong and there is room for it.
pub struct Pen {
    wet: bool,
    used: Cell<usize>,
}

impl Pen {
    pub fn dry() -> Self {
        Self {
            wet: false,
            used: Cell::new(0),
        }
    }
    pub fn wet() -> Self {
        Self {
            wet: true,
            ..Self::dry()
        }
    }
    pub fn used(&self) -> usize {
        self.used.get()
    }
    pub fn text(&self, s: String) -> &'static str {
        self.used.set(self.used.get() + s.len());
        if self.wet { Box::leak(s.into_boxed_str()) } else { "" }
    }
    pub fn list<T>(&self, v: Vec<T>) -> &'static [T] {
        self.used.set(self.used.get() + std::mem::size_of_val(v.as_slice()));
        if self.wet { Box::leak(v.into_boxed_slice()) } else { &[] }
    }
}

/// Reads a file as TOML, after making sure that it is nothing to be afraid of.
pub fn parse(file: &str, text: &[u8]) -> Result<Table, Problem> {
    let wrong = |what: String| Problem::new(file, "", what);
    if text.len() > limits::FILE {
        let most = limits::FILE / 1024;
        return Err(wrong(say!(
            "This file is too large. It may have {most} KB at most.",
            most
        )));
    }
    let text = std::str::from_utf8(text).map_err(|_| wrong(say!("This file is not UTF-8 text.")))?;
    let (depth, dots) = shape(text);
    if depth > limits::DEPTH {
        return Err(wrong(say!("There are too many brackets within brackets.")));
    }
    // `a.a.a.a = 1` makes a table for every dot.
    if dots > limits::DOTS {
        return Err(wrong(say!("There are too many dots in one line.")));
    }
    let table: Table = text.parse().map_err(|e: toml::de::Error| {
        let line = e
            .span()
            .map_or(1, |s| text.get(..s.start).unwrap_or(text).matches('\n').count() + 1);
        let why = e.message().lines().next().unwrap_or_default().to_string();
        wrong(say!("Line {line} is not proper TOML: {why}.", line, why))
    })?;
    let mut too_deep = false;
    table.values().for_each(|v| measure(v, 1, &mut too_deep));
    if too_deep {
        return Err(wrong(say!("There are too many tables within tables.")));
    }
    Ok(table)
}

/// The most brackets that are ever open at once, and the most dots in one line. What is in texts and comments does not count: a map is
/// a text full of dots. Nothing can hide in a text that is never closed, because a short one ends with its line here, and one
/// in triple quotes that goes on to the end of the file has nothing after it.
fn shape(text: &str) -> (usize, usize) {
    let b = text.as_bytes();
    let run = |from: usize, q: u8| b[from..].iter().take(6).take_while(|c| **c == q).count();
    let (mut open, mut deepest, mut dots, mut most) = (0usize, 0, 0usize, 0);
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'#' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            q @ (b'"' | b'\'') => {
                let long = run(i, q) >= 3;
                i += if long { 3 } else { 1 };
                while i < b.len() {
                    if b[i] == b'\\' && q == b'"' {
                        // Whatever follows is part of the text, apart from the end of a line.
                        i += if !long && b.get(i + 1) == Some(&b'\n') { 1 } else { 2 };
                    } else if long && b[i] == q {
                        // Up to two quotes just before the three at the end belong to the text.
                        let n = run(i, q).min(5);
                        i += n;
                        if n >= 3 {
                            break;
                        }
                    } else if !long && (b[i] == q || b[i] == b'\n') {
                        i += usize::from(b[i] == q);
                        break;
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
            b'[' | b'{' => {
                open += 1;
                deepest = deepest.max(open);
            }
            b']' | b'}' => open = open.saturating_sub(1),
            b'.' => {
                dots += 1;
                most = most.max(dots);
            }
            b'\n' => dots = 0,
            _ => {}
        }
        i += 1;
    }
    (deepest, most)
}

fn measure(v: &Value, level: usize, too_deep: &mut bool) {
    if level > limits::DEPTH {
        *too_deep = true;
        return;
    }
    match v {
        Value::Table(t) => t.values().for_each(|v| measure(v, level + 1, too_deep)),
        Value::Array(a) => a.iter().for_each(|v| measure(v, level + 1, too_deep)),
        _ => {}
    }
}

/// Lower case letters, digits and underscores. Used for file names too, so nothing else gets through.
pub fn is_id(s: &str) -> bool {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    (1..=limits::ID).contains(&s.len())
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.chars().all(ok)
        && !is_device(s)
}

/// Windows opens a printer or the like instead of a file of this name, whatever its ending.
pub fn is_device(s: &str) -> bool {
    let port = |p: &str| {
        s.strip_prefix(p)
            .is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
    };
    matches!(s, "con" | "prn" | "aux" | "nul") || port("com") || port("lpt")
}

/// Marks that cannot be seen, or that turn the direction of everything after them.
pub(crate) fn unseen(c: char) -> bool {
    c.is_control() && c != '\n'
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

/// A text that somebody typed, so that it can be written and read again: [`text_trouble`] finds nothing in it.
pub fn clean(s: &str, most: usize) -> String {
    let fits = |c: char| match c {
        '[' => '(',
        ']' => ')',
        '\t' => ' ',
        c => c,
    };
    let s: String = s.chars().map(fits).filter(|c| !unseen(*c)).collect();
    let s: String = s.trim().chars().take(most).collect();
    s.trim_end().into()
}

/// What is wrong with a text, if anything.
pub fn text_trouble(s: &str, most: usize) -> Option<String> {
    let n = s.chars().count();
    if n > most {
        Some(say!("This text has {n} characters. There is room for {most}.", n, most))
    } else if s.chars().any(unseen) {
        Some(say!("This text has invisible control characters in it."))
    } else if s.contains(['[', ']']) {
        Some(say!("Square brackets cannot be used in texts."))
    } else {
        None
    }
}

/// A table in a file.
pub struct Page<'a> {
    desk: &'a Desk,
    file: &'a str,
    path: String,
    table: &'a Table,
    asked: RefCell<BTreeSet<&'static str>>,
}

impl<'a> Page<'a> {
    pub fn new(desk: &'a Desk, file: &'a str, table: &'a Table) -> Self {
        Self::at(desk, file, String::new(), table)
    }
    fn at(desk: &'a Desk, file: &'a str, path: String, table: &'a Table) -> Self {
        Self {
            desk,
            file,
            path,
            table,
            asked: RefCell::default(),
        }
    }
    fn field(&self, key: &str) -> String {
        match (self.path.as_str(), key) {
            ("", k) => k.into(),
            (p, "") => p.into(),
            (p, k) => format!("{p}.{k}"),
        }
    }
    /// Complains about a field, or about all of it if `key` is empty.
    pub fn wrong(&self, key: &str, what: impl Into<String>) {
        self.desk.complain(Problem::new(self.file, &self.field(key), what));
    }
    fn get(&self, key: &'static str) -> Option<&'a Value> {
        self.asked.borrow_mut().insert(key);
        self.table.get(key)
    }
    pub fn has(&self, key: &'static str) -> bool {
        self.get(key).is_some()
    }
    /// Every key, for tables whose keys are names.
    pub fn keys(&self) -> impl Iterator<Item = &'a str> + use<'a> {
        self.table.keys().map(String::as_str)
    }
    /// Complains about everything nobody has asked for. Most of the time it is a slip of the pen.
    pub fn done(self) {
        let asked = self.asked.borrow();
        for k in self.table.keys().filter(|k| !asked.contains(k.as_str())) {
            let known: Vec<&str> = asked.iter().copied().collect();
            let k: String = k.chars().take(limits::NAME).collect();
            self.wrong(
                &k,
                say!(
                    "There is no field of this name. The fields here are: {names}.",
                    names = known.join(", ")
                ),
            );
        }
    }

    pub fn text(&self, key: &'static str, most: usize) -> Option<String> {
        let v = self.get(key)?;
        let Some(s) = v.as_str() else {
            self.wrong(key, say!("This has to be a text in quotes."));
            return None;
        };
        let s = s.trim();
        if let Some(t) = text_trouble(s, most) {
            self.wrong(key, t);
            return None;
        }
        Some(s.to_string())
    }
    /// A text that has to be there.
    pub fn needs_text(&self, key: &'static str, most: usize) -> String {
        match self.text(key, most) {
            Some(s) if !s.is_empty() => s,
            Some(_) => {
                self.wrong(key, say!("This text is empty."));
                String::new()
            }
            None => {
                self.missing(key);
                String::new()
            }
        }
    }
    /// Complains if a field is not there.
    pub fn needs(&self, key: &'static str) {
        self.missing(key);
    }
    fn missing(&self, key: &'static str) {
        if !self.table.contains_key(key) {
            self.wrong(key, say!("This is missing."));
        }
    }
    /// The id of something in the library, or `mod_id/its_id`.
    pub fn reference(&self, key: &'static str) -> String {
        let s = self.needs_text(key, limits::ID * 2 + 1);
        let fine = s.split_once('/').map_or(is_id(&s), |(m, i)| is_id(m) && is_id(i));
        if !s.is_empty() && !fine {
            self.wrong(key, id_rule());
        }
        s
    }
    pub fn id(&self, key: &'static str) -> String {
        let s = self.needs_text(key, limits::ID);
        if !s.is_empty() && !is_id(&s) {
            self.wrong(key, id_rule());
        }
        s
    }
    pub fn flag(&self, key: &'static str) -> bool {
        match self.get(key) {
            None => false,
            Some(Value::Boolean(b)) => *b,
            Some(_) => {
                self.wrong(key, say!("This has to be true or false."));
                false
            }
        }
    }
    pub fn num(&self, key: &'static str, least: f32, most: f32) -> Option<f32> {
        self.number(key, self.get(key)?, least, most)
    }
    fn number(&self, key: &str, v: &Value, least: f32, most: f32) -> Option<f32> {
        let n = match v {
            Value::Integer(n) => *n as f32,
            Value::Float(n) => *n as f32,
            _ => {
                self.wrong(key, say!("This has to be a number."));
                return None;
            }
        };
        // Written so that "not a number" fails as well.
        if !(least..=most).contains(&n) {
            self.wrong(key, say!("This has to be between {least} and {most}.", least, most));
            return None;
        }
        Some(n)
    }
    pub fn whole(&self, key: &'static str, least: u32, most: u32) -> Option<u32> {
        self.whole_number(key, self.get(key)?, least, most)
    }
    fn whole_number(&self, key: &str, v: &Value, least: u32, most: u32) -> Option<u32> {
        let n = v.as_integer().and_then(|n| u32::try_from(n).ok());
        let n = n.filter(|n| (least..=most).contains(n));
        if n.is_none() {
            self.wrong(
                key,
                say!("This has to be a whole number between {least} and {most}.", least, most),
            );
        }
        n
    }
    pub fn seed(&self, key: &'static str) -> Option<u64> {
        let n = self.get(key)?.as_integer().and_then(|n| u64::try_from(n).ok());
        if n.is_none() {
            self.wrong(key, say!("This has to be a whole number of 0 or more."));
        }
        n
    }
    /// Something with an id of its own.
    pub fn pick<T>(&self, key: &'static str, find: impl Fn(&str) -> Option<T>, known: &[&str]) -> Option<T> {
        self.found(key, self.get(key)?, &find, known)
    }
    fn found<T>(&self, key: &str, v: &Value, find: &impl Fn(&str) -> Option<T>, known: &[&str]) -> Option<T> {
        let got = v.as_str().and_then(find);
        if got.is_none() {
            let known = known.join(", ");
            self.wrong(
                key,
                say!(
                    "Nothing is known by this name. It has to be one of these: {names}.",
                    names = known
                ),
            );
        }
        got
    }
    pub fn picks<T>(
        &self,
        key: &'static str,
        most: usize,
        find: impl Fn(&str) -> Option<T>,
        known: &[&str],
    ) -> Option<Vec<T>> {
        let all = self.array(key, most)?;
        Some(all.iter().filter_map(|v| self.found(key, v, &find, known)).collect())
    }
    fn array(&self, key: &'static str, most: usize) -> Option<&'a [Value]> {
        let v = self.get(key)?;
        let Some(a) = v.as_array() else {
            self.wrong(key, say!("This has to be a list in square brackets."));
            return None;
        };
        if a.len() > most {
            self.wrong(
                key,
                say!("This list has {n} entries. There may be {most}.", n = a.len(), most),
            );
            return None;
        }
        Some(a)
    }
    pub fn texts(&self, key: &'static str, most: usize, longest: usize) -> Option<Vec<String>> {
        let mut out = Vec::new();
        for v in self.array(key, most)? {
            let s = v.as_str().map(str::trim).unwrap_or_default();
            if s.is_empty() {
                self.wrong(key, say!("Every entry has to be a text in quotes."));
            } else if let Some(t) = text_trouble(s, longest) {
                self.wrong(key, t);
            } else {
                out.push(s.to_string());
            }
        }
        Some(out)
    }
    pub fn three(&self, key: &'static str, most: u32) -> Option<[u32; 3]> {
        let a = self.array(key, 3)?;
        if a.len() != 3 {
            self.wrong(key, say!("This has to be three numbers: for bronze, silver and gold."));
            return None;
        }
        let mut out = [0; 3];
        for (o, v) in out.iter_mut().zip(a) {
            *o = self.whole_number(key, v, 0, most)?;
        }
        Some(out)
    }
    /// `[x, y]`
    pub fn place(&self, key: &'static str, w: u16, h: u16) -> Option<hm_protocol::TilePos> {
        let a = self.array(key, 2)?;
        let n = |i: usize| a.get(i).and_then(Value::as_integer).and_then(|n| u16::try_from(n).ok());
        match (n(0), n(1)) {
            (Some(x), Some(y)) if x < w && y < h => Some(hm_protocol::TilePos::new(x, y)),
            _ => {
                self.wrong(key, say!("This has to be a place on the map, such as [40, 25]."));
                None
            }
        }
    }
    pub fn page(&self, key: &'static str) -> Option<Page<'a>> {
        self.sub(key, self.get(key)?)
    }
    fn sub(&self, key: &str, v: &'a Value) -> Option<Page<'a>> {
        match v.as_table() {
            Some(t) => Some(Page::at(self.desk, self.file, self.field(key), t)),
            None => {
                self.wrong(key, say!("This has to be a table with fields of its own."));
                None
            }
        }
    }
    /// `[[key]]`, each with a number for the complaints, starting with 1.
    pub fn pages(&self, key: &'static str, most: usize) -> Vec<Page<'a>> {
        let all = self.array(key, most).unwrap_or(&[]);
        let all = all.iter().enumerate();
        all.filter_map(|(i, v)| self.sub(&format!("{key}[{}]", i + 1), v))
            .collect()
    }
    /// `[key.name]` for any names that are ids.
    pub fn named(&self, key: &'static str, most: usize) -> Vec<(&'a str, Page<'a>)> {
        let Some(p) = self.page(key) else { return Vec::new() };
        if p.table.len() > most {
            self.wrong(
                key,
                say!("There are {n} of these. There may be {most}.", n = p.table.len(), most),
            );
            return Vec::new();
        }
        let mut out = Vec::new();
        for (k, v) in p.table {
            if !is_id(k) {
                let k: String = k.chars().take(limits::NAME).collect();
                p.wrong(&k, id_rule());
            } else if let Some(sub) = p.sub(k, v) {
                out.push((k.as_str(), sub));
            }
        }
        out
    }
    /// `{ wood = 30, planks = 5 }`
    pub fn goods(&self, key: &'static str, most: f32) -> Option<Vec<Amount>> {
        let ids: Vec<&str> = Resource::ALL.iter().map(|r| r.id()).collect();
        let all = self.counted(key, Resource::from_id, &ids)?;
        let all = all.into_iter();
        Some(
            all.filter_map(|(r, at, v)| Some((r, self.number(&at, v, 0.0, most)?)))
                .collect(),
        )
    }
    /// `{ house = 3 }`
    pub fn counts<T>(
        &self,
        key: &'static str,
        most: u32,
        find: impl Fn(&str) -> Option<T>,
        known: &[&str],
    ) -> Option<Vec<(T, u32)>> {
        let all = self.counted(key, find, known)?.into_iter();
        Some(
            all.filter_map(|(k, at, v)| Some((k, self.whole_number(&at, v, 1, most)?)))
                .collect(),
        )
    }
    fn counted<T>(
        &self,
        key: &'static str,
        find: impl Fn(&str) -> Option<T>,
        known: &[&str],
    ) -> Option<Vec<(T, String, &'a Value)>> {
        let p = self.page(key)?;
        let mut out = Vec::new();
        for (k, v) in p.table {
            let at = format!("{key}.{}", k.chars().take(limits::NAME).collect::<String>());
            match find(k) {
                Some(t) => out.push((t, at, v)),
                None => {
                    let known = known.join(", ");
                    self.wrong(
                        &at,
                        say!(
                            "Nothing is known by this name. It has to be one of these: {names}.",
                            names = known
                        ),
                    );
                }
            }
        }
        Some(out)
    }
}

/// How the complaint about a name begins that nothing has.
pub const UNKNOWN: &str = "Nothing is known by this name.";
pub fn id_rule() -> String {
    say!(
        "A name for files and references may only have small letters a to z, digits and underscores, has to begin with a \
                           letter, and has 32 characters at most. Windows keeps a few names for itself, such as con, aux and nul."
    )
}
