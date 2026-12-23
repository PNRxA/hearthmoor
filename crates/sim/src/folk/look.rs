//! What players get to see. Rulers know their own people; of others they see faces and names, and only in places that are
//! in sight.

use super::fame::words;
use super::*;
use hm_words::{known, known_in};

/// Portraits of our own people come after those of strangers: `portrait/folk_<n>` is face `100 + n`.
const FOLK_FACES: u8 = 100;

pub(super) fn face(look: u8, age: u32) -> u8 {
    FOLK_FACES + look % LOOKS.len() as u8 * STAGES as u8 + stage(age) as u8
}

/// A page of a story in words. The wording is the same every time it is read, and no two pages of a kind in one story
/// share theirs as long as there is another.
pub(super) fn page_text(p: &Person, page: usize) -> String {
    let t = &p.tale[page];
    let lines = t.what.lines();
    let before = p.tale[..page].iter().filter(|o| o.what == t.what).count();
    let first = p.tale.iter().find(|o| o.what == t.what).map_or(0, |o| o.day);
    let line = lines[(mix(p.id, first.wrapping_mul(31).wrapping_add(t.what as u32)) as usize + before) % lines.len()];
    let at = t.with as usize;
    use Chapter::*;
    let (key, value) = match t.what {
        FellOut | MadeFriends | MadeUp => ("name", Name(t.with).family_name().to_string()),
        TookWork | HelpsOut => (
            "place",
            BuildingKind::from_index(at).map_or_else(String::new, |k| k.mentioned()),
        ),
        MovedUp => ("place", HOUSE_TIERS[at.clamp(1, HOUSE_TIERS.len()) - 1].inside()),
        Enlisted => (
            "thing",
            UnitKind::from_index(at).map_or_else(String::new, |k| k.inside()),
        ),
        TookToRoad => (
            "thing",
            Calling::from_index(at).map_or_else(String::new, |k| k.inside()),
        ),
        CameBack => ("place", Quest::from_index(at).map_or_else(String::new, |q| q.word())),
        FoundRelic => ("thing", Relic::from_index(at).map_or_else(String::new, |r| r.word())),
        Famed => ("thing", Fame::from_index(at).map_or_else(String::new, |f| f.word())),
        _ => ("name", Name(t.with).text()),
    };
    fill(line, &[(key, &value)])
}

/// One of the names for what somebody does all day, see [`JobDef`].
fn job(title: &str) -> String {
    known_in(texts::JOB, title, &[])
}

impl Sim {
    fn realm_with(&self, id: u32) -> Option<(usize, &Register, &Person)> {
        (self.folk.realms.iter().enumerate()).find_map(|(c, r)| r.get(id).map(|p| (c, r, p)))
    }

    fn passer_by(&self, p: &Person, own: bool) -> PasserBy {
        PasserBy {
            id: PersonId(p.id),
            name: p.name.text(),
            look: p.look,
            age: p.age(self.day()).min(255) as u8,
            work: match p.duty {
                Duty::Work(b) if own => Some(BuildingId(b)),
                _ => None,
            },
            home: (own && p.home > 0).then_some(BuildingId(p.home)),
        }
    }

    /// Who is to be found in each of these places, as far as `civ` may know.
    pub fn folk_places(&self, civ: CivId, ids: &[BuildingId]) -> Vec<PlaceView> {
        if self.living(civ).is_none() {
            return Vec::new();
        }
        let mut ids: Vec<BuildingId> = ids.iter().copied().take(MAX_PLACES).collect();
        ids.sort();
        ids.dedup();
        let mut out: Vec<PlaceView> = Vec::new();
        // One walk through each register, however many places there are.
        let mut asked: BTreeMap<usize, Vec<(BuildingId, bool)>> = BTreeMap::new();
        for id in ids {
            let Some(b) = self.buildings.get(id.0) else { continue };
            let own = b.owner == civ;
            if !own && !self.land.square(b.at, b.size()).any(|p| self.can_see(civ, p)) {
                continue;
            }
            // At a building site one finds those who build it.
            let home = b.done && !b.repairing && (b.kind == BuildingKind::House || b.is_town());
            // What foreigners do for a living is their business.
            if own || home {
                asked.entry(usize::from(b.owner.0)).or_default().push((id, home));
            }
        }
        for (o, places) in asked {
            let Some(r) = self.folk.realm(o) else { continue };
            let own = o == usize::from(civ.0);
            let first = out.len();
            out.extend(places.iter().map(|p| PlaceView {
                place: p.0,
                people: Vec::new(),
            }));
            let gangs = if own { self.gangs(o) } else { Vec::new() };
            for p in &r.people {
                let work = match p.duty {
                    Duty::Work(b) => b,
                    Duty::Free => gangs.iter().find(|g| g.0 == p.id).map_or(0, |g| g.1),
                    _ => 0,
                };
                for (k, (id, home)) in places.iter().enumerate() {
                    if if *home { p.home == id.0 } else { work == id.0 } {
                        out[first + k].people.push(self.passer_by(p, own));
                    }
                }
            }
        }
        out
    }

