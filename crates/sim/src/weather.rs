use crate::*;
use hm_words::{known, mark, say};

impl Sim {
    pub(crate) fn weather_step(&mut self) {
        if self.tick.is_multiple_of(TICKS_PER_SEASON) {
            let (text, kind) = match self.season() {
                Season::Spring => (mark!("Spring is here. The fields wake up."), NoticeKind::Info),
                Season::Summer => (mark!("Summer arrives, long and bright."), NoticeKind::Info),
                Season::Autumn => (
                    mark!("Autumn begins. Farms give their best harvest now."),
                    NoticeKind::Good,
                ),
                Season::Winter => (
                    mark!("Winter settles in. Farms slow to a crawl, so mind the food stores."),
                    NoticeKind::Warning,
                ),
            };
            let (text, kind) = match self.endless_winter() {
                true => (self.late_spring(), NoticeKind::Info),
                false => (text, kind),
            };
            self.notice(Audience::All, kind, known(text, &[]), None);
            self.weather_until = self.tick;
        }
        if self.tick < self.weather_until {
            return;
        }
        self.weather_until = self.tick + (self.rng.range(0.25, 0.7) * TICKS_PER_DAY as f32) as u64;
        // Chances in the order of `Weather::ALL`: clear, cloudy, rain, storm, snow, fog.
        let odds: [f32; Weather::COUNT] = match self.season() {
            Season::Spring => [0.35, 0.22, 0.28, 0.05, 0.0, 0.10],
            Season::Summer => [0.62, 0.18, 0.08, 0.10, 0.0, 0.02],
            Season::Autumn => [0.28, 0.27, 0.22, 0.08, 0.0, 0.15],
            Season::Winter => [0.25, 0.25, 0.0, 0.02, 0.40, 0.08],
        };
        let mut roll = self.rng.f32();
        self.weather = Weather::Clear;
        for (w, p) in Weather::ALL.iter().zip(odds) {
            if roll < p {
                self.weather = *w;
                break;
            }
            roll -= p;
        }
        if self.weather == Weather::Storm {
            self.lightning();
        }
    }

    /// What the calendar says while the snow says otherwise.
    fn late_spring(&self) -> &'static str {
        match self.tick / TICKS_PER_SEASON % 4 {
            0 => mark!("By the calendar it is spring. The calendar is under the snow."),
            1 => mark!("Midsummer's Eve. The bonfire has been moved indoors and is now called a stove."),
            2 => mark!("Harvest home. The harvest was one parsnip, and it was carried in with honours."),
            _ => mark!("Winter begins. Several people laughed, then stopped."),
        }
    }

    /// A storm may set one unlucky building alight somewhere in the world.
    fn lightning(&mut self) {
        let i = self.rng.below(self.buildings.len());
        let Some(b) = self.buildings[..].get(i) else { return };
        let spared = !b.done
            || b.is_town()
            || b.kind.is_wonder()
            || matches!(b.kind, BuildingKind::Wall | BuildingKind::Gate | BuildingKind::Well);
        let (id, owner) = (b.id, b.owner);
        let sheltered = self.civs[usize::from(owner.0)].protected_until > self.tick;
        if spared || sheltered {
            return;
        }
        self.ignite(id, 25, mark!("Lightning has set a building on fire"));
    }

    /// Sets a building on fire for some seconds.
    pub(crate) fn ignite(&mut self, id: BuildingId, secs: u16, why: &str) {
        let Some(b) = self.buildings.get_mut(id.0) else { return };
        b.burning = b.burning.max(secs);
        let (owner, at, kind) = (b.owner, b.at, b.kind);
        self.nag(
            owner,
            Nag::Fire,
            30,
            NoticeKind::Warning,
            say!(
                "{why}: {building}. Repairing it puts out the flames.",
                why = known(why, &[]),
                building = kind.word()
            ),
            Some(at),
        );
    }

    /// Multiplier on what a workplace makes today.
    pub(crate) fn weather_output(&self, kind: BuildingKind) -> f32 {
        use BuildingKind::*;
        match (self.weather, kind) {
            (Weather::Rain, Farm | Pasture) => 1.12,
            (Weather::Storm, Farm | Pasture) => 0.9,
            (Weather::Storm, Fishery | Dock) => 0.6,
            (Weather::Snow, Farm | Pasture | Forager) => 0.9,
            (Weather::Fog, Fishery) => 0.85,
            _ => 1.0,
        }
    }
    pub(crate) fn weather_speed(&self) -> f32 {
        match self.weather {
            Weather::Storm => 0.88,
            Weather::Snow => 0.85,
            _ => 1.0,
        }
    }
    pub(crate) fn weather_vision(&self) -> f32 {
        match self.weather {
            Weather::Fog => 0.7,
            Weather::Storm => 0.85,
            _ => 1.0,
        }
    }
}
