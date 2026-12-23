//! How far a client is behind.
//!
//! What has been written to the socket has not arrived: buffers of the system, and for guests with a code also those of Lilypad,
//! swallow megabytes and always look ready for more. On a slow line that would be many seconds of old news. So every bit of news
//! is followed by a WebSocket ping, which the client answers once it has read everything before it. From the answers we know how
//! much is still under way, and how much the line can take without falling behind. Whoever has enough under way gets nothing new
//! until they have caught up, and then the newest state at once.
//!
//! **Whatever else is sent, and whatever the answers say, there is news of the world again [`STALE`] after the last has arrived. If that
//! takes long, there is some all the same: [`AT_LAST`] after it was sent, or twice as long as the one before was under way, and for
//! each that is sent on top of another the wait doubles.** So a line that is too slow is never buried under news. All of this is
//! guessing, and a wrong guess may make the world less smooth, but must never make it stand still. [`Flow::room`] alone sees to that.
//! Everything else in here may be wrong without breaking it.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

/// How much may be under way: to begin with, and at least and at most.
const WINDOW: u64 = 128 * 1024;
const NARROW: u64 = 8 * 1024;
const WIDE: u64 = 1024 * 1024;
/// Later than their quickest answer by this much, and the client is behind.
const LATE: Duration = Duration::from_millis(600);
/// The same for giving them less at once, and below the second for trying more.
const SLOW: Duration = Duration::from_millis(350);
const QUICK: Duration = Duration::from_millis(120);

/// If answers are slow, how often to find out whether the line itself has become longer.
const DOUBT: Duration = Duration::from_secs(30);
/// So little does not delay an answer: orders are confirmed and people talk all the time.
const LITTLE: u64 = 2 * 1024;
/// How old the last news of the world may become for somebody whose line can carry more. Updates come five times a second, so it can be
/// a fifth of a second more. Time enough to find out about the line, unless somebody talks all the while.
const STALE: Duration = Duration::from_millis(1500);
/// The longest without any for those who never answer, or whose line is busy with the last, but see `State::wait`. Finding out does not
/// take longer either.
const AT_LAST: Duration = Duration::from_secs(9);

pub struct Flow(Mutex<State>);

/// Counts in bytes since the beginning, so that nothing is ever counted twice.
struct State {
    queued: u64,
    written: u64,
    arrived: u64,
    window: u64,
    /// The question that is out: its number, when it was asked, and what had been written before it.
    asked: Option<(u64, Instant, u64)>,
    number: u64,
    last: Option<Instant>,
    quickest: Option<Duration>,
    /// Since when that holds. Lines change: from a direct way to a relay, or when somebody turns on a VPN.
    since: Option<Instant>,
    /// Is it the line or what we send? To find out, the world has been held back since then, until an answer has next to nothing before it.
    doubt: Option<Instant>,
    /// When there was news of the world last, and what had been queued by then.
    news: (Instant, u64),
    /// And when that had arrived.
    landed: Option<Instant>,
    /// How long to wait for that before there is more. At least [`AT_LAST`], and longer if the line needs longer for one update: otherwise
    /// each would wait behind the one before, and the player would live further and further in the past.
    wait: Duration,
    /// The last word has been said.
    over: bool,
}

impl Default for Flow {
    fn default() -> Self {
        Self(Mutex::new(State {
            queued: 0,
            written: 0,
            arrived: 0,
            window: WINDOW,
            asked: None,
            number: 0,
            last: None,
            quickest: None,
            since: None,
            doubt: None,
            news: (Instant::now(), 0),
            landed: None,
            wait: AT_LAST,
            over: false,
        }))
    }
}

impl State {
    fn in_doubt(&self, now: Instant) -> bool {
        self.doubt.is_some_and(|at| now.saturating_duration_since(at) < AT_LAST)
    }

    fn is_late(&self, now: Instant) -> bool {
        let allowed = LATE + self.quickest.unwrap_or_default();
        self.asked
            .is_some_and(|(_, at, _)| now.saturating_duration_since(at) > allowed)
    }
}

impl Flow {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns how much waits to be written, this included.
    pub fn queue(&self, bytes: usize) -> u64 {
        let mut s = self.lock();
        s.queued += bytes as u64;
        s.queued - s.written
    }

    pub fn wrote(&self, bytes: usize) {
        self.lock().written += bytes as u64;
    }

    /// The number of a ping, if it is time for one: there is news to follow up, or nothing has been asked for as long as `idle`.
    pub fn ask(&self, now: Instant, idle: Duration) -> Option<u64> {
        let mut s = self.lock();
        let quiet = s.last.is_none_or(|at| now.saturating_duration_since(at) >= idle);
        if s.over || s.asked.is_some() || s.written == s.arrived && !quiet && !s.in_doubt(now) {
            return None;
        }
        s.number += 1;
        s.last = Some(now);
        s.asked = Some((s.number, now, s.written));
        Some(s.number)
    }

