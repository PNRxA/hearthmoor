//! Who lives where, who works where, and who has marched off. The economy has settled how many; this settles who.

use super::*;

pub(super) struct Home {
    pub id: u32,
    pub at: Pos,
    pub tier: u8,
    pub hall: bool,
    /// How many live here.
    pub beds: usize,
}

pub(super) struct Shop {
    pub id: u32,
    pub kind: BuildingKind,
    pub at: Pos,
    /// How many are at work. While a workplace stands still for want of something, its people wait with it.
    pub crew: usize,
    pub waits: bool,
}

pub(super) struct March {
    pub id: u32,
    pub kind: UnitKind,
    pub crew: usize,
    pub hp: f32,
}

/// The world as the register of one realm needs it. Homes, shops and squads are sorted by id.
pub(super) struct Map {
    pub homes: Vec<Home>,
    pub shops: Vec<Shop>,
    pub squads: Vec<March>,
    /// Citizens who are training and in no squad yet.
    pub drilling: usize,
}

impl Map {
    pub fn home(&self, id: u32) -> Option<usize> {
        self.homes.binary_search_by_key(&id, |h| h.id).ok()
    }
    pub fn shop(&self, id: u32) -> Option<usize> {
        self.shops.binary_search_by_key(&id, |s| s.id).ok()
    }
    pub fn squad(&self, id: u32) -> Option<usize> {
        self.squads.binary_search_by_key(&id, |s| s.id).ok()
    }
}

/// Who had better move out first when a home gets smaller: lone adults, then couples, then those with children.
fn roots(r: &Register, mates: &[usize], i: usize, day: i32) -> u32 {
    let p = &r.people[i];
    let near = mates.iter().filter(|m| **m != i && r.people[**m].kin_of(p)).count() as u32;
    let young = u32::from(!p.grown(day)) * 20;
    near * 4 + young + u32::from(!p.single())
}

impl Sim {
    pub(super) fn survey(&self, c: usize) -> Map {
        let civ = CivId(c as u16);
        let mut map = Map {
            homes: Vec::new(),
            shops: Vec::new(),
            squads: Vec::new(),
            drilling: 0,
        };
        // The table is sorted by id, and so is everything taken from it.
        for b in self.buildings.iter().filter(|b| b.owner == civ && b.done) {
            map.drilling += b.queue.iter().map(|k| k.def().pop as usize).sum::<usize>();
            if b.kind == BuildingKind::House || b.is_town() {
                map.homes.push(Home {
                    id: b.id.0,
                    at: b.center(),
                    tier: b.tier,
                    hall: b.is_town(),
                    beds: b.residents as usize,
                });
            }
            if b.def().workers > 0 {
                map.shops.push(Shop {
                    id: b.id.0,
                    kind: b.kind,
                    at: b.center(),
                    crew: usize::from(b.workers),
                    waits: b.workers == 0 && b.wanted != Some(0),
                });
            }
        }
        let afoot = self.units.iter().filter(|u| u.owner == Some(civ));
        for u in afoot.flat_map(|u| std::iter::once(u).chain(&u.cargo)) {
            if u.def().pop > 0 {
                map.squads.push(March {
                    id: u.id.0,
                    kind: u.kind,
                    crew: u.def().pop as usize,
                    hp: u.hp,
                });
            }
        }
        // Passengers are listed with their ship.
        map.squads.sort_by_key(|s| s.id);
        map
    }

