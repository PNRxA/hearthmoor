/// Which form of a text belongs to a number, as in the `Plural-Forms` line of a gettext file.
#[derive(Clone, Debug, PartialEq)]
pub struct Plural {
    pub forms: usize,
    rule: Rule,
}

#[derive(Clone, Debug, PartialEq)]
enum Rule {
    N,
    Is(u64),
    Not(Box<Rule>),
    Two(&'static str, Box<Rule>, Box<Rule>),
    If(Box<Rule>, Box<Rule>, Box<Rule>),
}

/// Loosest first, as in C.
const LEVELS: &[&[&str]] = &[
    &["||"],
    &["&&"],
    &["==", "!="],
    &["<=", ">=", "<", ">"],
    &["+", "-"],
    &["*", "/", "%"],
];
/// Nobody needs more, and the file may come with a mod.
const DEEPEST: usize = 64;

impl Default for Plural {
    /// English.
    fn default() -> Self {
        Self::parse("nplurals=2; plural=(n != 1);").expect("a rule that is written here")
    }
}

impl Plural {
    /// Reads `nplurals=3; plural=(n == 1 ? 0 : ...);`.
    pub fn parse(line: &str) -> Option<Self> {
        let field = |name: &str| {
            line.split(';')
                .find_map(|part| part.trim().strip_prefix(name)?.trim_start().strip_prefix('='))
        };
        let forms: usize = field("nplurals")?.trim().parse().ok()?;
        let mut rest = field("plural")?.trim();
        let rule = choice(&mut rest, 0)?;
        (rest.trim().is_empty() && (1..=6).contains(&forms)).then_some(Self { forms, rule })
    }

    /// The form for a number. Fractions count as many.
    pub fn form(&self, n: f64) -> usize {
        let n = n.abs();
        let whole = if n.fract() == 0.0 {
            n as u64
        } else {
            (n as u64).saturating_add(2)
        };
        (self.rule.of(whole) as usize).min(self.forms - 1)
    }
}

impl Rule {
    fn of(&self, n: u64) -> u64 {
        match self {
            Rule::N => n,
            Rule::Is(v) => *v,
            Rule::Not(a) => u64::from(a.of(n) == 0),
            Rule::If(a, b, c) => {
                if a.of(n) != 0 {
                    b.of(n)
                } else {
                    c.of(n)
                }
            }
            Rule::Two(sign, a, b) => {
                let (a, b) = (a.of(n), b.of(n));
                match *sign {
                    "||" => u64::from(a != 0 || b != 0),
                    "&&" => u64::from(a != 0 && b != 0),
                    "==" => u64::from(a == b),
                    "!=" => u64::from(a != b),
                    "<=" => u64::from(a <= b),
                    ">=" => u64::from(a >= b),
                    "<" => u64::from(a < b),
                    ">" => u64::from(a > b),
                    "+" => a.saturating_add(b),
                    "-" => a.saturating_sub(b),
                    "*" => a.saturating_mul(b),
                    "/" => a.checked_div(b).unwrap_or(0),
                    _ => a.checked_rem(b).unwrap_or(0),
                }
            }
        }
    }
}

fn take(rest: &mut &str, sign: &str) -> bool {
    match rest.trim_start().strip_prefix(sign) {
        Some(r) => {
            *rest = r;
            true
        }
        None => false,
    }
}

fn choice(rest: &mut &str, depth: usize) -> Option<Rule> {
    if depth > DEEPEST {
        return None;
    }
    let first = level(rest, 0, depth)?;
    if !take(rest, "?") {
        return Some(first);
    }
    let yes = choice(rest, depth + 1)?;
    take(rest, ":").then_some(())?;
    let no = choice(rest, depth + 1)?;
    Some(Rule::If(Box::new(first), Box::new(yes), Box::new(no)))
}

fn level(rest: &mut &str, at: usize, depth: usize) -> Option<Rule> {
    let Some(signs) = LEVELS.get(at) else {
        return single(rest, depth);
    };
    let mut left = level(rest, at + 1, depth)?;
    let mut terms = 0;
    while let Some(sign) = signs.iter().copied().find(|s| take(rest, s)) {
        terms += 1;
        if terms > DEEPEST {
            return None;
        }
        left = Rule::Two(sign, Box::new(left), Box::new(level(rest, at + 1, depth)?));
    }
    Some(left)
}

fn single(rest: &mut &str, depth: usize) -> Option<Rule> {
    if depth > DEEPEST {
        return None;
    }
    if take(rest, "!") {
        return Some(Rule::Not(Box::new(single(rest, depth + 1)?)));
    }
    if take(rest, "(") {
        let inner = choice(rest, depth + 1)?;
        return take(rest, ")").then_some(inner);
    }
    if take(rest, "n") {
        return Some(Rule::N);
    }
    *rest = rest.trim_start();
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    let value = rest[..end].parse().ok()?;
    *rest = &rest[end..];
    Some(Rule::Is(value))
}
