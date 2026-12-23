use crate::{Catalog, Num, Style};
use std::borrow::Cow;

/// Around a message, so that one can stand in another or in the middle of plain text.
const OPEN: char = '\u{e}';
const CLOSE: char = '\u{f}';
/// Between the text and each place, and between the name of a place and what belongs there.
const PLACE: char = '\u{1e}';
const IS: char = '\u{1f}';
/// Between the text for one and the text for many.
const MANY: char = '\u{1d}';
/// Between a context and the text, as in the files of gettext.
pub(crate) const CONTEXT: char = '\u{4}';
/// Before a number, so that it can be written as is usual in a language.
const NUMBER: char = '\u{5}';

/// Messages within messages. A list of many things is one level for each of them.
const DEEPEST: usize = 40;
/// Bytes of a text that are read, and that come of it. The server may be a stranger's, and Godot lays out a paragraph of 64 KB for
/// seconds.
const LONGEST: usize = 8 * 1024;
/// Bytes that may come of a text in any case. Beyond that it is a few for each that is read.
const SHORT: usize = 100;
/// Bytes that may be written on the way for each that is read, and in any case, so that no text takes longer than its length allows. What
/// stands in a message in a message is written once for each.
const FOR_EACH: usize = 32;
const AT_LEAST: usize = 1024;
/// Things that may stand in one message.
const PLACES: usize = 64;

fn is_ours(c: char) -> bool {
    matches!(c, OPEN | CLOSE | PLACE | IS | MANY | CONTEXT | NUMBER)
}

/// Something that can stand in a place of a message: text, another message or a number.
pub trait Value {
    fn put(&self, out: &mut String);
}

impl Value for str {
    fn put(&self, out: &mut String) {
        out.push_str(self);
    }
}
impl Value for String {
    fn put(&self, out: &mut String) {
        out.push_str(self);
    }
}
impl Value for Cow<'_, str> {
    fn put(&self, out: &mut String) {
        out.push_str(self);
    }
}
impl<T: Value + ?Sized> Value for &T {
    fn put(&self, out: &mut String) {
        (**self).put(out);
    }
}
impl Value for Num {
    fn put(&self, out: &mut String) {
        out.push(NUMBER);
        out.push_str(&self.plain());
    }
}
/// Whole where it is whole, with one decimal otherwise.
impl Value for f32 {
    fn put(&self, out: &mut String) {
        let whole = (self * 10.0).round() % 10.0 == 0.0;
        crate::num(*self, if whole { 0 } else { 1 }).put(out);
    }
}
macro_rules! whole {
    ($($t:ty)*) => {$(
        impl Value for $t {
            fn put(&self, out: &mut String) {
                out.push(NUMBER);
                out.push_str(&self.to_string());
            }
        }
    )*};
}
whole!(u8 u16 u32 u64 usize i8 i16 i32 i64);

/// A message in the making, see [`crate::say!`].
pub struct Say(String);

impl Say {
    pub fn new(text: &str) -> Self {
        Self::start(None, text, None)
    }
    pub fn within(context: &str, text: &str) -> Self {
        Self::start(Some(context), text, None)
    }
    /// The number also fills the place `{n}`.
    pub fn count(one: &str, many: &str, n: i64) -> Self {
        Self::start(None, one, Some(many)).with("n", &n)
    }
    pub fn count_within(context: &str, one: &str, many: &str, n: i64) -> Self {
        Self::start(Some(context), one, Some(many)).with("n", &n)
    }
    fn start(context: Option<&str>, text: &str, many: Option<&str>) -> Self {
        let mut out = String::with_capacity(text.len() + 32);
        out.push(OPEN);
        // Texts of mods get here too. They have no control characters, but this is where it matters.
        let mut add = |t: &str| out.extend(t.chars().filter(|c| !is_ours(*c)));
        if let Some(c) = context {
            add(c);
            out.push(CONTEXT);
        }
        let mut add = |t: &str| out.extend(t.chars().filter(|c| !is_ours(*c)));
        add(text);
        if let Some(m) = many {
            out.push(MANY);
            out.extend(m.chars().filter(|c| !is_ours(*c)));
        }
        Self(out)
    }
    #[must_use]
    pub fn with(mut self, place: &str, value: &(impl Value + ?Sized)) -> Self {
        self.0.push(PLACE);
        self.0.push_str(place);
        self.0.push(IS);
        value.put(&mut self.0);
        self
    }
    pub fn done(mut self) -> String {
        self.0.push(CLOSE);
        self.0
    }
}

