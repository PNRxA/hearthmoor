//! Hashing, noise and easing shared by the renderer.

/// Stateless hash of a tile and a salt, used wherever a "random" look must stay put.
pub fn hash(x: i32, y: i32, salt: u32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// 0..1
pub fn hashf(x: i32, y: i32, salt: u32) -> f32 {
    (hash(x, y, salt) >> 8) as f32 / (1u32 << 24) as f32
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 0 below `a`, 1 above `b`, smooth between.
pub fn ramp(a: f32, b: f32, x: f32) -> f32 {
    smooth((x - a) / (b - a))
}

/// Value noise that repeats every `period` cells.
pub fn tile_noise(x: f32, y: f32, period: i32, salt: u32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (smooth(x - ix as f32), smooth(y - iy as f32));
    let at = |dx: i32, dy: i32| hashf((ix + dx).rem_euclid(period), (iy + dy).rem_euclid(period), salt);
    lerp(lerp(at(0, 0), at(1, 0), fx), lerp(at(0, 1), at(1, 1), fx), fy)
}

/// Repeating fractal noise over the unit square, 0..1.
pub fn fbm(u: f32, v: f32, base: i32, octaves: u32, salt: u32) -> f32 {
    let (mut sum, mut amp, mut norm) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        let p = base << o;
        sum += amp * tile_noise(u * p as f32, v * p as f32, p, salt + o);
        norm += amp;
        amp *= 0.5;
    }
    sum / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_repeats_and_stays_in_range() {
        for i in 0..50 {
            let v = i as f32 / 50.0;
            let (a, b) = (fbm(0.0, v, 4, 4, 7), fbm(1.0, v, 4, 4, 7));
            assert!((a - b).abs() < 1e-4 && (0.0..=1.0).contains(&a));
        }
    }
}