    /// Everything `civ` may know about somebody, or `None`.
    pub fn person(&self, civ: CivId, id: PersonId) -> Option<PersonView> {
        self.living(civ)?;
        let (c, r, p) = self.realm_with(id.0)?;
        let own = c == usize::from(civ.0);
        if !own {
            let b = self.buildings.get(p.home)?;
            if !self.land.square(b.at, b.size()).any(|t| self.can_see(civ, t)) {
                return None;
            }
        }
        Some(PersonView {
            id,
            civ: CivId(c as u16),
            name: p.name.text(),
            look: p.look,
            age: p.age(self.day()).min(255) as u8,
            detail: own.then(|| Box::new(self.detail(c, r, p))),
        })
    }

    fn detail(&self, c: usize, r: &Register, p: &Person) -> PersonDetail {
        let day = self.day();
        let age = p.age(day);
        let squad = |u: u32| r.squads.get(&u).map_or(String::new(), |s| s.kind.inside());
        let (mut work, mut unit) = (None, None);
        let job = match p.duty {
            Duty::Work(b) => {
                work = Some(BuildingId(b));
                match self.buildings.get(b) {
                    _ if !p.grown(day) => job(HELPER),
                    Some(b) => job_in(b.kind).word(),
                    None => JOBLESS.word(),
                }
            }
            Duty::March(u) => {
                unit = Some(UnitId(u));
                fill(MARCHING, &[("thing", &squad(u))])
            }
            Duty::Govern => GOVERNOR.word(),
            Duty::Errands => AGENT.word(),
            Duty::Hero => p.calling().map_or_else(|| HERO.word(), Calling::word),
            Duty::Free => job(match self.gangs(c).iter().find(|g| g.0 == p.id) {
                Some(g) => {
                    work = Some(BuildingId(g.1));
                    if p.grown(day) { BUILDER.title } else { HELPER }
                }
                None => match age {
                    0..4 => TODDLER,
                    4..GROWN_UP => SCHOOL_AGE,
                    ELDERLY.. => RETIRED,
                    _ => JOBLESS.title,
                },
            }),
        };
        let home = self.buildings.get(p.home).filter(|_| !p.away());
        let address = match home {
            _ if p.away() => known(ON_THE_ROAD, &[]),
            None => known(SLEEPS_ROUGH, &[]),
            Some(b) if b.is_town() => fill(LODGES, &[("town", &self.hall_name(b.id))]),
            Some(b) => {
                let kind = HOUSE_TIERS[usize::from(b.tier).clamp(1, HOUSE_TIERS.len()) - 1].word();
                fill(LIVES_IN, &[("thing", &kind), ("town", &self.hall_name(b.town))])
            }
        };
        let kin = (r.people.iter())
            .filter(|q| q.id != p.id)
            .filter_map(|q| {
                let tie = if q.id == p.partner {
                    Tie::Partner
                } else if p.parents.contains(&q.id) {
                    Tie::Parent
                } else if q.parents.contains(&p.id) {
                    Tie::Child
                } else if q.kin_of(p) {
                    Tie::Sibling
                } else if p.home > 0 && q.home == p.home && home.is_some_and(|b| !b.is_town()) {
                    Tie::Housemate
                } else {
                    return None;
                };
                Some(KinView {
                    id: PersonId(q.id),
                    name: q.name.text(),
                    look: q.look,
                    age: q.age(day).min(255) as u8,
                    tie,
                })
            })
            .collect::<Vec<_>>();
        let mut kin = kin;
        kin.sort_by_key(|k| (k.tie as u8, std::cmp::Reverse(k.age), k.id));
        kin.truncate(24);
        let (fame, helps) = r.titles(p.id);
        PersonDetail {
            nature: p.nature(),
            job,
            work,
            address,
            home: home.map(|b| b.id),
            unit,
            faith: self.belief(p),
            thought: self.thought(c, p),
            kin,
            bonds: (r.bonds.iter())
                .filter(|b| self.concerns(r, b, p))
                .filter_map(|b| self.bond_view(r, b))
                .map(|mut b| {
                    // Their own side first.
                    let ours = |h: PersonId| h.0 == p.id || r.get(h.0).is_some_and(|h| h.home > 0 && h.home == p.home);
                    if !ours(b.heads[0]) {
                        b.heads.swap(0, 1);
                        b.families.swap(0, 1);
                    }
                    b
                })
                .collect(),
            tale: (p.tale.iter().enumerate())
                .map(|(i, t)| PageView {
                    tick: u64::from(t.day) * TICKS_PER_DAY,
                    text: page_text(p, i),
                })
                .collect(),
            fame,
            helps,
            pinned: r.pins.contains(&p.id),
        }
    }