    /// People go with their houses when a town changes hands. Those in office get out in time and serve on.
    pub(crate) fn folk_captured(&mut self, from: usize, to: usize, hall: BuildingId, taken: &[BuildingId]) {
        if self.folk.realms.len() <= from.max(to) {
            return;
        }
        let day = self.day();
        let town = self.hall_name(hall);
        let (victim, victor) = (self.civs[from].name.clone(), self.civs[to].name.clone());
        let r = &mut self.folk.realms[from];
        let mut leaving: Vec<Person> = Vec::new();
        for p in &mut r.people {
            if p.home > 0 && taken.contains(&BuildingId(p.home)) {
                if matches!(p.duty, Duty::Govern | Duty::Errands) {
                    p.home = 0;
                } else {
                    leaving.push(p.clone());
                }
            }
        }
        r.people.retain(|p| p.home == 0 || !taken.contains(&BuildingId(p.home)));
        let mut told: Vec<String> = Vec::new();
        let mut book: Vec<String> = Vec::new();
        for p in &leaving {
            let line = |k: u32| {
                let k = mix(p.id, k) as usize % TAKEN.len();
                fill(
                    TAKEN[k],
                    &[("name", &p.name.text()), ("town", &town), ("realm", &victor)],
                )
            };
            if r.pins.contains(&p.id) {
                told.push(line(78));
            } else if r.is_famous(p.id) {
                book.push(line(78));
            }
        }
        r.forget_gone();
        r.seen.towns.retain(|t| t.0 != hall.0);
        r.report(Item::new(News::LostTown, "", &victor, "", &town, 0));

        let r = &mut self.folk.realms[to];
        for mut p in leaving {
            p.duty = Duty::Free;
            p.write(Chapter::Captured, day, 0, PAGES_KNOWN);
            r.admit(p);
        }
        r.forget_gone();
        // Known from now on, so that nobody takes it for a town of our own making.
        r.seen.towns.push((hall.0, town.clone()));
        r.report(Item::new(News::TookTown, "", &victim, "", &town, 0));

        let loser = CivId(from as u16);
        let at = self.buildings.get(hall.0).map(|b| b.at);
        for text in told {
            self.tell(loser, NoticeKind::Warning, text, at);
        }
        self.enter(from, book);
        self.vacate(from);
    }

    /// Settles who lives where.
    pub(super) fn house(&self, map: &Map, d: &mut Desk) {
        let day = d.day;
        let mut inside: Vec<Vec<usize>> = map.homes.iter().map(|_| Vec::new()).collect();
        let mut out: Vec<usize> = Vec::new();
        let mut lost: Vec<u32> = Vec::new();
        for i in 0..d.r.people.len() {
            let p = &mut d.r.people[i];
            if p.away() {
                p.home = 0;
                continue;
            }
            match map.home(p.home) {
                Some(h) => inside[h].push(i),
                None => {
                    if p.home > 0 && d.r.ruined.contains(&p.home) {
                        lost.push(p.id);
                    }
                    p.home = 0;
                    out.push(i);
                }
            }
        }
        for id in lost {
            d.write(id, Chapter::BurntOut, 0);
        }
        let was: Vec<u32> = out.iter().map(|_| 0).collect();
        let mut from: BTreeMap<usize, u32> = out.iter().copied().zip(was).collect();
        // A second look at each family that is about to be told to go.
        for (h, home) in map.homes.iter().enumerate() {
            while inside[h].len() > home.beds {
                let mates = &inside[h];
                let k = (0..mates.len()).min_by_key(|k| {
                    (
                        roots(&d.r, mates, mates[*k], day),
                        std::cmp::Reverse(d.r.people[mates[*k]].id),
                    )
                });
                let Some(k) = k else { break };
                let i = inside[h].remove(k);
                from.insert(i, home.id);
                d.r.people[i].home = 0;
                out.push(i);
            }
        }
        // The best homes fill first, as in the economy, and families stay together where they can.
        let mut order: Vec<usize> = (0..map.homes.len())
            .filter(|h| inside[*h].len() < map.homes[*h].beds)
            .collect();
        order.sort_by_key(|h| (map.homes[*h].hall, std::cmp::Reverse(map.homes[*h].tier), *h));
        for h in order {
            let home = &map.homes[h];
            while inside[h].len() < home.beds && !out.is_empty() {
                let related = |i: &usize| inside[h].iter().any(|m| d.r.people[*m].kin_of(&d.r.people[*i]));
                // Otherwise whoever brings the most family along, so that they get a house to themselves.
                let k = out.iter().position(related).unwrap_or_else(|| {
                    if inside[h].is_empty() && out.len() < 60 {
                        let kin = |i: &usize| out.iter().filter(|o| d.r.people[**o].kin_of(&d.r.people[*i])).count();
                        (0..out.len())
                            .max_by_key(|k| (kin(&out[*k]), std::cmp::Reverse(*k)))
                            .unwrap_or(0)
                    } else {
                        0
                    }
                });
                let i = out.remove(k);
                d.r.people[i].home = home.id;
                inside[h].push(i);
                let id = d.r.people[i].id;
                let settled = d.r.people[i].grown(day)
                    && d.r.people[i].tale.len() > 1
                    && !d.r.people[i].wrote_since(Chapter::Moved, day - 8);
                if from.get(&i).is_some_and(|f| *f > 0) && settled {
                    d.write(id, Chapter::Moved, 0);
                }
            }
        }
        self.join_couples(map, &mut inside, d);

        // Houses that have come up in the world.
        let mut grown: Vec<(u32, u8)> = Vec::new();
        for home in map.homes.iter().filter(|h| !h.hall) {
            if d.r.houses.get(&home.id).is_some_and(|t| *t < home.tier) {
                grown.push((home.id, home.tier));
            }
        }
        d.r.houses = map.homes.iter().map(|h| (h.id, h.tier)).collect();
        for (id, tier) in grown {
            let h = map.home(id).unwrap_or(0);
            let proud: Vec<u32> = (inside[h].iter().map(|i| &d.r.people[*i]))
                .filter(|p| p.grown(day))
                .take(2)
                .map(|p| p.id)
                .collect();
            for p in proud {
                let last = d.r.get_mut(p).and_then(|p| p.tale.last_mut());
                match last {
                    // Two in a row are one long climb.
                    Some(t) if t.what == Chapter::MovedUp => t.with = u32::from(tier),
                    _ => d.write(p, Chapter::MovedUp, u32::from(tier)),
                }
            }
            let kind = HOUSE_TIERS[usize::from(tier).clamp(1, HOUSE_TIERS.len()) - 1].name;
            if tier >= 3 && d.rng.chance(0.3) {
                let town = self.town_named(BuildingId(id));
                d.news(News::Homes, "", "", kind, &town, 0);
            }
        }
        d.r.ruined.clear();
    }

