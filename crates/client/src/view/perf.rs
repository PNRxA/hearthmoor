//! Where the time goes. Only the benchmark listens (feature `fixture`); in the game all of this compiles to nothing.

#[cfg(feature = "fixture")]
mod on {
    use std::{cell::RefCell, collections::BTreeMap, time::Instant};

    thread_local! {
        static TALLY: RefCell<BTreeMap<&'static str, f64>> = RefCell::default();
        static WORST: RefCell<BTreeMap<&'static str, f64>> = RefCell::default();
    }

    /// The longest single time under each name.
    pub fn take_worst() -> BTreeMap<&'static str, f64> {
        WORST.take()
    }

    /// Adds the time until it is dropped to a name, in milliseconds.
    pub struct Span(&'static str, Instant);

    pub fn span(name: &'static str) -> Span {
        Span(name, Instant::now())
    }

    impl Drop for Span {
        fn drop(&mut self) {
            let ms = self.1.elapsed().as_secs_f64() * 1e3;
            count(self.0, ms);
            WORST.with_borrow_mut(|t| {
                let worst = t.entry(self.0).or_default();
                *worst = ms.max(*worst);
            });
        }
    }

    pub fn count(name: &'static str, n: f64) {
        TALLY.with_borrow_mut(|t| *t.entry(name).or_default() += n);
    }

    pub fn take() -> BTreeMap<&'static str, f64> {
        TALLY.take()
    }
}

#[cfg(not(feature = "fixture"))]
mod on {
    pub struct Span;

    impl Drop for Span {
        fn drop(&mut self) {}
    }

    #[inline(always)]
    pub fn span(_: &'static str) -> Span {
        Span
    }

    #[inline(always)]
    pub fn count(_: &'static str, _: f64) {}
}

pub use on::*;
