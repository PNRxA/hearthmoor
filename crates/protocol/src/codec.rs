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

/// Four tiles per byte, lowest bits first.
pub fn pack_sight(grid: &[Sight]) -> Vec<u8> {
    grid.chunks(4)
        .map(|c| c.iter().enumerate().fold(0, |b, (i, s)| b | (*s as u8) << (i * 2)))
        .collect()
}

/// Inverse of [`pack_sight`]. Missing bytes read as `Unknown`.
pub fn unpack_sight(packed: &[u8], len: usize) -> Vec<Sight> {
    (0..len)
        .map(|i| match packed.get(i / 4).map_or(0, |b| b >> ((i % 4) * 2) & 3) {
            0 => Sight::Unknown,
            1 => Sight::Explored,
            _ => Sight::Visible,
        })
        .collect()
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

    #[test]
    fn sight_round_trip() {
        let g: Vec<_> = (0..11)
            .map(|i| [Sight::Unknown, Sight::Explored, Sight::Visible][i % 3])
            .collect();
        assert_eq!(unpack_sight(&pack_sight(&g), 11), g);
    }

    #[test]
    fn hello_debug_hides_secrets() {
        let h = Hello {
            version: 1,
            token: [42; 32],
            name: "A".into(),
            culture: hm_content::Culture::Aldermoor,
            password: Some("pw".into()),
        };
        let s = format!("{h:?}");
        assert!(!s.contains("42") && !s.contains("pw"));
    }
}
