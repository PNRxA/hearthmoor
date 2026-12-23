//! What people think. Everything somebody could have on their mind is weighed, dice that only change from day to day pick
//! one, and the wording changes with every day as well, so that nobody says the same thing twice in a row.

use super::*;
use crate::economy::service_bit;
use crate::mods::TempKind as T;

type Fills = Vec<(&'static str, String)>;

/// Something somebody could be thinking about.
struct Idea {
    weight: f32,
    lines: &'static [&'static str],
    with: Fills,
}

struct Head {
    ideas: Vec<Idea>,
}

impl Head {
    fn on(&mut self, cue: Cue, weight: f32) {
        self.about(cue, weight, Vec::new());
    }
    fn about(&mut self, cue: Cue, weight: f32, with: Fills) {
        self.lines(cue.lines(), weight, with);
    }
    fn lines(&mut self, lines: &'static [&'static str], weight: f32, with: Fills) {
        self.ideas.push(Idea { weight, lines, with });
    }
}

fn name(n: impl Into<String>) -> Fills {
    vec![("name", n.into())]
}
fn thing(n: impl Into<String>) -> Fills {
    vec![("thing", n.into())]
}

impl Sim {
    /// What somebody believes: the flock of their town, by lot. When a faith gains, a few more of them change their minds.
    pub(super) fn belief(&self, p: &Person) -> Option<Faith> {
        let town = self.buildings.get(p.home)?.town;
        let flock = self.faiths.flocks.get(&town.0)?;
        let mut lot = mixf(p.id, 4);
        Faith::ALL.iter().copied().find(|f| {
            lot -= flock.shares[f.index()];
            lot < 0.0
        })
    }

    pub(super) fn thought(&self, c: usize, p: &Person) -> String {
        let day = self.day();
        let mut h = Head { ideas: Vec::new() };
        match p.age(day) {
            0..=2 => h.on(Cue::Baby, 1.0),
            3..=11 => self.small_head(c, p, &mut h),
            _ => self.full_head(c, p, &mut h),
        }
        let all: f32 = h.ideas.iter().map(|i| i.weight).sum();
        let mut lot = mixf(p.id, 1000 + day as u32) * all;
        let i = h.ideas.iter().position(|i| {
            lot -= i.weight;
            lot < 0.0
        });
        let Some(idea) = i.or(h.ideas.len().checked_sub(1)).map(|i| &h.ideas[i]) else {
            return String::new();
        };
        let turn = (mix(p.id, 6) as usize).wrapping_add(day as usize) % idea.lines.len();
        let with: Vec<(&str, &str)> = idea.with.iter().map(|w| (w.0, w.1.as_str())).collect();
        fill(idea.lines[turn], &with)
    }

    fn small_head(&self, c: usize, p: &Person, h: &mut Head) {
        h.on(Cue::Child, 10.0);
        if matches!(p.duty, Duty::Work(_)) {
            h.on(Cue::LittleHelper, 9.0);
        }
        if self.civs[c].hungry > 45 {
            h.on(Cue::Hunger, 9.0);
        }
        self.weather_talk(c, h, 1.5);
        self.absent_kin(c, p, h);
    }

    fn weather_talk(&self, c: usize, h: &mut Head, weight: f32) {
        let civ = &self.civs[c];
        let season = match self.season() {
            Season::Spring => Cue::Spring,
            Season::Summer => Cue::Summer,
            Season::Autumn => Cue::Autumn,
            Season::Winter => Cue::Winter,
        };
        h.on(season, weight);
        match self.weather {
            Weather::Rain => h.on(Cue::Rain, weight),
            Weather::Storm => h.on(Cue::Storm, weight * 1.5),
            _ => {}
        }
        if civ.temp(T::Sickness).is_some() {
            h.on(Cue::Sickness, 9.0);
        }
        if civ.temp(T::Festival).is_some() || civ.life.feast.is_some() {
            h.on(Cue::Festival, 10.0);
        }
    }

    /// Those who are away, and those who will not be back.
    fn absent_kin(&self, c: usize, p: &Person, h: &mut Head) {
        let Some(r) = self.folk.realm(c) else { return };
        let day = self.day();
        let squad = |q: &Person| match q.duty {
            Duty::March(u) => r.squads.get(&u).map(|s| s.kind.name().to_lowercase()),
            _ => None,
        };
        if let Some(q) = r.get(p.partner)
            && let Some(kind) = squad(q)
        {
            let with = vec![("name", q.name.text()), ("thing", kind)];
            h.about(Cue::PartnerAway, 9.0, with);
        }
        for q in r.people.iter().filter(|q| q.parents.contains(&p.id)) {
            if let Some(kind) = squad(q) {
                let with = vec![("name", q.name.text()), ("thing", kind)];
                h.about(Cue::ChildAway, 11.0, with);
                break;
            }
        }
        if let Some(t) = p.page(Chapter::LostPartner).filter(|_| p.single()) {
            let fresh = if day - (t.day as i32) < 12 { 14.0 } else { 3.0 };
            h.about(Cue::Widowed, fresh, name(Name(t.with).text()));
        }
        let mourned = [Chapter::LostChild, Chapter::LostParent];
        if let Some(t) = mourned
            .iter()
            .find_map(|m| p.page(*m))
            .filter(|t| day - (t.day as i32) < 10)
        {
            h.about(Cue::LostSomeone, 9.0, name(Name(t.with).text()));
        }
    }

