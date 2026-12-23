//! The life of a realm beyond bread and bricks: its governors, what its towns make of themselves, its memories and
//! its prestige. One field of [`Civ`] holds all of it; the rules are in `governors`, `towns`, `stories` and `deeds`.

use crate::governors::Governor;
use crate::mods::Mods;
use crate::towns::TownLife;
use crate::*;
use hm_words::say;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Life {
    pub governors: Vec<Governor>,
    /// Those who offer their service, and until when.
    pub candidates: Vec<Governor>,
    pub candidates_until: u64,
    pub next_candidates: u64,
    pub next_gossip: u64,
    /// By the id of the town hall.
    pub towns: BTreeMap<u32, TownLife>,
    /// What governors, focus and projects do to the output of each town.
    pub local: Vec<(BuildingId, Mods)>,
    /// How governors, towns and beliefs make people feel: happiness, then health.
    pub moods: [[f32; 2]; 3],

    /// How each dilemma was answered the last time, by its index.
    pub answers: BTreeMap<u8, u8>,
    /// Dilemmas still to come of earlier answers, and when.
    pub sequels: Vec<(Dilemma, u64)>,
    /// The latest dilemmas, oldest first.
    pub recent: Vec<Dilemma>,
    /// When a dilemma was last raised or answered.
    pub last_story: u64,
    /// Who the open dilemma is about.
    pub about: About,
    /// The last year in which a festival was offered.
    pub feast_year: u32,
    /// The festival the streets are decorated for, and until when.
    pub feast: Option<(Dilemma, u64)>,

    pub prestige: u32,
    /// Finished chapters of the saga.
    pub saga: u8,
    pub saga_progress: u32,
    pub deeds: [u32; Deed::COUNT],
    /// Gold earned by caravans calling on other realms.
    pub foreign_gold: f32,
    /// That, and the camps destroyed, when the present era began.
    pub trade_before: u32,
    pub camps_before: u32,
    /// Places along the edge of the map they have been to.
    pub rim: Vec<bool>,
    /// Has owned the great observatory at some time.
    pub saw_all: bool,
    pub laurels: u8,
    /// Legendary beasts it has settled with.
    pub legends: u8,

    /// How the realm treats other beliefs than its own, and when that may change.
    pub stance: FaithStance,
    pub stance_until: u64,
    pub cloak: crate::agents::Cloak,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct About {
    pub realm: Option<CivId>,
    pub governors: Vec<u32>,
    /// By their place in the register of people.
    pub people: Vec<u32>,
}

impl Civ {
    /// What a town adds to the output of a building that belongs to it.
    pub fn local_mods(&self, town: BuildingId) -> Mods {
        (self.life.local.iter())
            .find(|l| l.0 == town)
            .map_or_else(Mods::default, |l| l.1)
    }
}

impl Sim {
    /// Once a second for every living realm.
    pub(crate) fn life_step(&mut self, c: usize) {
        self.towns_step(c);
        self.governors_step(c);
        self.legacy_step(c);
        self.agents_step(c);
        let now = self.tick;
        let life = &mut self.civs[c].life;
        if life.feast.is_some_and(|f| f.1 <= now) {
            life.feast = None;
        }
        // People move between towns, and with them the weight of what each town does for them.
        if (now / ECON_TICKS + c as u64).is_multiple_of(10) {
            self.civs[c].mods_dirty = true;
        }
    }

    /// Adds everything that governors and towns do. Output counts in the town itself; the rest is felt by the people
    /// who live there, and so counts for the realm by their share of it.
    pub(crate) fn life_mods(&mut self, c: usize, m: &mut Mods) {
        let civ = CivId(c as u16);
        let mut halls: Vec<(BuildingId, u32)> = (self.buildings.iter())
            .filter(|b| b.owner == civ && b.is_town() && b.done)
            .map(|b| (b.id, 0))
            .collect();
        for b in self.buildings.iter().filter(|b| b.owner == civ && b.residents > 0) {
            if let Some(h) = halls.iter_mut().find(|h| h.0 == b.town) {
                h.1 += b.residents;
            }
        }
        let people: u32 = halls.iter().map(|h| h.1).sum();
        let sees_all = self.civs[c].all_seeing;
        let harmony = self.faith_mood(c);
        let life = &mut self.civs[c].life;
        life.saw_all |= sees_all;
        life.local.clear();
        life.moods = [[0.0; 2]; 3];
        for &(id, lives) in &halls {
            let share = match people {
                0 => 1.0 / halls.len() as f32,
                n => lives as f32 / n as f32,
            };
            let mut local = Mods::default();
            let mut apply = |e: Effect, mood: &mut [f32; 2]| {
                if e.is_local() {
                    local.add(e);
                    return;
                }
                let e = e.scaled(share);
                match e {
                    Effect::Happiness(v) => mood[0] += v,
                    Effect::Health(v) => mood[1] += v,
                    _ => {}
                }
                m.add(e);
            };
            if let Some(g) = life.governors.iter().find(|g| g.town == Some(id)) {
                for e in governor_effects(g.character, g.level) {
                    apply(e, &mut life.moods[0]);
                }
            }
            if let Some(t) = life.towns.get_mut(&id.0) {
                t.share = share;
                let focus = t.focus.into_iter().flat_map(|f| f.effects(t.rank));
                let works = t.done.iter().flat_map(|p| p.def().effects.iter().copied());
                for e in focus.chain(works) {
                    apply(e, &mut life.moods[1]);
                }
            }
            for e in self.faiths.effects_in(id) {
                apply(e, &mut life.moods[2]);
            }
            life.local.push((id, local));
        }
        for e in self.folk.effects(c) {
            match e {
                Effect::Happiness(v) => life.moods[1][0] += v,
                Effect::Health(v) => life.moods[1][1] += v,
                _ => {}
            }
            m.add(e);
        }
        life.moods[2][0] += harmony;
        m.add(Effect::Happiness(harmony));
    }

    pub(crate) fn life_view(&self, c: usize) -> LifeView {
        let life = &self.civs[c].life;
        let left = |until: u64| until.saturating_sub(self.tick).min(u64::from(u32::MAX)) as u32;
        let candidates = life.candidates.iter().enumerate();
        LifeView {
            governors: life.governors.iter().map(|g| g.view(self.tick)).collect(),
            candidates: candidates
                .map(|(i, g)| GovernorView {
                    id: i as u32,
                    ..g.view(self.tick)
                })
                .collect(),
            candidates_ticks: if life.candidates.is_empty() {
                0
            } else {
                left(life.candidates_until)
            },
            seats: self.chairs(c) as u8,
            fee: self.governor_fee(c) as u32,
            towns: self.town_views(c),
            saga: life.saga,
            saga_progress: life.saga_progress,
            deeds: self.deed_views(c),
            about: self.about_text(c),
        }
    }

    pub(crate) fn hall_name(&self, id: BuildingId) -> String {
        let name = self.buildings.get(id.0).and_then(|b| b.name.clone());
        // translators: stands where the name of a town would
        name.unwrap_or_else(|| say!("the town"))
    }
}