/// A message whose text comes from a table of the game or from a mod. An empty text stays empty.
pub fn known(text: &str, with: &[(&str, &dyn Value)]) -> String {
    fill(Say::new(text), text, with)
}

/// The same for a text that means different things in different places, see `msgctxt` in gettext.
pub fn known_in(context: &str, text: &str, with: &[(&str, &dyn Value)]) -> String {
    fill(Say::within(context, text), text, with)
}

fn fill(mut say: Say, text: &str, with: &[(&str, &dyn Value)]) -> String {
    // What a mod does in a story is put together when it is read, and is a message already.
    if text.is_empty() || (text.starts_with(OPEN) && text.ends_with(CLOSE)) {
        return text.to_string();
    }
    for (place, value) in with {
        say.0.push(PLACE);
        say.0.push_str(place);
        say.0.push(IS);
        value.put(&mut say.0);
    }
    say.done()
}

/// Several things in a row: "wood, stone and clay". Each may be a message.
pub fn words<T: AsRef<str>>(all: &[T]) -> String {
    row(all, |before, last| crate::say!("{before} and {last}", before, last))
}

/// Several things in a row without an "and": "+5 wood, +2 stone".
pub fn many<T: AsRef<str>>(all: &[T]) -> String {
    row(
        all,
        |before, last| crate::say!(in "list"; "{before}, {last}", before, last),
    )
}

/// Several sentences in a row, whatever the language puts between them. Empty ones are left out.
pub fn sentences<T: AsRef<str>>(all: &[T]) -> String {
    let some = all
        .iter()
        .map(AsRef::as_ref)
        .filter(|s| !s.is_empty())
        .take(DEEPEST - 8);
    some.map(String::from)
        .reduce(|before, next| {
            // translators: two sentences, one after the other. Leave out the space if your language has none there.
            crate::say!(in "sentences"; "{before} {next}", before, next)
        })
        .unwrap_or_default()
}

fn row<T: AsRef<str>>(all: &[T], end: impl Fn(&str, &str) -> String) -> String {
    // What is beyond any sensible list would not be read by anybody, and nobody may be sent more than they can open.
    let all = &all[..all.len().min(DEEPEST - 8)];
    match all {
        [] => String::new(),
        [one] => one.as_ref().to_string(),
        [first, middle @ .., last] => {
            let before = middle.iter().fold(first.as_ref().to_string(), |before, next| {
                let last = next.as_ref();
                // translators: how a list goes on. {before} is everything so far, {last} the next thing.
                crate::say!(in "list"; "{before}, {last}", before, last)
            });
            end(&before, last.as_ref())
        }
    }
}

fn in_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The names of all places in a text, in order: `{name}`.
pub fn places(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        rest = &rest[i + 1..];
        let end = rest.find(|c| !in_name(c));
        if let Some(end) = end.filter(|e| *e > 0 && rest[*e..].starts_with('}')) {
            out.push(&rest[..end]);
        }
    }
    out
}

/// Writes as much as `left` allows.
fn write(text: &str, out: &mut String, left: &mut usize) {
    let text = &text[..text.floor_char_boundary(*left)];
    out.push_str(text);
    *left -= text.len();
}

