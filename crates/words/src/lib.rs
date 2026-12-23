//! Everything the game says, in whatever language the reader has chosen.
//!
//! The simulation and the server never finish a sentence. They write a *message*: the English text with its places still open,
//! and what belongs into them. Every client then looks for that text in the catalogue of its own language and fills it in, so
//! that players of several languages can share a world. A message is an ordinary `String` with a few control characters, which no
//! name, chat or mod can contain. That is why it fits wherever a finished sentence did, in old saves too, and why text without
//! those characters is shown as it is.
//!
//! - [`say!`] writes a message, [`known`] one whose text comes from a table.
//! - [`read`] puts it into a language, [`english`] is for logs and tests.
//! - [`Catalog`] is a language, read from a gettext `.po` file.

mod catalog;
mod message;
mod number;
mod plural;
pub mod po;
mod pseudo;

pub use catalog::{Catalog, PSEUDO, SOURCE, in_use, strangers, use_catalog, watch};
pub use message::{Say, Value, known, known_in, many, places, read, sentences, which, words};
pub use number::{Num, Style, num, signed};
pub use plural::Plural;
pub use pseudo::dress_up;

/// A message in English, for logs, consoles and tests.
pub fn english(text: &str) -> String {
    read(text, &Catalog::source())
}

/// A message in the language that is in use, see [`use_catalog`].
pub fn told(text: &str) -> String {
    read(text, &in_use())
}

/// Writes a message. The text must stand here as a literal, because that is where `hm-texts` finds it.
///
/// ```
/// use hm_words::{english, say};
/// let (town, n) = ("Oakhearth", 3);
/// assert_eq!(english(&say!("{town} has fallen.", town)), "Oakhearth has fallen.");
/// assert_eq!(english(&say!(n => "{n} ship is near {town}.", "{n} ships are near {town}.", town)), "3 ships are near Oakhearth.");
/// // The same English word can mean different things.
/// assert_eq!(english(&say!(in "verb"; "Market")), "Market");
/// assert_eq!(english(&say!(in "boats"; n => "{n} ship", "{n} ships")), "3 ships");
/// ```
/// Comments for translators start with `translators:` and stand above the line or at its end.
#[macro_export]
macro_rules! say {
    // First, as a number may be a literal too.
    ($n:expr => $one:literal, $many:literal $($with:tt)*) => {
        $crate::say!(@with $crate::Say::count($one, $many, i64::try_from($n).unwrap_or(i64::MAX)), $($with)*)
    };
    (in $context:literal; $n:expr => $one:literal, $many:literal $($with:tt)*) => {
        $crate::say!(@with $crate::Say::count_within($context, $one, $many, i64::try_from($n).unwrap_or(i64::MAX)), $($with)*)
    };
    ($text:literal $($with:tt)*) => { $crate::say!(@with $crate::Say::new($text), $($with)*) };
    (in $context:literal; $text:literal $($with:tt)*) => { $crate::say!(@with $crate::Say::within($context, $text), $($with)*) };
    (@with $say:expr, $(, $place:ident $(= $value:expr)?)* $(,)?) => {
        $say$(.with(stringify!($place), $crate::say!(@value $place $(= $value)?)))*.done()
    };
    (@value $place:ident) => { &$place };
    (@value $place:ident = $value:expr) => { &$value };
}

/// Marks a text in a table for `hm-texts`. It is said later, with [`known`].
#[macro_export]
macro_rules! mark {
    ($text:literal) => {
        $text
    };
}

#[cfg(test)]
mod tests;
