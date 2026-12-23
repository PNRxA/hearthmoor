/// A number in a message, with as many decimals as shall be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Num {
    value: f64,
    decimals: usize,
    signed: bool,
}

/// A number with this many decimals.
pub fn num(value: impl Into<f64>, decimals: usize) -> Num {
    Num {
        value: value.into(),
        decimals,
        signed: false,
    }
}

/// The same with its sign, plus included.
pub fn signed(value: impl Into<f64>, decimals: usize) -> Num {
    Num {
        signed: true,
        ..num(value, decimals)
    }
}

impl Num {
    /// As computers write it.
    pub(crate) fn plain(self) -> String {
        let Self {
            value,
            decimals,
            signed,
        } = self;
        let value = if value.is_finite() { value } else { 0.0 };
        let text = if signed {
            format!("{value:+.decimals$}")
        } else {
            format!("{value:.decimals$}")
        };
        // Nobody wants to read about minus nothing.
        match text.strip_prefix('-') {
            Some(t) if t.chars().all(|c| c == '0' || c == '.') => format!("{}{t}", if signed { "+" } else { "" }),
            _ => text,
        }
    }
}

/// How numbers are written in a language.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub decimal: String,
    pub thousands: String,
    /// Digits before the first group from which on numbers are grouped at all: Spanish and Polish write 1234, but 12 345.
    pub first_group: usize,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            decimal: ".".into(),
            thousands: ",".into(),
            first_group: 1,
        }
    }
}

impl Style {
    /// The number at the start of a value, behind its mark.
    pub(crate) fn number(value: &str) -> Option<f64> {
        let value = value.strip_prefix('\u{5}')?;
        let end = value
            .find(|c: char| !matches!(c, '0'..='9' | '.' | '+' | '-'))
            .unwrap_or(value.len());
        value[..end].parse().ok()
    }

    /// Writes a number that a computer has written in the way of this language.
    pub fn write(&self, plain: &str, out: &mut String) {
        let digits = plain.trim_start_matches(['+', '-']);
        out.push_str(&plain[..plain.len() - digits.len()]);
        let (whole, part) = match digits.split_once('.') {
            Some((w, p)) => (w, Some(p)),
            None => (digits, None),
        };
        if !whole.is_ascii() || whole.len() < 3 + self.first_group || self.thousands.is_empty() {
            out.push_str(whole);
        } else {
            for (i, d) in whole.char_indices() {
                if i > 0 && (whole.len() - i) % 3 == 0 {
                    out.push_str(&self.thousands);
                }
                out.push(d);
            }
        }
        if let Some(p) = part {
            out.push_str(&self.decimal);
            out.push_str(p);
        }
    }
}