    /// No more questions: only the goodbye is still to come, and an answer to one may find the door closed.
    pub fn finish(&self) {
        self.lock().over = true;
    }

    /// Returns how long the answer took. `None` if nobody has asked that.
    pub fn answer(&self, number: u64, now: Instant) -> Option<Duration> {
        let mut s = self.lock();
        let (_, at, written) = s.asked.take_if(|a| a.0 == number)?;
        let took = now.saturating_duration_since(at);
        let news = written - s.arrived;
        s.arrived = written;
        if s.landed.is_none() && s.arrived >= s.news.1 {
            s.landed = Some(now);
            s.wait = AT_LAST.max(2 * now.saturating_duration_since(s.news.0));
        }
        if s.doubt.is_some() && news <= LITTLE {
            (s.doubt, s.quickest) = (None, None);
        } else if s.doubt.is_some() && !s.in_doubt(now) {
            // Never quiet enough to tell. Another time.
            (s.doubt, s.since) = (None, Some(now));
        }
        if s.quickest.is_none_or(|q| took < q) {
            s.quickest = Some(took);
            s.since = Some(now);
        }
        let quickest = s.quickest.unwrap_or(took);
        let extra = took - quickest;
        if extra > SLOW {
            if s.doubt.is_none() && s.since.is_none_or(|t| now.saturating_duration_since(t) > DOUBT) {
                s.doubt = Some(now);
            }
            s.window = (s.window / 2).max(NARROW);
        } else if extra < QUICK && news >= s.window / 2 {
            s.window = (s.window * 2).min(WIDE);
        }
        Some(took)
    }

    /// How much more may be sent without falling behind. Zero for those who are behind already, but see above: never for long.
    pub fn room(&self, now: Instant) -> usize {
        let s = self.lock();
        let held_back = s.is_late(now) || s.in_doubt(now);
        let room = match held_back {
            true => 0,
            false => s.window.saturating_sub(s.queued - s.arrived),
        };
        let since = |at| now.saturating_duration_since(at);
        let overdue = since(s.news.0) >= s.wait || s.landed.is_some_and(|at| since(at) >= STALE);
        (if overdue { room.max(NARROW) } else { room }) as usize
    }

