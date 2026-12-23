//! Births, arrivals, weddings and funerals, all within the numbers the economy sets.

use super::places::Map;
use super::*;

/// Children there may be among a hundred people. The rest have to do the work.
const CHILDREN: usize = 27;
/// A mother has at most this many.
const CRADLES: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    Age,
    Hunger,
    Sickness,
    /// In a squad that was lost.
    Fell,
    /// When the town was stormed or a house came down.
    Raid,
    Left,
}

/// Looks that go with a face: 0 for the fairer ones, 1 for the others.
fn shade(look: u8) -> bool {
    LOOKS.get(usize::from(look)).is_some_and(|l| l.figures[0] > 6)
}

impl Desk<'_> {
    fn look_for(&mut self, woman: bool, dark: bool) -> u8 {
        let fit: Vec<u8> = (0..LOOKS.len() as u8)
            .filter(|l| LOOKS[usize::from(*l)].woman == woman && shade(*l) == dark)
            .collect();
        fit[self.rng.below(fit.len())]
    }

    fn person(&mut self, name: Name, look: u8, age: u32) -> Person {
        let id = *self.next;
        *self.next += 1;
        Person {
            id,
            name,
            look,
            born: self.day - age as i32 * DAYS_PER_BIRTHDAY - self.rng.below(DAYS_PER_BIRTHDAY as usize) as i32,
            home: 0,
            duty: Duty::Free,
            partner: 0,
            parents: [0; 2],
            tale: Vec::new(),
        }
    }

    fn given(&mut self, culture: Culture, woman: bool) -> u8 {
        let n = culture.names();
        let list = if woman { n.women } else { n.men };
        // Not a name that is on everybody's lips already, if it can be helped.
        let mut best = 0;
        for _ in 0..3 {
            best = self.rng.below(list.len()) as u8;
            let taken = |p: &Person| p.name.woman() == woman && (p.name.0 >> 8 & 255) as u8 == best;
            if !self.r.people.iter().any(taken) {
                break;
            }
        }
        best
    }

    pub(super) fn stranger(&mut self, culture: Culture, woman: bool, age: u32, page: Chapter) -> Person {
        let family = self.rng.below(culture.names().families.len()) as u8;
        let given = self.given(culture, woman);
        // Most people of a realm share a look, and every road brings others.
        let dark = match culture {
            Culture::Aldermoor | Culture::Frostvale | Culture::Ironhold => 0.25,
            Culture::Rivermark => 0.4,
            Culture::Sunhaven | Culture::Starfall => 0.85,
        };
        let dark = self.rng.chance(dark);
        let look = self.look_for(woman, dark);
        let mut p = self.person(Name::new(culture, woman, given, family), look, age);
        p.write(page, self.day, 0, PAGES);
        p
    }

    /// A family, a couple or somebody alone, at most `room` of them.
    fn household(&mut self, culture: Culture, room: usize, page: Chapter) -> Vec<Person> {
        let woman = self.rng.chance(0.5);
        // Most are young. Some are not, and have been told that it is never too late.
        let age = if self.rng.chance(0.12) {
            54 + self.rng.below(20) as u32
        } else {
            GROWN_UP + 2 + self.rng.below(28) as u32
        };
        let first = self.stranger(culture, woman, age, page);
        let mut all = vec![first];
        if room < 2 || self.rng.chance(0.35) {
            return all;
        }
        let gap = self.rng.below(9) as i32 - 4;
        let other = (age as i32 + gap).max(GROWN_UP as i32 + 2) as u32;
        let mut second = self.stranger(culture, !woman, other, page);
        let family = all[0].name;
        second.name = Name(second.name.0 & !255 | family.0 & 255);
        (second.partner, all[0].partner) = (all[0].id, second.id);
        all.push(second);
        let kids = room.saturating_sub(2).min(self.rng.below(4));
        let oldest = age.min(other).saturating_sub(17);
        let kids = if age.min(other) > 48 { 0 } else { kids };
        for _ in 0..kids {
            let kid = self.rng.below(oldest as usize + 1) as u32;
            if kid >= GROWN_UP + 6 {
                continue;
            }
            let p = self.child_of(&all[0].clone(), &all[1].clone(), kid, page);
            all.push(p);
        }
        all
    }

    fn child_of(&mut self, a: &Person, b: &Person, age: u32, page: Chapter) -> Person {
        let woman = self.rng.chance(0.5);
        // The family name is a place in the list of its own culture, so the given name comes from there as well.
        let culture = a.name.culture();
        let given = self.given(culture, woman);
        let like = if self.rng.chance(0.5) { a.look } else { b.look };
        let look = self.look_for(woman, shade(like));
        let mut p = self.person(Name::new(culture, woman, given, (a.name.0 & 255) as u8), look, age);
        p.parents = [a.id, b.id];
        let (day, with) = (self.day, a.name.0);
        p.write(page, day, with, PAGES);
        p
    }
}