    /// Married people who live apart swap places with somebody who will not mind, one couple at a time.
    fn join_couples(&self, map: &Map, inside: &mut [Vec<usize>], d: &mut Desk) {
        let day = d.day;
        let apart = (0..d.r.people.len()).find_map(|a| {
            let p = &d.r.people[a];
            let b = d.r.index(p.partner)?;
            let q = &d.r.people[b];
            (p.home > 0 && q.home > 0 && p.home != q.home && p.id < q.id).then_some((a, b))
        });
        let Some((a, b)) = apart else { return };
        for (guest, host) in [(a, b), (b, a)] {
            let (Some(to), Some(old)) = (map.home(d.r.people[host].home), map.home(d.r.people[guest].home)) else {
                continue;
            };
            let mates = &inside[to];
            let other = (0..mates.len())
                .filter(|k| mates[*k] != host && d.r.people[mates[*k]].grown(day))
                .filter(|k| d.r.people[mates[*k]].single())
                .min_by_key(|k| roots(&d.r, mates, mates[*k], day));
            let Some(k) = other else { continue };
            let i = inside[to][k];
            inside[to][k] = guest;
            if let Some(x) = inside[old].iter_mut().find(|x| **x == guest) {
                *x = i;
            }
            let (new, was) = (map.homes[to].id, map.homes[old].id);
            d.r.people[guest].home = new;
            d.r.people[i].home = was;
            return;
        }
    }

