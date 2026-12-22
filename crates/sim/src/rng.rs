use serde::{Deserialize, Serialize};

/// PCG32. Small, fast and part of the save file, so a loaded world rolls the same dice.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Rng {
    state: u64,
}

const INC: u64 = 0xda3e_39cb_94b9_5bdb;

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut r = Self {
            state: seed.wrapping_add(INC),
        };
        r.u32();
        r.u32();
        r
    }
    pub fn u32(&mut self) -> u32 {
        let s = self.state;
        self.state = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(INC);
        let x = (((s >> 18) ^ s) >> 27) as u32;
        x.rotate_right((s >> 59) as u32)
    }
    /// 0..1
    pub fn f32(&mut self) -> f32 {
        (self.u32() >> 8) as f32 / (1u32 << 24) as f32
    }
    /// 0..n; 0 when `n` is 0.
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            ((u64::from(self.u32()) * n as u64) >> 32) as usize
        }
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.f32() * (hi - lo)
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_bounds_and_repeatable() {
        let (mut a, mut b) = (Rng::new(5), Rng::new(5));
        for n in 1..2000 {
            let v = a.below(n);
            assert!(v < n);
            assert_eq!(v, b.below(n));
            assert!((0.0..1.0).contains(&a.f32()));
            b.f32();
        }
    }
}