impl Sim {
    /// Makes the register as long as the population, and settles what became of whoever is missing.
    pub(super) fn headcount(&self, c: usize, map: &Map, d: &mut Desk) {
        let civ = &self.civs[c];
        let day = d.day;
        self.homecoming(c, map, d);

        // The oldest go first, wherever they are, and somebody takes their place in the numbers and in the squad. How
        // long a governor stays is settled at court, and heroes leave the road before they are old.
        let old: Vec<u32> = (d.r.people.iter())
            .filter(|p| !matches!(p.duty, Duty::Govern | Duty::Hero) && p.age(day) >= p.span())
            .take(1 + d.r.people.len() / 150)
            .map(|p| p.id)
            .collect();
        for id in old {
            self.bury(c, id, End::Age, d);
        }

        let mut posts: Vec<(u32, UnitKind, usize)> = Vec::new();
        for s in &map.squads {
            let have = d.r.people.iter().filter(|p| p.duty == Duty::March(s.id)).count();
            if have < s.crew {
                posts.push((s.id, s.kind, s.crew - have));
            }
        }
        let going: usize = posts.iter().map(|p| p.2).sum();
        let want = civ.pop as usize + map.drilling + going;
        let mut have = d.r.people.iter().filter(|p| !p.away()).count();
        let fresh = d.r.people.is_empty() && want > 0;

        while have > want {
            let Some((id, end)) = self.next_to_go(c, map, d) else {
                break;
            };
            self.bury(c, id, end, d);
            have -= 1;
        }
        while have < want {
            let n = self.newcomers(c, want - have, fresh, d);
            have += n.max(1);
        }
        for (unit, kind, n) in posts {
            for _ in 0..n {
                self.enlist(unit, kind, d);
            }
        }
    }

    /// What became of those whose squads are no more: some are home again, and for each of the others there is a reason.
    fn homecoming(&self, c: usize, map: &Map, d: &mut Desk) {
        let ended = std::mem::take(&mut d.r.ended);
        let mut crews: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for p in &mut d.r.people {
            if let Duty::March(u) = p.duty
                && map.squad(u).is_none()
            {
                p.duty = Duty::Free;
                crews.entry(u).or_default().push(p.id);
            }
        }
        d.r.squads.retain(|u, _| map.squad(*u).is_some());
        for (u, mut crew) in crews {
            let end = ended.iter().find(|e| e.unit == u);
            let fate = end.map_or(Fate::Dismissed, |e| e.fate);
            let back = end.map_or(crew.len(), |e| crew.len().min(e.back as usize));
            let how = if fate == Fate::Fell { End::Fell } else { End::Left };
            for id in crew.split_off(back) {
                self.bury(c, id, how, d);
            }
            let what = match fate {
                Fate::Fell => Chapter::LimpedHome,
                Fate::Settled => Chapter::Settled,
                Fate::Dismissed => Chapter::CameHome,
            };
            for id in &crew {
                d.write(*id, what, 0);
            }
            if let [id] = crew[..]
                && fate == Fate::Fell
                && d.rng.chance(0.4)
            {
                self.honour(c, id, Fame::LoneSurvivor, "", d);
            }
        }
    }

    /// Who the numbers say is gone, and why.
    fn next_to_go(&self, c: usize, map: &Map, d: &Desk) -> Option<(u32, End)> {
        let civ = &self.civs[c];
        let day = d.day;
        let free = |p: &&Person| !p.away() && !p.in_office();
        // When a town falls or is sacked, it is its own people who are missing.
        let taken = |p: &&Person| p.wrote_since(Chapter::Captured, day - 1);
        if let Some(p) = (d.r.people.iter()).rfind(|p| free(p) && taken(p)) {
            return Some((p.id, End::Raid));
        }
        let bereft = |p: &&Person| d.r.ruined.contains(&p.home);
        if let Some(p) = d.r.people.iter().filter(free).find(bereft) {
            return Some((p.id, End::Raid));
        }
        let oldest = || {
            (d.r.people.iter().filter(free))
                .max_by_key(|p| (p.age(day).saturating_sub(p.span() / 3), p.id))
                .map(|p| p.id)
        };
        // Those with nobody here leave more easily, and the latest to come first.
        let rootless = || {
            (d.r.people.iter().filter(free))
                .filter(|p| p.grown(day))
                .max_by_key(|p| (p.home == 0, p.single() && !d.r.is_famous(p.id), p.id))
                .map(|p| p.id)
        };
        let homes: usize = map.homes.iter().map(|h| h.beds).sum();
        let (id, end) = if civ.hungry > 45 {
            if mixf(self.tick as u32, 5) < 0.5 {
                (oldest(), End::Hunger)
            } else {
                (rootless(), End::Left)
            }
        } else if civ.temp(crate::mods::TempKind::Pillaged).is_some() {
            (rootless(), End::Raid)
        } else if civ.happiness < 15.0 || civ.pop as usize > homes {
            (rootless(), End::Left)
        } else if civ.temp(crate::mods::TempKind::Sickness).is_some() {
            (oldest(), End::Sickness)
        } else {
            (oldest(), End::Age)
        };
        id.or_else(oldest).map(|id| (id, end))
    }

