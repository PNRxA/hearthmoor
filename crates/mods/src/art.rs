//! Pictures from strangers. Decoded here, with limits, so that the engine only ever gets plain pixels.

use crate::limits;
use hm_words::say;
use std::io::Cursor;

/// Plain pixels, four bytes each: red, green, blue and alpha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

/// Pixels of a tile.
pub const TILE: u32 = 16;
/// How far a building may rise above its footprint.
pub const RISE: u32 = 32;

pub fn read(bytes: &[u8]) -> Result<Picture, String> {
    let bad = |_| say!("This is not a picture the game can read. It has to be a PNG.");
    if bytes.len() > limits::PICTURE {
        return Err(say!(
            "This picture is too large. It may have {most} KB.",
            most = limits::PICTURE / 1024
        ));
    }
    let most = (limits::PICTURE_SIDE * limits::PICTURE_SIDE * 8) as usize;
    let mut reader = png::Decoder::new_with_limits(Cursor::new(bytes), png::Limits { bytes: most * 2 });
    reader.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = reader.read_info().map_err(bad)?;
    let (w, h) = (reader.info().width, reader.info().height);
    let side = limits::PICTURE_SIDE;
    if w == 0 || h == 0 || w > side || h > side {
        return Err(say!(
            "This picture is {w} by {h} pixels. It may be {side} by {side}.",
            w,
            h,
            side
        ));
    }
    let size = reader.output_buffer_size().filter(|n| *n <= most);
    let mut raw = vec![0; size.ok_or(say!("This picture is too large."))?];
    let info = reader.next_frame(&mut raw).map_err(bad)?;
    let n = (w * h) as usize;
    let px: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => raw,
        png::ColorType::GrayscaleAlpha => (raw.as_chunks::<2>().0.iter())
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        _ => return Err(say!("This picture has a kind of colours that the game cannot read.")),
    };
    if px.len() < n * 4 {
        return Err(say!("This picture is incomplete."));
    }
    let mut px = px;
    px.truncate(n * 4);
    // Nothing in the game is see-through by halves.
    for p in px.as_chunks_mut::<4>().0 {
        p[3] = if p[3] < 128 { 0 } else { 255 };
        if p[3] == 0 {
            p[..3].fill(0);
        }
    }
    Ok(Picture { w, h, px })
}
