//! Which letters a TrueType font has.

use std::collections::BTreeSet;

#[derive(Default)]
pub struct Font {
    has: BTreeSet<u32>,
}

fn at<const N: usize>(data: &[u8], i: usize) -> Option<[u8; N]> {
    data.get(i..i + N)?.try_into().ok()
}
fn short(data: &[u8], i: usize) -> Option<usize> {
    at(data, i).map(u16::from_be_bytes).map(usize::from)
}
fn long(data: &[u8], i: usize) -> Option<u32> {
    at(data, i).map(u32::from_be_bytes)
}

impl Font {
    /// Reads the `cmap` table. A letter that points to the empty box counts as missing.
    pub fn read(data: &[u8]) -> Option<Self> {
        let tables = short(data, 4)?;
        let cmap = (0..tables)
            .map(|t| 12 + t * 16)
            .find(|&t| data.get(t..t + 4) == Some(b"cmap"))?;
        let cmap = data.get(long(data, cmap + 8)? as usize..)?;
        let mut has = BTreeSet::new();
        for i in 0..short(cmap, 2)? {
            let sub = cmap.get(long(cmap, 4 + i * 8 + 4)? as usize..)?;
            match short(sub, 0)? {
                4 => {
                    let n = short(sub, 6)?;
                    for s in (0..n).step_by(2) {
                        let (end, start) = (short(sub, 14 + s)?, short(sub, 16 + n + s)?);
                        let (delta, offset) = (short(sub, 16 + 2 * n + s)?, short(sub, 16 + 3 * n + s)?);
                        for c in start..=end.min(0xfffe) {
                            let glyph = if offset == 0 {
                                (c + delta) & 0xffff
                            } else {
                                match short(sub, 16 + 3 * n + s + offset + 2 * (c - start))? {
                                    0 => 0,
                                    g => (g + delta) & 0xffff,
                                }
                            };
                            if glyph != 0 {
                                has.insert(c as u32);
                            }
                        }
                    }
                }
                12 => {
                    for g in 0..long(sub, 12)? as usize {
                        let (from, to) = (long(sub, 16 + g * 12)?, long(sub, 20 + g * 12)?);
                        has.extend(
                            (from..=to.min(from + 0xffff)).filter(|_| long(sub, 24 + g * 12) != Some(0) || from != to),
                        );
                    }
                }
                _ => {}
            }
        }
        Some(Self { has })
    }

    pub fn has(&self, c: char) -> bool {
        self.has.contains(&(c as u32))
    }

    /// The letters of a text that it does not have.
    pub fn missing(&self, text: &str) -> BTreeSet<char> {
        text.chars().filter(|c| !c.is_control() && !self.has(*c)).collect()
    }
}