    /// Up to `n` more people, from a cradle or down the road. Returns how many.
    pub(super) fn newcomers(&self, c: usize, n: usize, fresh: bool, d: &mut Desk) -> usize {
        let day = d.day;
        let native = self.civs[c].culture_kind;
        if !fresh && std::mem::take(&mut d.r.basket) > 0 {
            let mut p = d.stranger(native, day % 2 == 0, 0, Chapter::Basket);
            p.born = day;
            let id = p.id;
            d.r.admit(p);
            d.r.tally.born += 1;
            self.honour(c, id, Fame::Foundling, "", d);
            return 1;
        }
        if !fresh && n < 5 && self.birth(d) {
            return 1;
        }
        let culture = if fresh || d.rng.chance(0.85) {
            native
        } else {
            let others: Vec<Culture> = (self.civs.iter().filter(|o| !o.fallen))
                .map(|o| o.culture_kind)
                .collect();
            others[d.rng.below(others.len())]
        };
        let page = if fresh { Chapter::Founder } else { Chapter::Arrived };
        let family = d.household(culture, n, page);
        let came = family.len();
        for p in family {
            d.r.admit(p);
        }
        if !fresh {
            d.r.tally.came += came as u16;
        }
        came
    }

    fn birth(&self, d: &mut Desk) -> bool {
        let day = d.day;
        let all = d.r.people.len();
        let children = d.r.people.iter().filter(|p| !p.grown(day)).count();
        if children * 100 >= all * CHILDREN {
            return false;
        }
        let mothers: Vec<usize> = (0..all)
            .filter(|i| {
                let p = &d.r.people[*i];
                p.name.woman()
                    && !p.single()
                    && !p.away()
                    && (18..43).contains(&p.age(day))
                    && !p.wrote_since(Chapter::HadChild, day - 3)
                    && d.r
                        .get(p.partner)
                        .is_some_and(|q| !q.away() && q.name.woman() != p.name.woman())
            })
            .collect();
        if mothers.is_empty() {
            return false;
        }
        let i = mothers[d.rng.below(mothers.len())];
        let mother = d.r.people[i].clone();
        let siblings = d.r.people.iter().filter(|p| p.parents.contains(&mother.id)).count();
        let Some(father) = d.r.get(mother.partner).cloned().filter(|_| siblings < CRADLES) else {
            return false;
        };
        let mut child = d.child_of(&mother, &father, 0, Chapter::Born);
        child.born = day;
        child.home = mother.home;
        let name = child.name.0;
        d.r.admit(child);
        d.r.tally.born += 1;
        for parent in [mother.id, father.id] {
            d.write(parent, Chapter::HadChild, name);
        }
        true
    }

    fn enlist(&self, unit: u32, kind: UnitKind, d: &mut Desk) {
        let day = d.day;
        let military = kind.is_military();
        let sitters = |p: &Person| {
            // Somebody has to stay with the children.
            !p.single() && d.r.people.iter().any(|k| !k.grown(day) && k.parents.contains(&p.id))
        };
        let best = (d.r.people.iter())
            .filter(|p| !p.away() && !p.in_office())
            .min_by_key(|p| {
                let age = p.age(day);
                let fit = match age {
                    16..46 => 0,
                    46..60 => 1,
                    60.. => 3,
                    _ => 4,
                };
                let veteran = military && p.page(Chapter::Enlisted).is_some();
                let busy = matches!(p.duty, Duty::Work(_));
                (fit, busy && !veteran, sitters(p), !veteran, mix(p.id, unit))
            })
            .map(|p| p.id);
        let Some(id) = best else { return };
        if let Some(p) = d.r.get_mut(id) {
            p.duty = Duty::March(unit);
            p.home = 0;
        }
        d.write(id, Chapter::Enlisted, kind.index() as u32);
    }

