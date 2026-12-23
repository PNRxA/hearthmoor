//! What a realm gets to see of heroes: everything about its own, of others only who walks past.

use super::*;
use hm_words::{known, say};

/// The line about how somebody came to be a hero.
fn story(calling: Calling, stranger: bool, line: u8, name: &str, town: &str) -> String {
    let table = if stranger { &STRANGERS } else { &ASKS }[calling.index()];
    fill(
        table[usize::from(line) % table.len()],
        &[("name", name), ("town", town)],
    )
}

impl Sim {
    pub fn heroes_for(&self, civ: CivId) -> HeroesView {
        let c = usize::from(civ.0);
        let Some(band) = self.living(civ).and_then(|c| self.heroes.band(c)) else {
            return HeroesView {
                on: self.heroes.on,
                ..HeroesView::default()
            };
        };
        let at_work: Vec<Relic> = self.relics_at_work(c).collect();
        let relics = (Relic::ALL.iter().zip(&self.heroes.relics)).filter_map(|(r, l)| {
            let place = match *l {
                Lies::Stored(o) if o == civ => RelicPlace::Stored,
                Lies::Carried(o, h) if o == civ => RelicPlace::Carried(PersonId(h)),
                Lies::Shown(o, b) if o == civ => RelicPlace::Shown(b),
                _ => return None,
            };
            Some(RelicView {
                relic: *r,
                place,
                works: at_work.contains(r),
            })
        });
        // Once for all places, as it looks through every building.
        let home = self.capital(civ);
        let mine = |t: &&trips::Trip| t.party.iter().any(|p| p.0 == civ);
        HeroesView {
            on: self.heroes.on,
            most: heroes_most(self.civs[c].age) as u8,
            heroes: band.heroes.iter().map(|h| self.hero_view(c, h)).collect(),
            asking: band.asking.as_ref().and_then(|a| {
                let (name, look, age) = self.asking_face(c, a)?;
                let town = self.folk_town(c, a.id);
                Some(AskingView {
                    person: a.stranger.is_none().then_some(PersonId(a.id)),
                    story: story(a.calling, a.stranger.is_some(), a.line, &name, &town),
                    name,
                    look,
                    age,
                    calling: a.calling,
                    fee: self.hero_fee(c) as u32,
                    until: a.until,
                })
            }),
            relics: relics.collect(),
            shelves: (self.buildings.iter())
                .filter(|b| b.owner == civ && self.has_shelf(b))
                .map(|b| b.id)
                .collect(),
            sites: (band.known.iter())
                .map(|s| SiteView {
                    id: s.id,
                    quest: s.quest,
                    at: s.at,
                    depth: s.depth,
                    spent: s.spent.is_some(),
                    way: self.way_ticks(home, s.quest, Some(s.at)) as u32,
                    needs: self.needs(c, home, s.quest, Some(s.at)),
                })
                .collect(),
            ways: [Quest::FarIsles, Quest::LongRoad, Quest::FirstFire]
                .map(|q| WayView {
                    quest: q,
                    depth: self.way_depth(c, q),
                    way: self.way_ticks(home, q, None) as u32,
                    needs: self.needs(c, home, q, None),
                    rests_until: if q == Quest::FirstFire || band.rested <= self.tick {
                        0
                    } else {
                        band.rested
                    },
                })
                .to_vec(),
            trips: self
                .heroes
                .trips
                .iter()
                .filter(mine)
                .map(|t| self.trip_view(civ, t))
                .collect(),
            invites: (self.heroes.trips.iter())
                .filter(|t| t.open && t.ally.is_none() && t.stage == TripStage::Gathering && t.civ != civ)
                .filter(|t| self.relation(civ, t.civ) == Relation::Allied)
                .map(|t| InviteView {
                    id: t.id,
                    civ: t.civ,
                    quest: t.quest,
                    depth: t.depth,
                    party: self.members(t),
                    until: t.until,
                })
                .collect(),
            pieces: band.pieces,
            past: band.past.clone(),
            fire: self.heroes.fire.as_ref().map_or_else(String::new, |(o, name)| {
                let realm = &self.civs[usize::from(o.0)].name;
                fill(FIRE_FOUND, &[("name", name), ("realm", realm)])
            }),
            done: band.done,
        }
    }

    /// People on the road whom a realm can see, its own among them.
    pub fn parties_for(&self, civ: CivId) -> Vec<PartyView> {
        if self.living(civ).is_none() {
            return Vec::new();
        }
        let mine = |t: &trips::Trip| t.party.iter().any(|p| p.0 == civ);
        (self.heroes.trips.iter())
            .filter(|t| !t.way.is_empty() && t.stage != TripStage::Gathering)
            .filter(|t| mine(t) || self.can_see(civ, t.walk.pos(self.tick as f64).tile()))
            .map(|t| PartyView {
                id: t.id,
                civ: t.civ,
                walk: t.walk,
                looks: self.members(t).iter().map(|m| [m.look, m.age]).collect(),
            })
            .collect()
    }

