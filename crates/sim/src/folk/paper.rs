//! The gazette: one page at the end of each season, put together from what the register has seen.

use super::*;
use hm_words::known;

/// Issues kept to read again.
const ISSUES: usize = 4;
const STORIES: usize = 5;
/// Tables of their own among the wordings that were used last.
const TURN_NEWS: u8 = 0;
const TURN_SMALL: u8 = 100;

/// A line that is neither on this page nor in any issue still lying around.
fn unread(d: &mut Desk, lines: &'static [&'static str], page: &[String]) -> &'static str {
    let old = |l: &str| {
        let kept = d.r.gazettes.iter().flat_map(|g| g.small.iter().chain(&g.ads));
        // Issues from before there were translations have the line itself.
        let said = known(l, &[]);
        kept.chain(page).any(|k| *k == said || k == l)
    };
    let new: Vec<&'static str> = lines.iter().copied().filter(|l| !old(l)).collect();
    let from = if new.is_empty() { lines } else { &new };
    from[d.rng.below(from.len())]
}

impl Sim {
    /// The season is over: prints a page if anybody is there to read it, and clears the desk.
    pub(super) fn press(&self, c: usize, d: &mut Desk) {
        let news = std::mem::take(&mut d.r.news);
        let tally = std::mem::take(&mut d.r.tally);
        // Computer realms have nobody to print for. If somebody takes over, the next issue is theirs.
        if self.civs[c].controller == Controller::Ai || d.r.people.is_empty() {
            return;
        }
        let page = self.compose(c, news, tally, d);
        let text = fill(GAZETTE_OUT, &[("name", &page.name), ("thing", &page.stories[0].0)]);
        d.out.push((NoticeKind::Info, text, None));
        d.r.gazettes.push(page);
        if d.r.gazettes.len() > ISSUES {
            d.r.gazettes.remove(0);
        }
    }

    fn compose(&self, c: usize, mut news: Vec<Item>, tally: Tally, d: &mut Desk) -> GazetteView {
        let civ = CivId(c as u16);
        let home = (self.capital(civ))
            .and_then(|at| (self.buildings.iter()).find(|b| b.owner == civ && b.is_town() && b.center().tile() == at))
            .or_else(|| self.buildings.iter().find(|b| b.owner == civ && b.is_town()))
            .and_then(|b| b.name.clone())
            .unwrap_or_else(|| self.civs[c].name.clone());
        let head = match d.r.masthead {
            Some(m) => usize::from(m) % MASTHEADS.len(),
            None => {
                let m = d.rng.below(MASTHEADS.len());
                d.r.masthead = Some(m as u8);
                m
            }
        };
        d.r.issue += 1;
        let say = |d: &mut Desk, table: u8, n: usize| {
            let dice = d.rng.u32();
            d.r.turn(table, n, dice)
        };

        // The heaviest first; among equals the latest.
        news.reverse();
        news.sort_by_key(|n| std::cmp::Reverse(n.what.weight()));
        let mut stories: Vec<(String, String)> = Vec::new();
        let mut kinds: Vec<News> = Vec::new();
        for n in news {
            if stories.len() >= STORIES || kinds.iter().filter(|k| **k == n.what).count() >= 2 {
                continue;
            }
            let all = n.what.stories();
            let k = say(d, TURN_NEWS + n.what as u8, all.len());
            let number = n.n.to_string();
            let with = [
                ("name", n.who.as_str()),
                ("other", &n.other),
                ("realm", &n.other),
                ("thing", &n.thing),
                ("town", &n.town),
                ("n", &number),
            ];
            stories.push((fill(all[k].0, &with), fill(all[k].1, &with)));
            kinds.push(n.what);
        }
        if stories.is_empty() {
            let q = QUIET[say(d, TURN_SMALL, QUIET.len())];
            stories.push((known(q.0, &[]), known(q.1, &[])));
        }
        let mut small: Vec<String> = Vec::new();
        for _ in 0..if stories.len() < 3 { 3 } else { 1 } {
            let line = unread(d, SMALL_NEWS, &small);
            small.push(known(line, &[]));
        }

        let mut register: Vec<String> = Vec::new();
        let rows: [(u16, u8, &[&str], &[&str]); 4] = [
            (tally.born, 2, REGISTER_ONE_BORN, REGISTER_BORN),
            (tally.wed, 3, REGISTER_ONE_WED, REGISTER_WED),
            (tally.died, 4, REGISTER_ONE_DIED, REGISTER_DIED),
            (tally.came, 5, REGISTER_ONE_CAME, REGISTER_CAME),
        ];
        for (n, table, one, many) in rows {
            // One is a different story from several.
            let (lines, table) = match n {
                0 => continue,
                1 => (one, table + 40),
                _ => (many, table),
            };
            let line = lines[say(d, TURN_SMALL + table, lines.len())];
            register.push(fill(line, &[("n", &n.to_string())]));
        }
        if register.is_empty() {
            register.push(known(REGISTER_NOBODY, &[]));
        }

        let letter = self.letter(c, d);
        let lines = letter.lines();
        let letter = known(lines[say(d, TURN_SMALL + 10 + letter as u8, lines.len())], &[]);
        let mut ads: Vec<String> = Vec::new();
        while ads.len() < 3 {
            let line = unread(d, ADS, &ads);
            ads.push(known(line, &[]));
        }
        // It is about the season to come.
        let weather = forecasts(self.season());
        let weather = weather[say(d, TURN_SMALL + 7, weather.len())];
        GazetteView {
            issue: d.r.issue,
            tick: self.tick,
            name: fill(MASTHEADS[head], &[("town", &home)]),
            motto: known(MOTTOES[head % MOTTOES.len()], &[]),
            stories,
            small,
            register,
            letter,
            ads,
            weather: known(weather, &[]),
        }
    }

    /// What readers are writing about, which is whatever is worst.
    fn letter(&self, c: usize, d: &mut Desk) -> Letter {
        let civ = &self.civs[c];
        let homeless = civ.pop.saturating_sub(civ.housing);
        let idle = civ.pop.saturating_sub(civ.employed + civ.builders);
        let mut all: Vec<Letter> = vec![Letter::Plain];
        if civ.hungry > 0 {
            all = vec![Letter::Hungry];
        } else {
            if matches!(civ.taxes, TaxRate::High | TaxRate::Harsh) {
                all.push(Letter::Taxes);
            }
            if homeless * 20 > civ.pop {
                all.push(Letter::Crowded);
            }
            if idle * 3 > civ.pop {
                all.push(Letter::Idle);
            }
            if !d.r.seen.wars.is_empty() {
                all.push(Letter::AtWar);
            }
            if civ.happiness < 35.0 {
                all.push(Letter::Glum);
            }
            if civ.happiness > 62.0 {
                all.push(Letter::Content);
            }
        }
        all[d.rng.below(all.len())]
    }
}
