//! What happened to a realm while nobody was there to rule it, told in a few lines when somebody returns.

use hm_content::*;
use hm_protocol::*;
use hm_sim::Sim;
use hm_words::{known, mark, say, sentences};
use serde::{Deserialize, Serialize};

/// Shorter absences are not worth a report, unless there was trouble.
const WORTH_TELLING: u64 = 60 * TICKS_PER_SECOND as u64;
/// Kinds of trouble remembered per realm, and how many of them are told in full.
const MAX_TROUBLES: usize = 32;
const TOLD_TROUBLES: usize = 3;

#[derive(Clone, Serialize, Deserialize)]
pub struct Away {
    since: u64,
    before: Census,
    /// Bad news by text, latest last.
    troubles: Vec<(String, Option<TilePos>)>,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Census {
    people: u32,
    buildings: u32,
    age: Age,
}

impl Census {
    fn of(sim: &Sim, civ: CivId) -> Option<Self> {
        let info = sim.lobby().into_iter().find(|c| c.id == civ)?;
        let mine = |b: &&BuildingView| b.owner == civ && b.kind != BuildingKind::Wall;
        Some(Self {
            people: info.population,
            buildings: sim.buildings_for(civ).iter().filter(mine).count() as u32,
            age: info.age,
        })
    }
}

impl Away {
    /// Call when the last ruler goes or loses their connection.
    pub fn new(sim: &Sim, civ: CivId) -> Option<Self> {
        Some(Self {
            since: sim.tick(),
            before: Census::of(sim, civ)?,
            troubles: Vec::new(),
        })
    }

    pub fn hear(&mut self, notice: &Notice) {
        if notice.kind != NoticeKind::Danger {
            return;
        }
        self.troubles.retain(|t| t.0 != notice.text);
        if self.troubles.len() == MAX_TROUBLES {
            self.troubles.remove(0);
        }
        self.troubles.push((notice.text.clone(), notice.at));
    }

    /// The news, least important first: the client puts the latest line on top.
    pub fn report(&self, sim: &Sim, civ: CivId) -> Vec<Notice> {
        let Some(now) = Census::of(sim, civ) else { return vec![] };
        let gone = sim.tick().saturating_sub(self.since);
        if gone < WORTH_TELLING && self.troubles.is_empty() {
            return vec![];
        }
        let at = sim.capital(civ);
        let notice = |kind, text, at| Notice { kind, text, at };
        let mut news = Vec::new();
        if now.age > self.before.age {
            let text = say!("Your realm has reached a new age: {age}.", age = now.age.word());
            news.push(notice(NoticeKind::Good, text, at));
        }
        if let Some((_, place)) = self.troubles.last() {
            let told: Vec<&str> = self
                .troubles
                .iter()
                .rev()
                .take(TOLD_TROUBLES)
                .map(|t| t.0.as_str())
                .collect();
            let left = self.troubles.len() - told.len();
            let mut text = say!("Trouble while you were away: {news}", news = sentences(&told));
            if left > 0 {
                text = say!(left => "{news} And one more trouble.", "{news} And {n} more troubles.", news = text);
            }
            news.push(notice(NoticeKind::Danger, text, *place));
        }
        let worse = now.people < self.before.people || now.buildings < self.before.buildings;
        let text = say!(
            "While you were away, {time}. {people} {buildings}",
            time = passed(gone),
            people = change(
                mark!("Citizens: {before} to {now}."),
                mark!("Citizens: still {now}."),
                self.before.people,
                now.people
            ),
            buildings = change(
                mark!("Buildings: {before} to {now}."),
                mark!("Buildings: still {now}."),
                self.before.buildings,
                now.buildings
            ),
        );
        let kind = if worse { NoticeKind::Warning } else { NoticeKind::Good };
        news.push(notice(kind, text, at));
        news
    }
}

/// For the end of a sentence.
fn passed(ticks: u64) -> String {
    match ticks / TICKS_PER_DAY {
        0 => say!("less than a day passed"),
        days => say!(days => "a day passed", "{n} days passed"),
    }
}

fn change(moved: &str, same: &str, before: u32, now: u32) -> String {
    known(
        if before == now { same } else { moved },
        &[("before", &before), ("now", &now)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use hm_sim::{CivSpec, Controller, SimConfig};
    use hm_words::english;

    #[test]
    fn tells_what_changed() {
        let mut sim = Sim::new(SimConfig {
            width: 128,
            height: 128,
            ai_civs: 0,
            raiders: false,
            ..SimConfig::default()
        });
        let spec = CivSpec {
            name: "Home".into(),
            culture: Culture::Aldermoor,
            controller: Controller::Steward,
        };
        let civ = sim.spawn_civ(spec).unwrap();
        let mut away = Away::new(&sim, civ).unwrap();
        assert!(away.report(&sim, civ).is_empty(), "nothing to tell yet");

        let danger = |text: &str| Notice {
            kind: NoticeKind::Danger,
            text: text.into(),
            at: Some(TilePos::new(3, 4)),
        };
        for text in ["A.", "B.", "C.", "A.", "D."] {
            away.hear(&danger(text));
        }
        away.hear(&Notice {
            kind: NoticeKind::Good,
            ..danger("Nice.")
        });
        let news = away.report(&sim, civ);
        assert_eq!(
            english(&news[0].text),
            "Trouble while you were away: D. A. C. And one more trouble."
        );
        assert_eq!(news[0].at, Some(TilePos::new(3, 4)));
        for i in 0..100 {
            away.hear(&danger(&i.to_string()));
        }
        assert_eq!(away.troubles.len(), MAX_TROUBLES);

        away.troubles.clear();
        away.before.people += 5;
        away.since = 0;
        while sim.tick() < 2 * TICKS_PER_DAY {
            sim.step();
        }
        let news = away.report(&sim, civ);
        assert!(
            english(&news[0].text).starts_with("While you were away, 2 days passed"),
            "{}",
            news[0].text
        );
        assert!(!news.iter().any(|n| n.kind == NoticeKind::Danger));
    }
}
