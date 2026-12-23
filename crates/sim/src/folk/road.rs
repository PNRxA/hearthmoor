//! Heroes, as far as they are people like others: who would make one, and what the register writes down about them. The
//! rest is in `heroes`.

use super::*;
use BuildingKind as B;

/// How somebody stops being a hero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
    /// Back to ordinary life.
    Retired,
    /// Did not come back.
    Lost,
}

/// Ages at which somebody takes to the road.
const YOUNG: u32 = 18;
const SETTLED: u32 = 42;

/// What a trade leads to on the road.
fn calling_of(kind: BuildingKind) -> Option<Calling> {
    Some(match kind {
        B::Barracks | B::ArcheryRange | B::Stable | B::Watchtower | B::Armory | B::Smelter | B::Quarry => {
            Calling::Captain
        }
        B::Forager | B::HuntingLodge | B::LumberCamp | B::ForesterLodge | B::Fishery | B::Pasture => Calling::Ranger,
        B::Library | B::University | B::GreatLibrary | B::SkyObservatory | B::Mint => Calling::Scholar,
        B::Healer | B::Bathhouse | B::Well | B::Shrine | B::Garden => Calling::Healer,
        B::Tavern | B::Storehouse | B::SiegeWorkshop | B::Mine => Calling::Rogue,
        B::Market | B::TradingPost | B::Dock | B::Temple | B::Theatre => Calling::Envoy,
        _ => return None,
    })
}

impl Sim {
    /// Somebody of ours who could take to the road, preferably with a calling that is not among `have`.
    pub(crate) fn folk_wanderer(&self, c: usize, have: &[Calling], dice: &mut Rng) -> Option<(u32, Calling)> {
        let r = self.folk.realm(c)?;
        let day = self.day();
        let life = &self.civs[c].life;
        let waiting = |id: u32| {
            life.candidates
                .iter()
                .any(|g| g.own.as_ref().is_some_and(|o| o.id == id))
        };
        let calling = |p: &Person| {
            let by_trade = match p.duty {
                Duty::Work(b) => self.buildings.get(b).and_then(|b| calling_of(b.kind)),
                _ => None,
            };
            by_trade.unwrap_or(Calling::ALL[mix(p.id, 51) as usize % Calling::COUNT])
        };
        (r.people.iter())
            .filter(|p| (YOUNG..SETTLED).contains(&p.age(day)) && !waiting(p.id))
            // Once is enough for anybody.
            .filter(|p| matches!(p.duty, Duty::Free | Duty::Work(_)) && p.calling().is_none())
            .map(|p| (p.id, calling(p), r.is_famous(p.id) || r.pins.contains(&p.id)))
            .collect::<Vec<_>>()
            .into_iter()
            .map(|(id, k, known)| {
                let mut score = dice.f32();
                score += if have.contains(&k) { 0.0 } else { 2.0 };
                score += if known { 0.7 } else { 0.0 };
                (score, id, k)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id, k)| (id, k))
    }

    /// A stranger from somewhere down the road. Not in any register yet.
    pub(crate) fn folk_stranger(&mut self, c: usize) -> Option<Person> {
        let any = Culture::ALL[mix(self.tick as u32, 61) as usize % Culture::COUNT];
        self.at_desk(c, |_, d| {
            let woman = d.rng.chance(0.5);
            let age = YOUNG + 2 + d.rng.below(12) as u32;
            d.stranger(any, woman, age, Chapter::Arrived)
        })
    }

    /// Name, look and age.
    pub(crate) fn folk_face(&self, p: &Person) -> (String, u8, u8) {
        (p.name.text(), p.look, p.age(self.day()).min(255) as u8)
    }

    /// The town they live in, or the first one.
    pub(crate) fn folk_town(&self, c: usize, id: u32) -> String {
        let home = self.folk.realm(c).and_then(|r| r.get(id)).map_or(0, |p| p.home);
        let hall = self
            .buildings
            .get(home)
            .map(|b| if b.is_town() { b.id } else { b.town });
        let name = hall.map(|h| self.hall_name(h)).filter(|n| !n.is_empty());
        let first = || {
            let me = CivId(c as u16);
            let hall = self.buildings.iter().find(|b| b.owner == me && b.is_town());
            hall.map_or_else(String::new, |b| self.hall_name(b.id))
        };
        name.unwrap_or_else(first)
    }

    /// Makes a hero of somebody: one of ours, or a stranger, who is then counted among us.
    pub(crate) fn folk_take_to_road(&mut self, c: usize, id: u32, stranger: Option<Person>, calling: Calling) -> bool {
        let fresh = stranger.is_some();
        let town = self.folk_town(c, id);
        let done = self.at_desk(c, |_, d| {
            if let Some(p) = stranger {
                d.r.admit(p);
            }
            let Some(p) = d.r.get_mut(id) else { return false };
            if !matches!(p.duty, Duty::Free | Duty::Work(_)) {
                return false;
            }
            p.duty = Duty::Hero;
            d.write(id, Chapter::TookToRoad, calling.index() as u32);
            let name = d.r.get(id).map_or_else(String::new, |p| p.name.text());
            d.news(News::HeroTook, &name, "", "", &town, 0);
            true
        });
        let done = done == Some(true);
        if done && fresh {
            self.civs[c].pop += 1;
        }
        done
    }

    /// A page for the story of a hero.
    pub(crate) fn folk_road_page(&mut self, c: usize, id: u32, what: Chapter, with: u32) {
        self.at_desk(c, |_, d| d.write(id, what, with));
    }

    pub(crate) fn folk_road_news(&mut self, c: usize, what: News, who: &str, thing: &str) {
        if let Some(r) = self.folk.realms.get_mut(c) {
            r.report(Item::new(what, who, "", thing, "", 0));
        }
    }

    pub(crate) fn folk_leaves_road(&mut self, c: usize, id: u32, how: Ending) {
        let there = self.folk.realm(c).is_some_and(|r| r.get(id).is_some());
        if !there {
            return;
        }
        self.at_desk(c, |sim, d| match how {
            Ending::Retired => {
                if let Some(p) = d.r.get_mut(id) {
                    p.duty = Duty::Free;
                }
                d.write(id, Chapter::LeftRoad, 0);
            }
            Ending::Lost => {
                let name = d.r.get(id).map_or_else(String::new, |p| p.name.text());
                d.news(News::HeroLost, &name, "", "", "", 0);
                sim.bury(c, id, years::End::Fell, d);
            }
        });
        if how == Ending::Lost {
            // They were counted among those at home.
            let civ = &mut self.civs[c];
            civ.pop = civ.pop.saturating_sub(1).max(1);
        }
    }
}