/// Fills the places of a text. Those that nothing is given for stay as they are: the interface puts keys there later.
fn put_in(text: &str, with: &[(&str, String)], out: &mut String, left: &mut usize) {
    let mut rest = text;
    while *left > 0
        && let Some(i) = rest.find('{')
    {
        write(&rest[..i], out, left);
        rest = &rest[i + 1..];
        // Never looks further than the name goes, or many open braces would each search everything behind them.
        let end = rest.find(|c| !in_name(c)).unwrap_or(rest.len());
        let value = with
            .iter()
            .find(|w| w.0 == &rest[..end] && rest[end..].starts_with('}'));
        match value {
            Some((_, value)) => {
                write(value, out, left);
                rest = &rest[end + 1..];
            }
            None => write("{", out, left),
        }
    }
    write(rest, out, left);
}

/// Which message this is: its English text with the places open. For whoever wants to react to some of them.
pub fn which(text: &str) -> &str {
    let text = text.trim_start_matches(OPEN);
    let end = text.find([PLACE, CLOSE, MANY]).unwrap_or(text.len());
    let text = &text[..end];
    text.split_once(CONTEXT).map_or(text, |(_, t)| t)
}

/// Puts a message into a language. Plain text is returned as it is, unless it is longer than anybody would read.
pub fn read(text: &str, lang: &Catalog) -> String {
    let mut rest = &text[..text.floor_char_boundary(LONGEST)];
    let mut out = String::with_capacity(rest.len());
    let mut left = AT_LEAST + FOR_EACH * rest.len();
    plain(&mut rest, lang, 0, &mut out, &mut left, &mut |_| false);
    // Short messages say something short in any language.
    out.truncate(out.floor_char_boundary(LONGEST.min(SHORT + 3 * text.len())));
    out
}

/// Copies text up to a character that ends it, with every message in it put into the language.
fn plain(
    rest: &mut &str,
    lang: &Catalog,
    depth: usize,
    out: &mut String,
    left: &mut usize,
    ends: &mut dyn FnMut(char) -> bool,
) {
    while let Some(c) = rest.chars().next() {
        if ends(c) || depth == 0 && out.len() >= LONGEST {
            return;
        }
        *rest = &rest[c.len_utf8()..];
        match c {
            OPEN if depth < DEEPEST => message(rest, lang, depth + 1, out, left),
            NUMBER => {
                let end = rest
                    .find(|c: char| !matches!(c, '0'..='9' | '.' | '+' | '-'))
                    .unwrap_or(rest.len());
                let before = out.len();
                lang.style.write(&rest[..end], out);
                *left = left.saturating_sub(out.len() - before);
                *rest = &rest[end..];
            }
            c if is_ours(c) => {}
            c => write(c.encode_utf8(&mut [0; 4]), out, left),
        }
    }
}

/// Everything after [`OPEN`], its [`CLOSE`] included.
fn message(rest: &mut &str, lang: &Catalog, depth: usize, out: &mut String, left: &mut usize) {
    let end = rest.find([PLACE, CLOSE]).unwrap_or(rest.len());
    let head = &rest[..end];
    *rest = &rest[end..];
    let mut with: Vec<(&str, String)> = Vec::new();
    let mut n = None;
    loop {
        let next = rest.chars().next();
        *rest = &rest[next.map_or(0, char::len_utf8)..];
        if next != Some(PLACE) {
            break;
        }
        let Some(at) = rest.find([IS, PLACE, CLOSE]).filter(|i| rest[*i..].starts_with(IS)) else {
            continue;
        };
        let place = &rest[..at];
        *rest = &rest[at + IS.len_utf8()..];
        if place == "n" {
            n = Style::number(rest);
        }
        let mut value = String::new();
        plain(rest, lang, depth, &mut value, left, &mut |c| c == PLACE || c == CLOSE);
        if with.len() < PLACES {
            with.push((place, value));
        }
    }
    let (context, text) = match head.split_once(CONTEXT) {
        Some((c, t)) => (Some(c), t),
        None => (None, head),
    };
    let text = match text.split_once(MANY) {
        Some((one, many)) => lang.count(context, one, many, n.unwrap_or(0.0)),
        None => lang.one(context, text),
    };
    if text.contains(is_ours) {
        // Damaged on the way.
        put_in(&text.replace(is_ours, ""), &with, out, left);
    } else {
        put_in(&text, &with, out, left);
    }
}
