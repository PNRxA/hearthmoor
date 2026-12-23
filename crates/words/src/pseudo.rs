/// Letters that every font of the game has, each easy to read as the plain one. A letter that a font lacks is put together from two, or
/// comes from another font: then it has another size, and Godot complains about every one it draws.
fn accented(c: char) -> char {
    const PLAIN: &str = "ACDEGHIKLNORSTUWYZacdeghiklnorstuwyz";
    const DRESSED: &str = "ÅÇĎÉĞĦÎĶĻÑÖŘŠȚÛŴÝŽåçďéğħîķļñöřšțûŵýž";
    PLAIN
        .chars()
        .zip(DRESSED.chars())
        .find(|(p, _)| *p == c)
        .map_or(c, |(_, d)| d)
}

/// English with an accent on every letter that can have one, and 40% longer, as translations tend to be. Places, markup and
/// `<<mouse|gamepad>>` stay as they are.
pub fn dress_up(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    // Letters that are still owed, in tenths.
    let mut owed = 0;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let close = match c {
            '{' => Some('}'),
            '[' => Some(']'),
            _ => None,
        };
        if let Some(end) = close.and_then(|e| rest.find(e)) {
            out.push_str(&rest[..=end]);
            rest = &rest[end + 1..];
            continue;
        }
        rest = &rest[c.len_utf8()..];
        let d = accented(c);
        out.push(d);
        if c.is_alphabetic() {
            owed += 4;
        }
        // More of the same vowel is as wide as a longer word, and can still be read.
        if matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u') {
            while owed >= 10 {
                out.extend(d.to_lowercase());
                owed -= 10;
            }
        }
    }
    out
}