    fn full_head(&self, c: usize, p: &Person, h: &mut Head) {
        let civ = &self.civs[c];
        let Some(r) = self.folk.realm(c) else { return };
        let day = self.day();
        let age = p.age(day);
        let nature = p.nature();
        h.lines(nature.lines(), 7.0, Vec::new());
        self.weather_talk(c, h, 2.5);
        self.absent_kin(c, p, h);

        // Bread and a bed.
        if civ.hungry > 20 {
            h.on(Cue::Hunger, 22.0);
        }
        let home = self.buildings.get(p.home);
        let marching = p.away();
        match home {
            None if !marching => h.on(Cue::Homeless, 24.0),
            Some(b) if !b.is_town() => {
                match b.tier {
                    1 => h.on(Cue::Hut, 2.5),
                    4 => h.on(Cue::Grand, 4.0),
                    _ => {}
                }
                let lacks = |s: Service| b.services & service_bit(s) == 0;
                if lacks(Service::Water) {
                    h.on(Cue::NoWell, 4.0);
                }
                if lacks(Service::Faith) {
                    h.on(Cue::NoShrine, 2.0);
                }
                if b.tier >= 2 && lacks(Service::Leisure) {
                    h.on(Cue::NoTavern, 3.0);
                }
                if b.tier >= 2 && lacks(Service::Health) {
                    h.on(Cue::NoHealer, 2.0);
                }
            }
            _ => {}
        }
        match civ.taxes {
            TaxRate::Harsh => h.on(Cue::HarshTaxes, 14.0),
            TaxRate::High => h.on(Cue::HighTaxes, 8.0),
            TaxRate::None => h.on(Cue::NoTaxes, 4.0),
            _ => {}
        }
        if civ.broke > 30 {
            h.on(Cue::Treasury, 6.0);
        }
        if civ.happiness > 68.0 {
            h.on(Cue::Merry, 7.0);
        }
        if civ.happiness < 32.0 {
            h.on(Cue::Miserable, 11.0);
        }

        // Work.
        match p.duty {
            Duty::Work(id) => {
                if let Some(b) = self.buildings.get(id) {
                    if p.grown(day) {
                        h.lines(job_in(b.kind).lines, 9.0, Vec::new());
                    } else {
                        h.on(Cue::LittleHelper, 9.0);
                    }
                    match b.stall {
                        Some(Stall::Input(g)) if b.workers == 0 => {
                            h.about(Cue::WaitingFor, 10.0, thing(g.name().to_lowercase()));
                        }
                        Some(Stall::Full(g)) => h.about(Cue::StoresFull, 7.0, thing(g.name().to_lowercase())),
                        _ => {}
                    }
                }
            }
            Duty::Free if p.grown(day) && age < ELDERLY => {
                if self.gangs(c).iter().any(|g| g.0 == p.id) {
                    h.lines(BUILDER.lines, 9.0, Vec::new());
                } else {
                    h.lines(JOBLESS.lines, 8.0, Vec::new());
                }
            }
            Duty::Govern => h.lines(GOVERNOR.lines, 24.0, Vec::new()),
            Duty::Errands => h.lines(AGENT.lines, 20.0, Vec::new()),
            Duty::Hero => h.lines(HERO.lines, 24.0, Vec::new()),
            Duty::March(_) => h.lines(MARCHER.lines, 26.0, Vec::new()),
            _ => {}
        }

        // What everybody talks about.
        for (kind, _) in &r.seen.fresh {
            use BuildingKind as B;
            let cue = match kind {
                B::Shrine | B::Temple => Cue::NewHouseOfWorship,
                B::Tavern => Cue::NewTavern,
                B::Well => Cue::NewWell,
                B::Market => Cue::NewMarket,
                B::Library | B::University => Cue::NewSchoolhouse,
                B::Theatre => Cue::NewPlayhouse,
                B::Healer => Cue::NewHealer,
                B::Bathhouse => Cue::NewBaths,
                k if k.is_wonder() => Cue::NewWonder,
                _ => continue,
            };
            let what = if kind.is_wonder() {
                // "The Great Archive" in the middle of a sentence.
                kind.name().replacen("The ", "the ", 1)
            } else {
                kind.name().to_lowercase()
            };
            h.about(cue, if kind.is_wonder() { 16.0 } else { 10.0 }, thing(what));
        }
        if let Some(o) = r.seen.wars.first() {
            let foe = &self.civs[usize::from(*o)].name;
            h.about(Cue::War, 11.0, vec![("realm", foe.clone())]);
            if civ.weariness > 500 {
                h.on(Cue::WarWeary, 9.0);
            }
        } else if r.seen.raided > 0 && self.tick < r.seen.raided + 4 * TICKS_PER_DAY {
            h.on(Cue::Raided, 9.0);
        }
        for z in self.nature_for(CivId(c as u16)).hazards.iter().filter(|z| z.ours) {
            let cue = match z.stage {
                HazardStage::Omen => Cue::WildComing,
                HazardStage::Raging => Cue::WildHere,
                HazardStage::Aftermath => continue,
            };
            h.about(cue, 18.0, thing(z.kind.name().to_lowercase()));
        }
        if let Some(b) = home {
            let town = b.town;
            match civ.life.governors.iter().find(|g| g.town == Some(town)) {
                Some(g) if g.own.as_ref().is_none_or(|o| o.id != p.id) => {
                    h.about(Cue::Governor, 5.0, name(g.name()));
                }
                None if civ.age >= Age::Bronze => {
                    h.about(Cue::NoGovernor, 2.0, vec![("town", self.hall_name(town))]);
                }
                _ => {}
            }
            let kept = self.faiths.kept_in(town);
            match (self.belief(p), kept) {
                (Some(f), Some(k)) if f != k => {
                    let with = vec![("faith", in_text(f)), ("other", in_text(k))];
                    h.about(Cue::OddOneOut, 6.0, with);
                }
                (Some(f), _) => {
                    h.about(Cue::Faithful, 5.0, vec![("faith", in_text(f))]);
                    if self.fervent(c) {
                        h.about(Cue::Fervour, 3.0, vec![("faith", in_text(f))]);
                    }
                }
                (None, Some(_)) => h.on(Cue::Faithless, 3.0),
                _ => {}
            }
        }

        // Their own affairs.
        self.own_affairs(r, p, day, h);
    }

