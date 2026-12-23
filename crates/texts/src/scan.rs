//! Source code in pieces, as far as finding texts in it needs that.

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Str(String),
    Word(String),
    Sign(char),
    /// Without its sign and the space after it.
    Comment(String),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: Kind,
    pub line: usize,
}

impl Token {
    pub fn is(&self, sign: char) -> bool {
        self.kind == Kind::Sign(sign)
    }
    pub fn word(&self) -> Option<&str> {
        match &self.kind {
            Kind::Word(w) => Some(w),
            _ => None,
        }
    }
    pub fn text(&self) -> Option<&str> {
        match &self.kind {
            Kind::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn comment(&self) -> Option<&str> {
        match &self.kind {
            Kind::Comment(s) => Some(s),
            _ => None,
        }
    }
}

/// The part of `tokens` from `at`, which is behind an opening bracket, to the one that closes it, cut at the commas.
pub fn arguments(tokens: &[Token], at: usize) -> (Vec<&[Token]>, usize) {
    let (mut depth, mut from, mut out) = (0, at, Vec::new());
    for (i, t) in tokens.iter().enumerate().skip(at) {
        match t.kind {
            Kind::Sign('(' | '[' | '{') => depth += 1,
            Kind::Sign(')' | ']' | '}') => {
                if depth == 0 {
                    if i > from {
                        out.push(&tokens[from..i]);
                    }
                    return (out, i);
                }
                depth -= 1;
            }
            Kind::Sign(',' | ';') if depth == 0 => {
                out.push(&tokens[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    (out, tokens.len())
}

/// What a comment `translators: ...` says about the text in this line: beside it, or in the lines above.
pub fn note(tokens: &[Token], line: usize) -> String {
    let of = |line: usize| {
        let mut all = tokens.iter().filter(|t| t.line == line);
        all.find_map(|t| t.comment()?.strip_prefix("translators:").map(str::trim))
    };
    of(line)
        .or_else(|| line.checked_sub(1).and_then(of))
        .unwrap_or_default()
        .into()
}
