use crate::*;
use hm_words::say;

/// Ticks between updates of one realm's vision.
const EVERY: u64 = 5;

fn building_sight(b: &Building) -> f32 {
    if !b.done {
        return 3.0;
    }
    match b.kind {
        BuildingKind::TownCenter => 13.0,
        BuildingKind::Watchtower => 13.0,
        BuildingKind::Wall | BuildingKind::Gate => 3.0,
        _ => 6.0,
    }
}

impl Sim {
    pub(crate) fn vision_step(&mut self) {
        for c in 0..self.civs.len() {
            if !self.civs[c].fallen && (self.tick + c as u64).is_multiple_of(EVERY) {
                self.look(c);
                if (self.tick + c as u64).is_multiple_of(EVERY * 4) {
                    self.meet(c);
                }
            }
        }
    }

    /// Recomputes what realm `c` sees right now.
    pub(crate) fn look(&mut self, c: usize) {
        let me = CivId(c as u16);
        let mut sight = std::mem::take(&mut self.civs[c].sight);
        let floor = if self.civs[c].all_seeing {
            Sight::Explored
        } else {
            Sight::Unknown
        };
        for s in &mut sight {
            *s = (*s).faded(floor);
        }
        let friends: Vec<bool> = (0..self.civs.len())
            .map(|o| o == c || !self.civs[o].fallen && self.relation(me, CivId(o as u16)) == Relation::Allied)
            .collect();
        let fog = self.weather_vision();
        for b in self.buildings.iter().filter(|b| friends[usize::from(b.owner.0)]) {
            let r = building_sight(b) + self.civs[usize::from(b.owner.0)].mods.vision;
            self.stamp(&mut sight, b.center(), r);
        }
        for u in self.units.iter() {
            if let Some(o) = u.owner.filter(|o| friends[usize::from(o.0)]) {
                let r = (u.def().vision + self.civs[usize::from(o.0)].mods.vision) * fog;
                self.stamp(&mut sight, u.pos, r);
            }
        }
        for (at, r) in self.party_eyes(c) {
            self.stamp(&mut sight, at, r * fog);
        }
        for (at, r) in self.watched(c) {
            self.stamp(&mut sight, at, r);
        }
        self.civs[c].sight = sight;
    }

    fn stamp(&self, sight: &mut [Sight], at: Pos, r: f32) {
        let (w, h) = (i32::from(self.land.w), i32::from(self.land.h));
        let y0 = ((at.y - r).floor() as i32).max(0);
        let y1 = ((at.y + r).ceil() as i32).min(h - 1);
        for y in y0..=y1 {
            let dy = y as f32 + 0.5 - at.y;
            let half = r * r - dy * dy;
            if half < 0.0 {
                continue;
            }
            let half = half.sqrt();
            let x0 = ((at.x - half - 0.5).ceil() as i32).max(0);
            let x1 = ((at.x + half - 0.5).floor() as i32).min(w - 1);
            if x0 <= x1 {
                sight[(y * w + x0) as usize..=(y * w + x1) as usize].fill(Sight::Visible);
            }
        }
    }

    /// Marks land as explored without anyone standing there.
    pub(crate) fn reveal(&mut self, c: usize, at: Pos, r: f32) {
        let mut sight = std::mem::take(&mut self.civs[c].sight);
        let seen: Vec<TilePos> = self.land.disc(at, r).collect();
        for p in seen {
            let s = &mut sight[self.land.idx(p)];
            if *s == Sight::Unknown {
                *s = Sight::Explored;
            }
        }
        self.civs[c].sight = sight;
    }

    /// Realms meet when one first lays eyes on the other.
    fn meet(&mut self, c: usize) {
        let me = CivId(c as u16);
        let strangers = |o: CivId| o != me && !self.civs[c].met.contains(&o.0) && !self.civs[usize::from(o.0)].fallen;
        let seen = |p: TilePos| self.land.has(p) && self.civs[c].sight[self.land.idx(p)] == Sight::Visible;
        let mut found: Vec<CivId> = Vec::new();
        for b in self.buildings.iter() {
            if strangers(b.owner) && seen(b.center().tile()) {
                found.push(b.owner);
            }
        }
        for u in self.units.iter() {
            if let Some(o) = u.owner
                && strangers(o)
                && seen(u.pos.tile())
            {
                found.push(o);
            }
        }
        found.sort();
        found.dedup();
        for o in found {
            self.introduce(me, o);
        }
    }

    pub(crate) fn introduce(&mut self, a: CivId, b: CivId) {
        for (x, y) in [(a, b), (b, a)] {
            if self.civs[usize::from(x.0)].met.insert(y.0) {
                let (name, at) = (self.civs[usize::from(y.0)].name.clone(), self.capital(y));
                let text = say!("You have met {name}. Send a gift, or keep an eye on them.", name);
                self.tell(x, NoticeKind::Info, text, at);
            }
        }
    }

    /// Row-major. Allies share vision. Empty for unknown civs.
    pub fn sight(&self, civ: CivId) -> &[Sight] {
        self.civs.get(usize::from(civ.0)).map_or(&[], |c| &c.sight)
    }
    pub fn can_see(&self, civ: CivId, p: TilePos) -> bool {
        self.land.has(p) && self.sight(civ).get(self.land.idx(p)) == Some(&Sight::Visible)
    }
    pub(crate) fn explored(&self, c: usize, p: TilePos) -> bool {
        self.land.has(p) && self.civs[c].sight[self.land.idx(p)] != Sight::Unknown
    }
}

trait Fade {
    fn faded(self, floor: Sight) -> Sight;
}
impl Fade for Sight {
    /// What is left of a tile's visibility before anyone looks again.
    #[inline]
    fn faded(self, floor: Sight) -> Sight {
        if self == Sight::Unknown { floor } else { Sight::Explored }
    }
}