    fn own_affairs(&self, r: &Register, p: &Person, day: i32, h: &mut Head) {
        let age = p.age(day);
        let since = |c: Chapter, days: i32| p.wrote_since(c, day - days);
        if let Some(q) = r.get(p.partner).filter(|q| !q.away()) {
            let cue = if since(Chapter::Married, 5) {
                Cue::Newlywed
            } else {
                Cue::LongMarried
            };
            let weight = if cue == Cue::Newlywed { 14.0 } else { 4.0 };
            h.about(cue, weight, name(q.name.text()));
        }
        let kids: Vec<&Person> = r.people.iter().filter(|q| q.parents.contains(&p.id)).collect();
        if let Some(q) = kids.iter().min_by_key(|q| (q.age(day), q.id)) {
            match q.age(day) {
                0..=1 => h.about(Cue::NewParent, 12.0, name(q.name.text())),
                2..GROWN_UP => h.about(Cue::Parent, 6.0, name(q.name.text())),
                _ if !q.away() => h.about(Cue::ParentOfGrown, 4.0, name(q.name.text())),
                _ => {}
            }
        }
        for b in r.bonds.iter().filter(|b| self.concerns(r, b, p)) {
            let Some(other) = b.heads.iter().filter_map(|x| r.get(*x)).find(|x| x.home != p.home) else {
                continue;
            };
            let with = vec![("family", other.name.family_name().to_string())];
            if b.feud {
                h.about(Cue::Feud, 8.0, with);
            } else {
                h.about(Cue::Friends, 5.0, with);
            }
        }
        if r.is_famous(p.id) && age >= 12 {
            h.on(Cue::Famous, 5.0);
        }
        if r.pins.contains(&p.id) {
            h.on(Cue::Followed, 4.0);
        }
        if since(Chapter::Captured, 6) {
            h.on(Cue::Taken, 14.0);
        }
        if since(Chapter::BurntOut, 6) {
            h.on(Cue::LostHome, 12.0);
        }
        if since(Chapter::MovedUp, 3) || since(Chapter::Moved, 2) {
            h.on(Cue::NewHome, 8.0);
        }
        if since(Chapter::Arrived, 4) {
            h.on(Cue::Newcomer, 9.0);
        }
        if !p.away() && p.page(Chapter::Enlisted).is_some() {
            h.on(Cue::OldSoldier, 4.0);
        }
        if age >= ELDERLY {
            h.on(Cue::Elder, 12.0);
        }
    }

    /// Whether a friendship or feud is that of somebody's family. What the lodgers do is up to them.
    pub(super) fn concerns(&self, r: &Register, b: &Bond, p: &Person) -> bool {
        let family = |x: &Person| p.home > 0 && x.home == p.home && (x.kin_of(p) || x.name.same_family(p.name));
        b.heads.contains(&p.id) || b.heads.iter().any(|x| r.get(*x).is_some_and(family))
    }
}

/// "the Kept Flame", in the middle of a sentence.
fn in_text(f: Faith) -> String {
    f.name().replacen("The ", "the ", 1)
}
