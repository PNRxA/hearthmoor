//! The memory of the world: what happened, how each realm fared, and the eras named after the greatest.

use crate::*;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
const MAX_POINTS: usize = 160;
const MAX_EVENTS: usize = 400;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Annals {
    pub era: u32,
    pub past: Vec<EraView>,
    /// Who did each great deed first, and when.
    pub deeds: [Option<(CivId, u64)>; Deed::COUNT],
    /// What each takes in this era.
    pub goals: [u32; Deed::COUNT],
    /// Ticks between two measurements. Doubles whenever there are too many.
    pub every: u64,
    /// One line for each realm, in order.
    pub lines: Vec<ChronicleLine>,
    pub events: Vec<ChronicleEvent>,
    /// Increments whenever anything is added.
    rev: u32,
}

impl Default for Annals {
    fn default() -> Self {
        Self {
            era: 1,
            past: Vec::new(),
            deeds: Default::default(),
            goals: std::array::from_fn(|i| Deed::ALL[i].def().goal),
            every: 2 * MINUTE,
            lines: Vec::new(),
            events: Vec::new(),
            rev: 0,
        }
    }
}

/// Small news makes room first when the book is full.
fn minor(k: ChronicleKind) -> bool {
    use ChronicleKind::*;
    matches!(k, Governor | Feast | Town | Peace | Agent | People)
}

impl Sim {
    pub(crate) fn chronicle(&mut self, civ: Option<CivId>, kind: ChronicleKind, text: impl Into<String>) {
        let a = &mut self.annals;
        if a.events.len() >= MAX_EVENTS {
            let i = a.events.iter().position(|e| minor(e.kind)).unwrap_or(0);
            a.events.remove(i);
        }
        a.events.push(ChronicleEvent {
            tick: self.tick,
            civ,
            kind,
            text: text.into(),
        });
        a.rev += 1;
    }

    /// Whether the book already says this about two realms, in a kind of news, not long ago.
    pub(crate) fn told_lately(&self, kind: ChronicleKind, names: [&str; 2]) -> bool {
        let since = self.tick.saturating_sub(6 * TICKS_PER_DAY);
        (self.annals.events.iter().rev())
            .take_while(|e| e.tick >= since)
            .any(|e| e.kind == kind && names.iter().all(|n| e.text.contains(n)))
    }

    /// Measures every realm now and then. Point `n` of the world is taken at tick `(n + 1) * every`.
    pub(crate) fn chronicle_step(&mut self) {
        if !self.tick.is_multiple_of(self.annals.every) {
            return;
        }
        let a = &mut self.annals;
        let now = (self.tick / a.every - 1) as usize;
        for c in &self.civs {
            if a.lines.len() <= usize::from(c.id.0) {
                a.lines.push(ChronicleLine {
                    civ: c.id,
                    skip: now as u16,
                    points: Vec::new(),
                });
            }
            if !c.fallen {
                a.lines[usize::from(c.id.0)].points.push((c.score.total(), c.pop));
            }
        }
        if now + 1 >= MAX_POINTS {
            // Keep every second one: those taken at multiples of the new period.
            for l in &mut a.lines {
                let mut n = usize::from(l.skip);
                l.points.retain(|_| {
                    n += 1;
                    n.is_multiple_of(2)
                });
                l.skip /= 2;
            }
            a.every *= 2;
        }
        a.rev += 1;
    }

    /// Changes whenever [`Self::chronicle_for`] may have.
    pub fn chronicle_revision(&self, civ: CivId) -> (u32, usize) {
        let met = self.civs.get(usize::from(civ.0)).map_or(0, |c| c.met.len());
        (self.annals.rev, met)
    }

    /// The story as `civ` knows it: its own and that of the realms it has met. What happened before an era ended is
    /// open to everyone.
    pub fn chronicle_for(&self, civ: CivId) -> ChronicleView {
        let a = &self.annals;
        let open = a.past.last().map_or(0, |e| e.ended);
        let me = self.civs.get(usize::from(civ.0));
        let known = |o: CivId| o == civ || me.is_some_and(|c| c.met.contains(&o.0));
        let public = |k: ChronicleKind| {
            use ChronicleKind::*;
            matches!(k, Age | Wonder | War | Peace | Conquest | Fallen | Deed | Era | Faith)
        };
        let events = (a.events.iter())
            // Whom a town talks about is its own affair, in every era.
            .filter(|e| !matches!(e.kind, ChronicleKind::People | ChronicleKind::Heroes) || e.civ == Some(civ))
            .filter(|e| open > 0 && e.tick <= open || public(e.kind) || e.civ.is_none_or(known))
            .cloned()
            .collect();
        let lines = (a.lines.iter())
            .map(|l| {
                let mut l = l.clone();
                if !known(l.civ) {
                    let keep = (open / a.every).saturating_sub(u64::from(l.skip));
                    l.points.truncate(keep as usize);
                }
                l
            })
            .filter(|l| !l.points.is_empty())
            .collect();
        ChronicleView {
            era: a.era,
            past: a.past.clone(),
            every: a.every as u32,
            lines,
            events,
        }
    }

    /// Closes the book on an era and names it after `winner`. The world goes on, and the great deeds that can be
    /// outdone are open again.
    pub(crate) fn end_era(&mut self, winner: CivId) {
        let w = usize::from(winner.0);
        let name = self.civs[w].name.clone();
        let era = self.annals.era;
        self.civs[w].life.laurels = self.civs[w].life.laurels.saturating_add(1);
        self.civs[w].life.prestige += ERA_PRESTIGE;
        let text = format!(
            "The {} era closes. It will be remembered as the Era of {name}.",
            ordinal(era)
        );
        self.chronicle(Some(winner), ChronicleKind::Era, text);
        let a = &mut self.annals;
        a.past.push(EraView {
            era,
            winner,
            winner_name: name,
            ended: self.tick,
        });
        a.era += 1;
        for d in Deed::ALL.iter().filter(|d| d.def().again > 0) {
            a.deeds[d.index()] = None;
        }
        self.raise_goals();
        let text = "A new era begins. Great deeds that can be outdone are open to all again.";
        self.notice(Audience::All, NoticeKind::Info, text, None);
    }
}

fn ordinal(n: u32) -> String {
    match n {
        1 => "first".into(),
        2 => "second".into(),
        3 => "third".into(),
        n => format!("{n}th"),
    }
}
