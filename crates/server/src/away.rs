//! What happened to a realm while nobody was there to rule it, told in a few lines when somebody returns.

use hm_content::*;
use hm_protocol::*;
use hm_sim::Sim;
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
            let text = format!("Your realm has reached the {}.", now.age.name());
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
            let more = match self.troubles.len() - told.len() {
                0 => String::new(),
                1 => " And one more trouble.".into(),
                n => format!(" And {n} more troubles."),
            };
            let text = format!("Trouble while you were away: {}{more}", told.join(" "));
            news.push(notice(NoticeKind::Danger, text, *place));
        }
        let worse = now.people < self.before.people || now.buildings < self.before.buildings;
        let text = format!(
            "While you were away, {}: {}, {}.",
            passed(gone),
            change("people", self.before.people, now.people),
            change("buildings", self.before.buildings, now.buildings),
        );
        let kind = if worse { NoticeKind::Warning } else { NoticeKind::Good };
        news.push(notice(kind, text, at));
        news
    }
}

fn passed(ticks: u64) -> String {
    match ticks / TICKS_PER_DAY {
        0 => "less than a day passed".into(),
        1 => "a day passed".into(),
        days => format!("{days} days passed"),
    }
}

fn change(what: &str, before: u32, now: u32) -> String {
    if before == now {
        format!("still {now} {what}")
    } else {
        format!("{before} to {now} {what}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hm_sim::{CivSpec, Controller, SimConfig};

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
            news[0].text,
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
            news[0].text.starts_with("While you were away, 2 days passed: "),
            "{}",
            news[0].text
        );
        assert!(!news.iter().any(|n| n.kind == NoticeKind::Danger));
    }
}