    /// The client gets the newest state of the world.
    pub fn told(&self, now: Instant) {
        let mut s = self.lock();
        // On top of the last. Whoever has never answered anything will not tell us when that arrives either.
        if s.landed.is_none() && s.quickest.is_some() && now.saturating_duration_since(s.news.0) >= s.wait {
            s.wait = s.wait.saturating_mul(2);
        }
        s.news = (now, s.queued);
        s.landed = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDLE: Duration = Duration::from_secs(5);
    const UPDATE: Duration = Duration::from_millis(210);

    #[test]
    fn a_quiet_line_is_asked_now_and_then() {
        let (f, t) = (Flow::default(), Instant::now());
        let first = f.ask(t, IDLE).unwrap();
        assert_eq!(f.ask(t + IDLE, IDLE), None, "one at a time");
        assert_eq!(f.answer(first + 1, t), None, "nobody asked that");
        let ms = Duration::from_millis;
        assert_eq!(f.answer(first, t + ms(30)), Some(ms(30)));
        assert_eq!(f.answer(first, t + ms(40)), None, "once is enough");
        assert_eq!(f.ask(t + ms(200), IDLE), None);
        assert!(f.ask(t + IDLE, IDLE).is_some());
    }

    /// Plays ten minutes over a line that takes so many bytes per second, with updates five times a second. Buffers on the way
    /// take anything. Returns how old the last news was when it arrived, and how much came in all.
    fn play(rate: u64, delay: Duration, update: usize) -> (Duration, u64) {
        let (worst, came, _) = play_over(rate, |_| delay, update, 0);
        (worst, came)
    }

    /// The same if the delay changes, which gets the seconds since the beginning, and if there are so many bytes of something else ten
    /// times a second, whether they are behind or not. Also returns the longest time without news.
    fn play_over(
        rate: u64,
        delay: impl Fn(u64) -> Duration,
        update: usize,
        chatter: usize,
    ) -> (Duration, u64, Duration) {
        let (mut news, mut pause) = (Instant::now(), Duration::ZERO);
        let (f, start) = (Flow::default(), Instant::now());
        // When the line is free, and what is on it: when it arrives, and the number of the ping if it is one.
        let (mut free, mut answers) = (start, Vec::<(Instant, u64)>::new());
        let (mut worst, mut came) = (Duration::ZERO, 0);
        for step in 0..60_000 {
            let (now, delay) = (start + Duration::from_millis(10 * step), delay(step / 100));
            answers.retain(|(at, number)| {
                if *at <= now {
                    f.answer(*number, *at);
                }
                *at > now
            });
            if step % 10 == 0 && chatter > 0 {
                f.queue(chatter);
                f.wrote(chatter);
                free = free.max(now) + Duration::from_secs_f64(chatter as f64 / rate as f64);
            }
            if step % 20 == 0 && f.room(now) > 0 {
                pause = pause.max(now.saturating_duration_since(news));
                news = now;
                f.queue(update);
                f.told(now);
                f.wrote(update);
                free = free.max(now) + Duration::from_secs_f64(update as f64 / rate as f64);
                came += update as u64;
                if step > 6_000 {
                    worst = worst.max(free + delay - now);
                }
            }
            if let Some(number) = f.ask(now, IDLE) {
                answers.push((free.max(now) + delay * 2, number));
            }
        }
        (worst, came, pause.max(start + Duration::from_secs(600) - news))
    }

    #[test]
    fn news_is_fresh_on_every_line() {
        let ms = Duration::from_millis;
        // A tenth of what we would like to send. Without a look at the answers they would be nine minutes behind by now.
        let (old, came) = play(4_000, ms(50), 8_000);
        assert!(old < ms(5_000), "{old:?}");
        assert!(came > 4_000 * 600 / 2, "and the line is put to use: {came}");
        let (old, _) = play(20_000, ms(50), 8_000);
        assert!(old < ms(1_500), "{old:?}");
        // From the other side of the world, but with room enough: nothing is left out, but for one while we do not know yet how far they are.
        for delay in [ms(5), ms(150), ms(400)] {
            let (old, came) = play(1_000_000, delay, 8_000);
            assert!(old < delay + ms(20), "{old:?}");
            assert!(came >= 2_999 * 8_000, "{came}");
        }
    }

    /// One update alone takes such a line longer than [`AT_LAST`], as in a large old world.
    #[test]
    fn a_line_that_is_much_too_slow_is_not_buried() {
        for (rate, update) in [(4_000, 30_000), (4_000, 45_000), (8_000, 90_000), (4_000, 60_000)] {
            let (old, came, pause) = play_over(rate, |_| Duration::from_millis(50), update, 10);
            let one = Duration::from_secs_f64(update as f64 / rate as f64);
            assert!(old < one * 4, "{rate} {update}: {old:?}");
            assert!(pause < one * 4, "{rate} {update}: {pause:?}");
            assert!(came > rate * 600 / 2, "and the line is put to use: {came}");
        }
    }

    #[test]
    fn a_line_may_get_longer() {
        let ms = Duration::from_millis;
        for longer in [400, 650] {
            // After two minutes, as when a direct way is lost and a relay on the other side of the world takes over.
            let (_, came, _) = play_over(1_000_000, |s| ms(if s < 120 { 5 } else { longer }), 8_000, 0);
            assert!(came >= 2_800 * 8_000, "{longer}: {}", came / 8_000);
        }
    }

    /// Orders are confirmed with a few bytes. The last is more than anybody says.
    #[test]
    fn the_world_goes_on_whatever_else_is_said() {
        let ms = Duration::from_millis;
        for (chatter, most) in [(10, 2_800), (100, 2_800), (2_000, 1)] {
            for (before, after) in [(5, 5), (5, 200), (150, 150), (5, 650)] {
                let spike = |s| {
                    ms(if s < 120 {
                        before
                    } else if s == 120 {
                        1_500
                    } else {
                        after
                    })
                };
                let (_, came, pause) = play_over(1_000_000, spike, 8_000, chatter);
                // To know that the last has arrived takes one way there and back, at worst in the middle of the spike.
                let known = ms(2 * 1_500 + 2 * after);
                assert!(pause < STALE + known + UPDATE, "{chatter} {before} {after}: {pause:?}");
                assert!(came >= most * 8_000, "{chatter} {before} {after}: {}", came / 8_000);
            }
        }
        // Even if they never answer.
        let (_, _, pause) = play_over(1_000_000, |_| Duration::from_secs(3_600), 8_000, 10);
        assert!(pause < AT_LAST + UPDATE, "{pause:?}");
        // And if the line is much too slow, what is on its way comes first, and to begin with that is a whole window.
        let (_, _, pause) = play_over(4_000, |_| ms(50), 8_000, 10);
        assert!(pause < AT_LAST * 2 + UPDATE, "{pause:?}");
    }
}
