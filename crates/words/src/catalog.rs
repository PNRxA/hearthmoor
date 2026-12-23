use crate::{Plural, Style, dress_up, message::CONTEXT, po};
use std::{
    borrow::Cow,
    collections::{BTreeSet, HashMap},
    sync::{Arc, LazyLock, Mutex, PoisonError, RwLock},
};

/// The language that everything is written in.
pub const SOURCE: &str = "en";
/// Not a language, but English with accents and more letters. It shows what cannot be translated and what does not fit.
pub const PSEUDO: &str = "en-XA";

/// A language: what each text is called in it, and its rules for plurals and numbers.
#[derive(Clone, Debug, Default)]
pub struct Catalog {
    /// `de`, `pt-BR`, `zh-Hans`.
    pub code: String,
    /// What it calls itself.
    pub name: String,
    /// Whether somebody who grew up with it has read it. A file says so with `X-Checked: yes`.
    pub checked: bool,
    pub plural: Plural,
    pub style: Style,
    texts: HashMap<String, Vec<String>>,
}

fn key(context: Option<&str>, text: &str) -> String {
    match context {
        Some(c) => format!("{c}{CONTEXT}{text}"),
        None => text.to_string(),
    }
}

impl Catalog {
    pub fn source() -> Self {
        Self {
            code: SOURCE.into(),
            name: "English".into(),
            checked: true,
            ..Self::default()
        }
    }
    pub fn pseudo() -> Self {
        Self {
            code: PSEUDO.into(),
            name: "[Accents]".into(),
            style: Style {
                decimal: ",".into(),
                thousands: ".".into(),
                first_group: 1,
            },
            ..Self::default()
        }
    }

    /// A language from its `.po` file. Texts that are missing or marked as fuzzy stay English.
    pub fn from_po(file: &po::File) -> Result<Self, &'static str> {
        let head = |name| file.header(name).map(str::trim).filter(|v| !v.is_empty());
        let plural = head("Plural-Forms").ok_or("the header has no Plural-Forms")?;
        let mut this = Self {
            code: head("Language").ok_or("the header has no Language")?.replace('_', "-"),
            name: head("X-Name").ok_or("the header has no X-Name")?.to_string(),
            checked: head("X-Checked").is_some_and(|v| v.eq_ignore_ascii_case("yes")),
            plural: Plural::parse(plural).ok_or("Plural-Forms cannot be understood")?,
            style: Style {
                decimal: head("X-Decimal").unwrap_or(".").to_string(),
                // Often a space, so written in words.
                thousands: match head("X-Thousands").unwrap_or("") {
                    "space" => "\u{a0}".into(),
                    "none" => String::new(),
                    sign => sign.to_string(),
                },
                first_group: head("X-First-Group").and_then(|v| v.parse().ok()).unwrap_or(1),
            },
            texts: HashMap::new(),
        };
        this.add(file);
        Ok(this)
    }

    /// Adds texts, such as those of a mod. What is there already stays. A translation that is far longer than its text is none: a server
    /// could say something short very often.
    pub fn add(&mut self, file: &po::File) {
        for e in file.entries.iter().filter(|e| e.is_done() && !e.text.is_empty()) {
            let forms = if e.many.is_some() { self.plural.forms } else { 1 };
            let fits = |s: &String| s.len() <= 200 + 8 * e.text.len();
            if e.said.len() == forms && e.said.iter().all(fits) {
                self.texts
                    .entry(key(e.context.as_deref(), &e.text))
                    .or_insert_with(|| e.said.clone());
            }
        }
    }

    /// How many texts it has.
    pub fn len(&self) -> usize {
        self.texts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.texts.is_empty()
    }

    fn find(&self, context: Option<&str>, text: &str) -> Option<&Vec<String>> {
        if self.texts.is_empty() {
            return None;
        }
        let exact = self.texts.get(&key(context, text));
        // A mod may not know our contexts.
        exact.or_else(|| context.and_then(|_| self.texts.get(text)))
    }

    pub fn one<'a>(&'a self, context: Option<&str>, text: &'a str) -> Cow<'a, str> {
        look(context, text);
        if self.code == PSEUDO {
            return dress_up(text).into();
        }
        let found = self.find(context, text).filter(|f| f.len() == 1);
        found.map_or(text, |f| &f[0]).into()
    }

    pub fn count<'a>(&'a self, context: Option<&str>, one: &'a str, many: &'a str, n: f64) -> Cow<'a, str> {
        look(context, one);
        let found = self.find(context, one).and_then(|f| f.get(self.plural.form(n)));
        if let Some(f) = found {
            return f.into();
        }
        let text = if n.abs() == 1.0 { one } else { many };
        if self.code == PSEUDO {
            return dress_up(text).into();
        }
        text.into()
    }
}

static IN_USE: LazyLock<RwLock<Arc<Catalog>>> = LazyLock::new(|| RwLock::new(Arc::new(Catalog::source())));

/// The language of this program. Servers never choose one, so theirs is English.
pub fn in_use() -> Arc<Catalog> {
    IN_USE.read().unwrap_or_else(PoisonError::into_inner).clone()
}

pub fn use_catalog(c: Catalog) {
    *IN_USE.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(c);
}

/// For tests: every text there is, and those that were asked for all the same.
struct Watch {
    all: BTreeSet<String>,
    strangers: BTreeSet<String>,
}
static WATCH: Mutex<Option<Watch>> = Mutex::new(None);
static WATCHING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// From now on, texts that are not in this template are noted down, see [`strangers`]. For tests.
pub fn watch(template: &po::File) {
    let all = template
        .entries
        .iter()
        .map(|e| key(e.context.as_deref(), &e.text))
        .collect();
    let strangers = BTreeSet::new();
    *WATCH.lock().unwrap_or_else(PoisonError::into_inner) = Some(Watch { all, strangers });
    WATCHING.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Texts that somebody wanted to read although no translator has ever seen them, with their context in front.
pub fn strangers() -> Vec<String> {
    let watch = WATCH.lock().unwrap_or_else(PoisonError::into_inner);
    let all = watch.iter().flat_map(|w| &w.strangers);
    all.map(|s| s.replace(CONTEXT, ": ")).collect()
}

fn look(context: Option<&str>, text: &str) {
    if !WATCHING.load(std::sync::atomic::Ordering::Relaxed) || text.is_empty() {
        return;
    }
    if let Some(w) = &mut *WATCH.lock().unwrap_or_else(PoisonError::into_inner) {
        let k = key(context, text);
        if !w.all.contains(&k) {
            w.strangers.insert(k);
        }
    }
}