    fn bond_view(&self, r: &Register, b: &Bond) -> Option<BondView> {
        let [x, y] = [r.get(b.heads[0])?, r.get(b.heads[1])?];
        let causes = if b.feud { FEUD_CAUSES } else { FRIEND_CAUSES };
        Some(BondView {
            feud: b.feud,
            families: [x.name.family_name().into(), y.name.family_name().into()],
            heads: b.heads.map(PersonId),
            cause: causes[usize::from(b.cause) % causes.len()].into(),
            since: b.since,
        })
    }

    /// What `civ` knows about people without asking.
    pub fn folk_view(&self, civ: CivId) -> FolkView {
        let c = usize::from(civ.0);
        let Some(r) = self.living(civ).and_then(|c| self.folk.realm(c)) else {
            return FolkView::default();
        };
        let day = self.day();
        let note = |p: &Person| {
            // Passengers are where their ship is.
            let unit = match p.duty {
                Duty::March(u) => (self.units.iter()).find(|x| x.id.0 == u || x.cargo.iter().any(|y| y.id.0 == u)),
                _ => None,
            };
            let (fame, helps) = r.titles(p.id);
            NotableView {
                id: PersonId(p.id),
                name: p.name.text(),
                look: p.look,
                age: p.age(day).min(255) as u8,
                fame,
                helps,
                at: self.buildings.get(p.home).map(|b| b.at),
                unit: unit.map(|u| u.id),
                latest: (p.tale.len().checked_sub(1)).map_or_else(String::new, |t| page_text(p, t)),
                pinned: r.pins.contains(&p.id),
            }
        };
        let mut famous: Vec<u32> = r.famous.iter().map(|f| f.0).collect();
        let mut listed = std::collections::BTreeSet::new();
        famous.retain(|f| listed.insert(*f));
        FolkView {
            notables: famous.iter().filter_map(|f| r.get(*f)).map(note).collect(),
            pins: r.pins.iter().filter_map(|f| r.get(*f)).map(note).collect(),
            stones: self.stones_for(c, r),
            bonds: r.bonds.iter().filter_map(|b| self.bond_view(r, b)).collect(),
            gazettes: r.gazettes.clone(),
            children: r.people.iter().filter(|p| !p.grown(day)).count() as u32,
            elders: r.people.iter().filter(|p| p.age(day) >= ELDERLY).count() as u32,
            couples: r.people.iter().filter(|p| p.partner > p.id).count() as u32,
            away: r.people.iter().filter(|p| p.away()).count() as u32,
        }
    }

    /// Those in view as they are, and the others as they were when we last saw them.
    fn stones_for(&self, c: usize, r: &Register) -> Vec<StoneView> {
        let civ = CivId(c as u16);
        let mut all: Vec<&Stone> = (self.folk.realms.iter().flat_map(|r| &r.stones))
            .filter(|s| self.in_view(c, s.at))
            .collect();
        let out_of_sight = |s: &&Stone| !self.in_view(c, s.at) && !all.iter().any(|o| o.is(s));
        let before: Vec<&Stone> = r.met.iter().filter(out_of_sight).collect();
        all.extend(before);
        all.sort_by_key(|s| (s.id, s.statue));
        (all.into_iter())
            .map(|s| {
                let table = words(s.fame, s.calling, s.fell, s.statue);
                let name = s.name.text();
                StoneView {
                    id: PersonId(s.id),
                    at: s.at,
                    statue: s.statue,
                    look: s.look,
                    title: (s.calling.map(Calling::word))
                        .or(s.fame.map(Fame::word))
                        .unwrap_or_default(),
                    words: fill(table[usize::from(s.words) % table.len()], &[("name", &name)]),
                    name,
                    age: s.age,
                    tick: s.tick,
                    ours: self.tile(s.at).owner == Some(civ),
                }
            })
            .collect()
    }
}

impl Register {
    /// What somebody is known for, and which of those titles do anything for the realm.
    fn titles(&self, id: u32) -> (Vec<Fame>, Vec<Fame>) {
        let of = |n: usize| self.famous.iter().take(n).filter(|f| f.0 == id).map(|f| f.1).collect();
        (of(self.famous.len()), of(FAMOUS_AT_WORK))
    }
}
