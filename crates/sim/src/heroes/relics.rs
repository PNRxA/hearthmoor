//! Where each relic is. There is one of each, and it is always somewhere.

use super::*;

/// Relics one building can show.
fn places(kind: BuildingKind) -> usize {
    use BuildingKind as B;
    match kind {
        B::TownCenter => 2,
        B::Library | B::University | B::Temple | B::Theatre | B::Shrine | B::Monument => 1,
        k if k.is_wonder() => 1,
        _ => 0,
    }
}

impl Sim {
    /// Of those on display, the ones that do something for the realm: the first few in the order of the table.
    pub(super) fn relics_at_work(&self, c: usize) -> impl Iterator<Item = Relic> + '_ {
        let me = CivId(c as u16);
        (Relic::ALL.iter().zip(&self.heroes.relics))
            .filter(move |(_, l)| matches!(l, Lies::Shown(o, _) if *o == me))
            .map(|(r, _)| *r)
            .take(SHELF_AT_WORK)
    }

    pub(super) fn has_shelf(&self, b: &Building) -> bool {
        let shown = || {
            (self.heroes.relics.iter())
                .filter(|l| matches!(l, Lies::Shown(_, at) if *at == b.id))
                .count()
        };
        b.done && places(b.kind) > 0 && shown() < places(b.kind)
    }

    /// Relics follow the building they are in: to whoever takes it, or into the store room if it was taken down.
    pub(super) fn relics_step(&mut self) {
        for k in 0..self.heroes.relics.len() {
            let Lies::Shown(civ, at) = self.heroes.relics[k] else {
                continue;
            };
            let owner = self.buildings.get(at.0).map(|b| b.owner);
            if owner == Some(civ) {
                continue;
            }
            let c = usize::from(civ.0);
            self.civs[c].mods_dirty = true;
            let thing = Relic::ALL[k].word();
            let Some(new) = owner else {
                self.heroes.relics[k] = Lies::Stored(civ);
                continue;
            };
            self.heroes.relics[k] = Lies::Shown(new, at);
            let n = usize::from(new.0);
            self.civs[n].mods_dirty = true;
            let realm = self.civs[n].name.clone();
            let lost = fill(RELIC_TAKEN, &[("realm", &realm), ("thing", &thing)]);
            self.tell(civ, NoticeKind::Warning, lost.clone(), None);
            self.hero_entry(c, lost);
            self.tell(new, NoticeKind::Good, fill(RELIC_WON, &[("thing", &thing)]), None);
        }
    }

    /// A building came down by force. What was on display in it is lost, and will turn up again somewhere.
    pub(crate) fn shelf_lost(&mut self, owner: CivId, id: BuildingId) {
        for k in 0..self.heroes.relics.len() {
            if self.heroes.relics[k] == Lies::Shown(owner, id) {
                self.heroes.relics[k] = Lies::Hidden;
                let text = fill(RELIC_LOST, &[("thing", &Relic::ALL[k].word())]);
                self.tell(owner, NoticeKind::Warning, text, None);
                self.civs[usize::from(owner.0)].mods_dirty = true;
            }
        }
    }

    /// Whether a relic is ours and free to be moved about.
    pub(crate) fn relic_at_hand(&self, civ: CivId, r: Relic) -> Result<(), Er> {
        match self.heroes.relics.get(r.index()) {
            Some(Lies::Stored(c) | Lies::Shown(c, _)) if *c == civ => Ok(()),
            Some(Lies::Carried(c, h)) if *c == civ => self.at_home(usize::from(c.0), PersonId(*h)).map(|_| ()),
            _ => Err(Er::NotYours),
        }
    }

    fn put(&mut self, civ: CivId, r: Relic, to: Lies) {
        self.heroes.relics[r.index()] = to;
        self.civs[usize::from(civ.0)].mods_dirty = true;
        self.refresh_leads();
    }

    pub(crate) fn carry_relic(&mut self, civ: CivId, r: Relic, hero: Option<PersonId>) -> Result<(), Er> {
        self.relic_at_hand(civ, r)?;
        let Some(h) = hero else {
            self.put(civ, r, Lies::Stored(civ));
            return Ok(());
        };
        let c = usize::from(civ.0);
        self.at_home(c, h)?;
        // Whatever was in that place goes back into the store room.
        if let Some(old) = self.heroes.gear(h.0)[r.def().slot.index()] {
            self.put(civ, old, Lies::Stored(civ));
        }
        self.put(civ, r, Lies::Carried(civ, h.0));
        Ok(())
    }

    pub(crate) fn show_relic(&mut self, civ: CivId, r: Relic, at: BuildingId) -> Result<(), Er> {
        self.relic_at_hand(civ, r)?;
        let b = self.buildings.get(at.0).ok_or(Er::Gone)?;
        if b.owner != civ {
            return Err(Er::NotYours);
        }
        if self.heroes.relics[r.index()] == Lies::Shown(civ, at) {
            return Ok(());
        }
        if !self.has_shelf(b) {
            return Err(Er::ShelfFull);
        }
        self.put(civ, r, Lies::Shown(civ, at));
        Ok(())
    }

    /// Hands a relic to another realm. The caller has checked that it may.
    pub(crate) fn hand_relic(&mut self, from: CivId, to: CivId, r: Relic) {
        self.put(from, r, Lies::Stored(to));
    }

    pub(crate) fn give_relic(&mut self, civ: CivId, r: Relic, to: CivId) -> Result<(), Er> {
        self.relic_at_hand(civ, r)?;
        self.neighbour(civ, to)?;
        if self.relation(civ, to) == Relation::War {
            return Err(Er::NotNow);
        }
        self.hand_relic(civ, to, r);
        self.shift_opinion(to, civ, 15.0);
        self.owe_favour(to, civ);
        let realm = self.civs[usize::from(civ.0)].name.clone();
        let text = fill(RELIC_GIFT, &[("realm", &realm), ("thing", &r.word())]);
        self.tell(to, NoticeKind::Good, text, None);
        Ok(())
    }

    /// One that nobody has, at random. The ember is never lying about.
    pub(super) fn find_relic(&mut self) -> Option<Relic> {
        let free: Vec<Relic> = (Relic::ALL.iter().zip(&self.heroes.relics))
            .filter(|(r, l)| **l == Lies::Hidden && r.hidden())
            .map(|(r, _)| *r)
            .collect();
        (!free.is_empty()).then(|| free[self.heroes.rng.below(free.len())])
    }
}
