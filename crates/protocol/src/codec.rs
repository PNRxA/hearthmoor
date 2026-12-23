use crate::Sight;
use serde::{Serialize, de::DeserializeOwned};

#[derive(Debug, thiserror::Error)]
#[error("malformed message: {0}")]
pub struct DecodeError(#[from] postcard::Error);

pub fn encode<T: Serialize>(msg: &T) -> Vec<u8> {
    postcard::to_stdvec(msg).expect("protocol types always serialise")
}

/// Decodes a whole frame; trailing bytes are an error.
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, DecodeError> {
    let (value, rest) = postcard::take_from_bytes(bytes)?;
    if rest.is_empty() {
        Ok(value)
    } else {
        Err(DecodeError(postcard::Error::DeserializeBadEncoding))
    }
}

/// Runs at least this long spill into a varint.
const LONG_RUN: usize = 64;

/// Run-length encoding. Each run starts with a byte holding the `Sight` in its low two bits and `length - 1` above
/// them; 63 there means that the length is 64 plus the LEB128 varint that follows. Never exceeds a byte per tile.
pub fn pack_sight(grid: &[Sight]) -> Vec<u8> {
    let mut out = Vec::new();
    for run in grid.chunk_by(|a, b| a == b) {
        let short = run.len().min(LONG_RUN) - 1;
        out.push((short as u8) << 2 | run[0] as u8);
        if let Some(mut extra) = run.len().checked_sub(LONG_RUN) {
            while extra >= 0x80 {
                out.push(extra as u8 | 0x80);
                extra >>= 7;
            }
            out.push(extra as u8);
        }
    }
    out
}

/// Inverse of [`pack_sight`]. Always returns exactly `len` tiles: excess is ignored and missing data reads as `Unknown`.
pub fn unpack_sight(packed: &[u8], len: usize) -> Vec<Sight> {
    let mut grid = Vec::with_capacity(len);
    let mut bytes = packed.iter().copied();
    while grid.len() < len
        && let Some(head) = bytes.next()
    {
        let sight = match head & 3 {
            0 => Sight::Unknown,
            1 => Sight::Explored,
            _ => Sight::Visible,
        };
        let mut run = usize::from(head >> 2) + 1;
        if run == LONG_RUN {
            let (mut extra, mut shift) = (0u64, 0);
            for b in bytes.by_ref() {
                // Bits beyond any sane length are dropped.
                extra |= u64::from(b & 0x7f).checked_shl(shift).unwrap_or(0);
                shift += 7;
                if b < 0x80 {
                    break;
                }
            }
            run = run.saturating_add(usize::try_from(extra).unwrap_or(usize::MAX));
        }
        let end = grid.len().saturating_add(run).min(len);
        grid.resize(end, sight);
    }
    grid.resize(len, Sight::Unknown);
    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    #[test]
    fn round_trip() {
        let m = ClientMsg::Command {
            seq: 7,
            command: Command::HoldFestival,
        };
        assert_eq!(decode::<ClientMsg>(&encode(&m)).unwrap(), m);
        let mut bytes = encode(&m);
        bytes.push(0);
        assert!(decode::<ClientMsg>(&bytes).is_err());
    }

    const SIGHTS: [Sight; 3] = [Sight::Unknown, Sight::Explored, Sight::Visible];

    #[test]
    fn sight_round_trip() {
        for run in [1, 2, 62, 63, 64, 65, 191, 192, 193, 16_447, 16_448, 16_449, 70_000] {
            let g: Vec<_> = (0..run * 4 + 1).map(|i| SIGHTS[i / run % 3]).collect();
            let packed = pack_sight(&g);
            assert_eq!(unpack_sight(&packed, g.len()), g, "runs of {run}");
            assert!(packed.len() <= 5 * 4, "runs of {run} take {}", packed.len());
        }
        assert!(pack_sight(&[]).is_empty());
        assert!(unpack_sight(&[], 0).is_empty());
    }

    #[test]
    fn sight_worst_case_is_a_byte_per_tile() {
        let g: Vec<_> = (0..65_536).map(|i| SIGHTS[i % 3]).collect();
        let packed = pack_sight(&g);
        assert_eq!(packed.len(), g.len());
        assert_eq!(unpack_sight(&packed, g.len()), g);
    }

    #[test]
    fn malformed_sight_still_fills_the_grid() {
        use Sight::*;
        // Missing data, and data beyond the end.
        assert_eq!(
            unpack_sight(&[2 << 2 | 1], 5),
            [Explored, Explored, Explored, Unknown, Unknown]
        );
        assert_eq!(unpack_sight(&[62 << 2 | 2, 1], 3), [Visible; 3]);
        // Truncated, oversized and endless lengths; the unused fourth value.
        assert_eq!(
            unpack_sight(&[0xff], 100),
            [&[Visible; 64][..], &[Unknown; 36]].concat()
        );
        assert_eq!(
            unpack_sight(&[0xfe, 0x81], 100),
            [&[Visible; 65][..], &[Unknown; 35]].concat()
        );
        let mut endless = vec![0xfe];
        endless.extend([0xff; 10_000]);
        assert_eq!(unpack_sight(&endless, 100), [Visible; 100]);
        // Any bytes at all.
        let mut seed = 1u32;
        for n in 0..2000 {
            let junk: Vec<u8> = (0..n % 50)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
                .collect();
            assert_eq!(unpack_sight(&junk, n).len(), n);
        }
    }

    #[test]
    fn hello_debug_hides_secrets() {
        let h = Hello {
            version: 1,
            token: [42; 32],
            name: "A".into(),
            culture: hm_content::Culture::Aldermoor,
            password: Some("pw".into()),
            signature: None,
            watchword: None,
        };
        let s = format!("{h:?}");
        assert!(!s.contains("42") && !s.contains("pw"));
    }
}