    /// Takes somebody out of the register, and tells everyone it concerns.
    pub(super) fn bury(&self, c: usize, id: u32, end: End, d: &mut Desk) {
        let day = d.day;
        let Some(p) = d.r.get(id).cloned() else { return };
        let (name, age) = (p.name.text(), p.age(day));
        let left = end == End::Left;
        if !left {
            d.r.tally.died += 1;
            let mut told: Vec<(u32, Chapter)> = Vec::new();
            for q in &d.r.people {
                if q.partner == id {
                    told.push((q.id, Chapter::LostPartner));
                } else if q.parents.contains(&id) {
                    told.push((q.id, Chapter::LostParent));
                } else if p.parents.contains(&q.id) {
                    told.push((q.id, Chapter::LostChild));
                }
            }
            for (who, what) in told {
                d.write(who, what, p.name.0);
            }
        }
        if d.r.pins.contains(&id) {
            let table = match end {
                End::Left => PIN_LEFT,
                End::Fell | End::Raid => PIN_FELL,
                _ => PIN_DIED,
            };
            let k = d.r.turn(200 + end as u8, table.len(), mix(id, 77));
            let n = age.to_string();
            let text = fill(table[k], &[("name", &name), ("n", &n)]);
            // Bad enough to be told about after an absence, too.
            let kind = if left { NoticeKind::Warning } else { NoticeKind::Danger };
            d.out.push((kind, text, self.capital(CivId(c as u16))));
        }
        let fame: Vec<Fame> = d.r.famous.iter().filter(|f| f.0 == id).map(|f| f.1).collect();
        if !left && (!fame.is_empty() || d.r.pins.contains(&id) || p.calling().is_some()) {
            self.lay_to_rest(c, &p, fame.first().copied(), end == End::Fell || end == End::Raid, d);
        }
        d.r.pins.retain(|x| *x != id);
        d.r.famous.retain(|f| f.0 != id);
        d.r.bonds.retain(|b| !b.heads.contains(&id));
        if let Some(q) = d.r.get_mut(p.partner) {
            q.partner = 0;
        }
        if let Some(i) = d.r.index(id) {
            d.r.people.remove(i);
        }
    }

    /// A wedding now and then.
    pub(super) fn matchmake(&self, d: &mut Desk) {
        let (day, all) = (d.day, d.r.people.len());
        // A few weddings a season in a village, one every few days in a city.
        if all < 6 || !d.rng.chance((0.03 + all as f32 / 700.0).min(0.6)) {
            return;
        }
        let ready =
            |p: &Person| p.single() && p.age(day) >= GROWN_UP + 2 && !p.wrote_since(Chapter::LostPartner, day - 9);
        let a = d.rng.below(all);
        if !ready(&d.r.people[a]) {
            return;
        }
        let same = d.rng.chance(0.06);
        for _ in 0..14 {
            let b = d.rng.below(all);
            let (p, q) = (&d.r.people[a], &d.r.people[b]);
            let near = p.age(day).abs_diff(q.age(day)) <= 9 && !(p.away() && q.away());
            let fits = a != b && ready(q) && near && !p.kin_of(q) && (p.name.woman() == q.name.woman()) == same;
            if fits {
                let (a, b) = (p.id, q.id);
                self.marry(a, b, d);
                return;
            }
        }
    }

    pub(super) fn marry(&self, a: u32, b: u32, d: &mut Desk) {
        let (Some(p), Some(q)) = (d.r.get(a).cloned(), d.r.get(b).cloned()) else {
            return;
        };
        if !p.single() || !q.single() {
            return;
        }
        // One takes the name of the other, if both come from the same list; otherwise each keeps their own.
        let (keeps, takes) = if d.rng.chance(0.5) { (&p, &q) } else { (&q, &p) };
        let same = keeps.name.culture() == takes.name.culture();
        let new = Name(takes.name.0 & !255 | keeps.name.0 & 255);
        let taker = takes.id;
        for (me, them) in [(&p, &q), (&q, &p)] {
            if let Some(x) = d.r.get_mut(me.id) {
                x.partner = them.id;
            }
            d.write(me.id, Chapter::Married, them.name.0);
        }
        if let Some(x) = d.r.get_mut(taker).filter(|_| same) {
            x.name = new;
        }
        d.r.tally.wed += 1;
        let known = |id| d.r.is_famous(id) || d.r.pins.contains(&id);
        if known(a) || known(b) || d.r.news.iter().filter(|n| n.what == News::Wedding).count() < 2 {
            let (x, y) = (p.name.text(), q.name.text());
            d.news(News::Wedding, &x, &y, "", "", 0);
        }
    }
}
