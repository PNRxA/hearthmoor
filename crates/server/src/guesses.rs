//! Passwords tried by those who come with a code. To Lilypad, whoever joins again is somebody else, so what one of them may do says
//! nothing about how often one person tries, and all of them together have a limit as well.

use crate::{net::subnet, save::TokenHash};
use std::{
    collections::{HashMap, HashSet},
    net::IpAddr,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

/// How many wrong passwords there may be at once, and how long it takes until there may be one more. A Lilypad server lets one address
/// join 30 times and then every other second, and each time is good for one guess. So one address alone never uses this up.
const BURST: f64 = 40.0;
const EVERY: Duration = Duration::from_secs(1);
/// How long to wait for a turn. Shorter than the patience of both games.
const PATIENCE: Duration = Duration::from_secs(5);
/// How long a wrong guess is held against a guest. Nobody stays that long without playing when others want in.
const GRUDGE: Duration = Duration::from_secs(3600);
/// Between two warnings in the log.
const QUIET: Duration = Duration::from_secs(600);

#[derive(Default)]
pub struct Guesses(Mutex<Book>);

#[derive(Default)]
struct Book {
    /// Used up of `BURST`, and more if somebody waits, as of the time beside it.
    used: f64,
    since: Option<Instant>,
    /// Who has guessed wrong, or is about to find out.
    tried: HashMap<IpAddr, Instant>,
    /// Keys of those who are known to have been in. They wait for nobody.
    friends: HashSet<TokenHash>,
    warned: Option<Instant>,
}

/// Leave to try one password. It counts as wrong until it was right.
pub struct Turn<'a> {
    all: &'a Guesses,
    ip: IpAddr,
    who: TokenHash,
    /// It has taken from what there is for everybody.
    counted: bool,
}

impl Guesses {
    fn book(&self) -> MutexGuard<'_, Book> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn know(&self, friends: impl IntoIterator<Item = TokenHash>) {
        self.book().friends.extend(friends);
    }

    /// `None` if this guest has had their guess, or if there have been too many by all of them. `who` has shown that this key is theirs.
    pub async fn turn(&self, ip: IpAddr, who: TokenHash) -> Option<Turn<'_>> {
        let ip = subnet(ip);
        let (counted, wait) = self.book().next(ip, who, Instant::now())?;
        tokio::time::sleep(wait).await;
        Some(Turn {
            all: self,
            ip,
            who,
            counted,
        })
    }
}

impl Book {
    /// Whether it counts for everybody, and how long to wait.
    fn next(&mut self, ip: IpAddr, who: TokenHash, now: Instant) -> Option<(bool, Duration)> {
        self.tried.retain(|_, t| now - *t < GRUDGE);
        if self.tried.contains_key(&ip) {
            return None;
        }
        // If they are wrong now, somebody has changed the password, and they are like everybody else until they know it.
        if self.friends.remove(&who) {
            self.tried.insert(ip, now);
            return Some((false, Duration::ZERO));
        }
        let regained = (now - self.since.unwrap_or(now)).as_secs_f64() / EVERY.as_secs_f64();
        (self.used, self.since) = ((self.used - regained).max(0.0), Some(now));
        let wait = EVERY.mul_f64((self.used + 1.0 - BURST).max(0.0));
        if wait > PATIENCE {
            if self.warned.is_none_or(|t| now - t > QUIET) {
                self.warned = Some(now);
                tracing::warn!(
                    "somebody is trying many passwords with the code, so new players who know the right one may have to wait; \
                     --new-code keeps them out"
                );
            }
            return None;
        }
        self.used += 1.0;
        self.tried.insert(ip, now);
        Some((true, wait))
    }

    fn was_right(&mut self, ip: IpAddr, who: TokenHash, counted: bool) {
        self.tried.remove(&ip);
        self.friends.insert(who);
        if counted {
            self.used = (self.used - 1.0).max(0.0);
        }
    }
}

impl Turn<'_> {
    pub fn was_right(self) {
        self.all.book().was_right(self.ip, self.who, self.counted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: Duration = Duration::from_secs(1);

    fn ip(n: u16) -> IpAddr {
        IpAddr::from([0x2001, 0xdb8, 0, n, 0, 0, 0, 0])
    }

    #[test]
    fn joining_again_does_not_help_guessing() {
        let (mut all, start) = (Book::default(), Instant::now());
        // Many addresses, and another guest for each try.
        let (mut now, mut tried) = (start, 0.0);
        for n in 0..20_000 {
            now += SECOND / 10;
            tried += f64::from(all.next(ip(n), [1; 32], now).is_some());
        }
        let most = BURST + PATIENCE.as_secs_f64() + (now - start).as_secs_f64() + 1.0;
        assert!((most - 5.0..=most).contains(&tried), "{tried} of {most}");
        assert_eq!(all.next(ip(20_000), [1; 32], now), None);
        // Whoever has been in before does not notice.
        all.friends.insert([2; 32]);
        assert_eq!(all.next(ip(20_001), [2; 32], now), Some((false, Duration::ZERO)));
        // And it is over soon after.
        assert!(all.next(ip(20_002), [3; 32], now + SECOND * 2).is_some());
        let rested = all.next(ip(20_003), [3; 32], now + SECOND * 60);
        assert_eq!(rested, Some((true, Duration::ZERO)));
    }

    #[test]
    fn one_address_does_not_keep_others_out() {
        let (mut all, mut now) = (Book::default(), Instant::now());
        for n in 0..1000 {
            // As fast as a Lilypad server lets them join.
            assert!(all.next(ip(n), [1; 32], now).is_some());
            let (_, wait) = all.next(ip(5000 + n), [2; 32], now).expect("a newcomer has a turn");
            assert_eq!(wait, Duration::ZERO);
            all.was_right(ip(5000 + n), [2; 32], true);
            all.friends.clear();
            if n >= 30 {
                now += SECOND * 2;
            }
        }
    }

    #[test]
    fn right_ones_cost_nothing_and_wrong_ones_are_the_last() {
        let (mut all, now) = (Book::default(), Instant::now());
        for _ in 0..100 {
            let (counted, _) = all.next(ip(1), [1; 32], now).unwrap();
            all.was_right(ip(1), [1; 32], counted);
        }
        assert_eq!(all.used, 0.0);
        assert!(all.next(ip(2), [2; 32], now).is_some());
        assert_eq!(all.next(ip(2), [3; 32], now), None, "with another key either");
        assert!(all.next(ip(3), [2; 32], now).is_some(), "but when they join again");
        // The password has changed, and a friend does not know the new one.
        assert_eq!(all.next(ip(1), [1; 32], now), Some((false, Duration::ZERO)));
        assert_eq!(all.next(ip(1), [1; 32], now), None);
        assert_eq!(
            all.next(ip(4), [1; 32], now),
            Some((true, Duration::ZERO)),
            "like everybody else"
        );
    }
}