    /// Why an expedition cannot leave, in words.
    fn needs(&self, c: usize, home: Option<TilePos>, quest: Quest, at: Option<TilePos>) -> String {
        match self.way_barred(c, home, quest, at) {
            Ok(()) => String::new(),
            Err(Er::NotNow) if quest == Quest::FirstFire && self.fire_seen(c) => known(WAY_WALKED, &[]),
            Err(Er::NotNow) if quest == Quest::FirstFire => {
                let have = self.heroes.band(c).map_or(0, |b| b.pieces);
                let (n, most) = (have.to_string(), MAP_PIECES.to_string());
                fill(WAY_PIECES, &[("n", &n), ("most", &most)])
            }
            Err(Er::NotNow) => known(WAY_RESTS, &[]),
            Err(e) => say!("{reason}.", reason = e.word()),
        }
    }

    fn hero_view(&self, c: usize, h: &Hero) -> HeroView {
        let person = self.folk.realm(c).and_then(|r| r.get(h.id));
        let (name, look, age) = person.map_or_else(Default::default, |p| self.folk_face(p));
        let town = self.folk_town(c, h.id);
        HeroView {
            id: PersonId(h.id),
            story: story(h.calling, h.stranger, h.line, &name, &town),
            name,
            look,
            age,
            calling: h.calling,
            level: h.level(),
            xp: h.xp,
            next: HERO_LESSONS.get(usize::from(h.level()) - 1).copied().unwrap_or(0),
            crafts: self.heroes.crafts(h),
            knacks: h.knacks.clone(),
            offer: h.offer(),
            gear: self.heroes.gear(h.id),
            post: match h.post {
                Post::Home => HeroPost::Home,
                Post::Leading(u) => HeroPost::Leading(UnitId(u)),
                Post::Away(t) => HeroPost::Away(t),
            },
            hurt_until: if h.hurt(self.tick) { h.hurt } else { 0 },
            trips: h.trips,
            since: h.since,
        }
    }

    fn members(&self, t: &trips::Trip) -> Vec<TripMember> {
        (t.party.iter())
            .filter_map(|(civ, id)| {
                let c = usize::from(civ.0);
                let h = self.heroes.hero(c, *id)?;
                let (name, look, age) = self.folk_face(self.folk.realm(c)?.get(*id)?);
                Some(TripMember {
                    civ: *civ,
                    id: PersonId(*id),
                    name,
                    look,
                    age,
                    calling: h.calling,
                    level: h.level(),
                    hurt: h.hurt(self.tick),
                })
            })
            .collect()
    }

    fn trip_view(&self, civ: CivId, t: &trips::Trip) -> TripView {
        let party = self.members(t);
        let scene = t.scene();
        let choices = scene.map(|s| &s.def().choices).into_iter().flatten();
        TripView {
            id: t.id,
            civ: t.civ,
            ally: t.ally,
            quest: t.quest,
            depth: t.depth,
            odds: choices.filter_map(|c| self.odds_view(t, c)).collect(),
            party,
            kit: t.kit.clone(),
            stage: t.stage,
            since: t.since,
            until: t.until,
            step: t.step,
            steps: t.scenes.len() as u8,
            scene,
            other: t
                .rival
                .map_or_else(String::new, |r| self.civs[usize::from(r.0)].name.clone()),
            // A friend's, not that of somebody who has fallen out with us.
            advice: (t.advice).filter(|_| t.ally.is_some_and(|a| self.relation(a, t.civ) == Relation::Allied)),
            pages: t.pages.clone(),
            haul: self.haul_words(t, civ),
        }
    }

    fn odds_view(&self, t: &trips::Trip, choice: &Choice) -> Option<OddsView> {
        let o = self.trip_odds(t, choice)?;
        let (civ, id) = t.party[o.who];
        let who = self.hero_name(usize::from(civ.0), id);
        let mut why = Vec::new();
        if let Some(craft) = choice.craft {
            let word = |n: u8| n.to_string();
            let name = [("name", who.as_str())];
            why.push(fill(
                WHY_SKILL,
                &[name[0], ("n", &word(o.skill)), ("craft", &craft.word())],
            ));
            if o.help > 0 {
                why.push(fill(WHY_HELP, &[("n", &word(o.help))]));
            }
            why.push(fill(WHY_HARD, &[("n", &word(o.hard))]));
            if let Some(k) = choice.kit {
                let line = if t.kit.contains(&k) { WHY_KIT } else { WHY_NO_KIT };
                why.push(fill(line, &[("thing", &k.word())]));
            }
            if o.hurt {
                why.push(fill(WHY_HURT, &[name[0], ("n", &word(trips::HURT_COSTS))]));
            }
            if o.hurt && choice.deadly {
                why.push(fill(WHY_DEADLY, &name));
            }
        } else {
            why.push(known(WHY_SURE, &[]));
        }
        Some(OddsView {
            chance: o.chance,
            who,
            why,
        })
    }
}