    /// Settles who works where. People keep their jobs as long as there is one, and take the nearest one that is free.
    pub(super) fn employ(&self, c: usize, map: &Map, d: &mut Desk) {
        let day = d.day;
        let mut crews: Vec<Vec<usize>> = map.shops.iter().map(|_| Vec::new()).collect();
        for i in 0..d.r.people.len() {
            let p = &mut d.r.people[i];
            if let Duty::Work(id) = p.duty {
                match map.shop(id) {
                    Some(s) => crews[s].push(i),
                    None => p.duty = Duty::Free,
                }
            }
        }
        for (s, shop) in map.shops.iter().enumerate() {
            if shop.waits {
                continue;
            }
            // Children go first, then those who started last.
            while crews[s].len() > shop.crew {
                let k = (0..crews[s].len()).max_by_key(|k| {
                    let p = &d.r.people[crews[s][*k]];
                    (!p.grown(day), p.page(Chapter::TookWork).map_or(0, |t| t.day), p.id)
                });
                let Some(k) = k else { break };
                let i = crews[s].remove(k);
                d.r.people[i].duty = Duty::Free;
            }
        }
        let mut wanted: Vec<usize> = (0..map.shops.len())
            .filter(|s| !map.shops[*s].waits && crews[*s].len() < map.shops[*s].crew)
            .collect();
        if wanted.is_empty() {
            return;
        }
        // Whoever is free: adults first, then the old, then children who can hold something. Those whose workplace is
        // waiting for something come last.
        let rank = |p: &Person| match p.age(day) {
            GROWN_UP..ELDERLY => 0,
            ELDERLY..70 => 1,
            HELPING_AGE..GROWN_UP => 2,
            70.. => 3,
            _ => 5,
        };
        let mut free: Vec<(u8, usize)> = (d.r.people.iter().enumerate())
            .filter_map(|(i, p)| match p.duty {
                Duty::Free => Some((rank(p), i)),
                Duty::Work(id) if map.shop(id).is_some_and(|s| map.shops[s].waits) => Some((4, i)),
                _ => None,
            })
            .collect();
        free.sort_unstable();
        wanted.sort_by_key(|s| map.shops[*s].id);
        for s in wanted {
            let shop = &map.shops[s];
            while crews[s].len() < shop.crew {
                let Some(best) = free.first().map(|f| f.0) else {
                    return;
                };
                let k = (free.iter().enumerate())
                    .take_while(|(_, f)| f.0 == best)
                    .min_by(|(_, a), (_, b)| {
                        let way = |i: usize| {
                            let p = &d.r.people[i];
                            let home = map.home(p.home).map_or(30.0, |h| map.homes[h].at.dist(shop.at));
                            // Some would rather, whatever the walk.
                            home + 8.0 * mixf(p.id, 40 + shop.kind.index() as u32)
                        };
                        way(a.1).total_cmp(&way(b.1))
                    })
                    .map(|(k, _)| k);
                let Some(k) = k else { return };
                let (_, i) = free.remove(k);
                d.r.people[i].duty = Duty::Work(shop.id);
                crews[s].push(i);
                self.first_day(c, i, shop.kind, d);
            }
        }
    }

    /// A new job, if it is one: many come and go with the seasons and the stores.
    fn first_day(&self, _c: usize, i: usize, kind: BuildingKind, d: &mut Desk) {
        let (day, with) = (d.day, kind.index() as u32);
        let p = &mut d.r.people[i];
        let grown = p.grown(day);
        let what = if grown { Chapter::TookWork } else { Chapter::HelpsOut };
        let old = p.tale.iter_mut().rev().find(|t| t.what == what);
        match old {
            Some(t) if t.with == with => return,
            Some(t) if day - (t.day as i32) < 6 => {
                // Nothing worth remembering about the last one.
                *t = Page {
                    what,
                    day: day.max(0) as u32,
                    with,
                };
                return;
            }
            _ => {}
        }
        let id = p.id;
        d.write(id, what, with);
    }

    /// Those without a job who build and mend, each with the site they are at. Always the same ones first.
    pub(super) fn gangs(&self, c: usize) -> Vec<(u32, u32)> {
        let Some(r) = self.folk.realm(c) else { return Vec::new() };
        let civ = CivId(c as u16);
        let sites = (self.buildings.iter()).filter(|b| b.owner == civ && b.builders > 0);
        let places: Vec<u32> = sites.flat_map(|b| vec![b.id.0; usize::from(b.builders)]).collect();
        if places.is_empty() {
            return Vec::new();
        }
        let day = self.day();
        let mut hands: Vec<(bool, u32, u32)> = (r.people.iter())
            .filter(|p| p.duty == Duty::Free && p.age(day) >= HELPING_AGE)
            .map(|p| (!(GROWN_UP..ELDERLY).contains(&p.age(day)), mix(p.id, 8), p.id))
            .collect();
        hands.sort_unstable();
        hands.into_iter().map(|h| h.2).zip(places).collect()
    }

    /// The town a building belongs to.
    pub(super) fn town_named(&self, id: BuildingId) -> String {
        let town = self.buildings.get(id.0).map_or(id, |b| b.town);
        self.hall_name(town)
    }
}

impl Register {
    /// Clears away what refers to people who are no longer here.
    pub(super) fn forget_gone(&mut self) {
        let ids: Vec<u32> = self.people.iter().map(|p| p.id).collect();
        let here = |id: &u32| ids.binary_search(id).is_ok();
        self.famous.retain(|f| here(&f.0));
        self.pins.retain(here);
        self.bonds.retain(|b| b.heads.iter().all(here));
        for p in &mut self.people {
            if p.partner > 0 && !here(&p.partner) {
                p.partner = 0;
            }
        }
    }
}
