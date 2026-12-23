//! Cleaning up and rate limiting what strangers send.

use hm_protocol::MAX_NAME_LEN;
use std::time::Instant;

/// Invisible characters that could be used to spoof names or mangle a chat log.
fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
}

/// Drops control and invisible characters, collapses whitespace and limits the length in characters.
pub fn clean(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for word in text.split_whitespace() {
        let mut word = word.chars().filter(|c| !c.is_control() && !is_invisible(*c)).peekable();
        if !out.is_empty() && word.peek().is_some() {
            out.push(' ');
        }
        out.extend(word);
    }
    match out.char_indices().nth(max_chars) {
        Some((end, _)) => out[..end].trim_end().to_owned(),
        None => out,
    }
}

/// An error for the log or a console. It may be a message, or have one in it.
pub fn in_english(e: &anyhow::Error) -> String {
    hm_words::english(&format!("{e:#}"))
}

/// A presentable name that nobody in `taken` (lowercase) uses.
pub fn player_name(raw: &str, taken: &[String]) -> String {
    let base = match clean(raw, MAX_NAME_LEN) {
        s if s.is_empty() => "Wanderer".to_owned(),
        s => s,
    };
    if !taken.contains(&base.to_lowercase()) {
        return base;
    }
    (2..)
        .map(|n| format!("{} {n}", clean(&base, MAX_NAME_LEN - 4)))
        .find(|s| !taken.contains(&s.to_lowercase()))
        .expect("endless numbers")
}

/// Token bucket.
pub struct Bucket {
    level: f32,
    burst: f32,
    per_sec: f32,
    at: Instant,
}

impl Bucket {
    pub fn new(per_sec: f32, burst: f32) -> Self {
        Self {
            level: burst,
            burst,
            per_sec,
            at: Instant::now(),
        }
    }

    pub fn take(&mut self, amount: f32) -> bool {
        let now = Instant::now();
        self.level = (self.level + (now - self.at).as_secs_f32() * self.per_sec).min(self.burst);
        self.at = now;
        let ok = self.level >= amount;
        if ok {
            self.level -= amount;
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans() {
        assert_eq!(clean("  a\u{202e}b \n\t c\u{0}\u{200b}  \u{200b} ", 10), "ab c");
        assert_eq!(clean("žluťoučký", 4), "žluť");
        assert_eq!(clean("abc def", 4), "abc");
        // Or players could write messages, see `hm_words`.
        assert_eq!(clean("\u{e}{a}\u{1e}a\u{1f}b\u{f}\u{4}\u{5}1\u{1d}", 40), "{a}ab1");
    }

    #[test]
    fn names_are_unique_and_never_empty() {
        assert_eq!(player_name("\u{200b}\u{7}", &[]), "Wanderer");
        assert_eq!(player_name("Ana", &["ana".into(), "ana 2".into()]), "Ana 3");
        let long = "x".repeat(99);
        assert_eq!(player_name(&long, &[]).chars().count(), MAX_NAME_LEN);
        assert!(player_name(&long, &["x".repeat(MAX_NAME_LEN)]).chars().count() <= MAX_NAME_LEN);
    }

    #[test]
    fn bucket_limits() {
        let mut b = Bucket::new(0.0, 3.0);
        assert!(b.take(1.0) && b.take(2.0) && !b.take(1.0));
    }
}
