//! What rulers do with their heroes: hire them, dress them, send them out in quiet times and answer when they ask. A
//! steward only answers, and only with what cannot go wrong.

use super::*;

/// Chance from which on a steward will let somebody try something.
const SAFE: u8 = 75;

/// Roughly what an ending is worth to a ruler. `mortal` if a wound may be the last.
fn worth(finds: &[Find], mortal: bool) -> f32 {
    (finds.iter())
        .map(|f| match *f {
            Find::Gold(n) => n,
            Find::Food(n) => n * 0.5,
            Find::Goods(n) => n * 4.0,
            Find::Knowledge(n) => n * 1.3,
            Find::Culture(n) => n,
            Find::Relic(p) => p * 110.0,
            Find::MapPiece => 45.0,
            Find::Rumour => 20.0,
            Find::Wound if mortal => -140.0,
            Find::Wound => -24.0,
            Find::Delay(s) => -0.25 * s,
        })
        .sum()
}

impl Mind<'_> {
    pub(super) fn heroes(&mut self) {
        if !self.sim.heroes_on() || !self.mem.take(Chore::Heroes, self.now, 6 * SECOND) {
            return;
        }
        let view = self.sim.heroes_for(self.me);
        self.answer_road(&view);
        if self.steward {
            return;
        }
        if let Some(a) = &view.asking
            && view.heroes.len() < usize::from(view.most)
            && self.plenty(&[(Resource::Gold, a.fee as f32)], 1.5)
        {
            self.set_aside(&[(Resource::Gold, a.fee as f32)]);
            self.out.push(Command::HireHero);
        }
        for h in &view.heroes {
            if h.offer.is_some() {
                let second = chance(self.me, u64::from(h.id.0) * 5 + u64::from(h.level)) < 0.5;
                self.out.push(Command::LearnKnack { hero: h.id, second });
            }
        }
        self.arrange_relics(&view);
        self.give_command(&view);
        if !self.alarmed() {
            self.join_friends(&view);
            self.send_out(&view);
        }
    }

    /// Answers a party that waits, or advises friends.
    fn answer_road(&mut self, view: &HeroesView) {
        for t in view.trips.iter().filter(|t| t.stage == TripStage::Deciding) {
            let Some(scene) = t.scene else { continue };
            if t.civ != self.me && t.advice.is_some() {
                continue;
            }
            let hurt = t.party.iter().any(|p| p.hurt);
            let choices = &scene.def().choices;
            let best = (0..choices.len().min(t.odds.len())).max_by(|a, b| {
                let value = |k: usize| {
                    let (c, p) = (&choices[k], f32::from(t.odds[k].chance) / 100.0);
                    if self.steward && (t.odds[k].chance < SAFE || c.deadly) {
                        return -1000.0;
                    }
                    p * worth(c.win.finds, false) + (1.0 - p) * worth(c.lose.finds, hurt && c.deadly)
                };
                value(*a).total_cmp(&value(*b))
            });
            self.out.push(Command::DecideExpedition {
                trip: t.id,
                step: t.step,
                choice: best.unwrap_or(2) as u8,
            });
        }
    }

    /// Whether a relic from somebody else would find a place, on display or with somebody at home. What waits in the
    /// store room comes first, so nothing is bought only to be handed on.
    pub(super) fn has_use_for(&self, relic: Relic) -> bool {
        let view = self.sim.heroes_for(self.me);
        if view.relics.iter().any(|r| r.place == RelicPlace::Stored) {
            return false;
        }
        let shown = (view.relics.iter()).filter(|r| matches!(r.place, RelicPlace::Shown(_)));
        shown.count() < SHELF_AT_WORK && !view.shelves.is_empty() || free_hands(&view, relic).is_some()
    }

    /// Four on show, the rest for those who go out.
    fn arrange_relics(&mut self, view: &HeroesView) {
        let shown = view
            .relics
            .iter()
            .filter(|r| matches!(r.place, RelicPlace::Shown(_)))
            .count();
        let Some(spare) = view.relics.iter().find(|r| r.place == RelicPlace::Stored) else {
            return;
        };
        let relic = spare.relic;
        if shown < SHELF_AT_WORK
            && let Some(b) = view.shelves.first()
        {
            self.out.push(Command::ShowRelic { relic, building: *b });
            return;
        }
        if let Some(hero) = free_hands(view, relic) {
            self.out.push(Command::CarryRelic {
                relic,
                hero: Some(hero),
            });
            return;
        }
        // More than anybody can use. Friends might.
        let friend = (self.civs.iter())
            .filter(|c| c.relation == Relation::Allied)
            .max_by(|a, b| self.feeling(a.id).total_cmp(&self.feeling(b.id)));
        if let Some(to) = friend.map(|c| c.id)
            && self.mem.take(Chore::Present, self.now, 15 * MINUTE)
        {
            self.out.push(Command::GiveRelic { relic, to });
        }
    }

    /// In a war captains march at the head of the best squad. In peace they have other things to do.
    fn give_command(&mut self, view: &HeroesView) {
        let war = self.at_war();
        for h in view
            .heroes
            .iter()
            .filter(|h| h.calling == Calling::Captain && h.hurt_until == 0)
        {
            match h.post {
                HeroPost::Leading(_) if !war => self.out.push(Command::LeadSquad { hero: h.id, unit: None }),
                HeroPost::Home if war => {
                    let best = (self.soldiers())
                        .filter(|u| !u.kind.is_ship() && u.kind != UnitKind::Scout)
                        .filter(|u| self.sim.tile(u.pos.tile()).owner == Some(self.me))
                        .max_by(|a, b| (a.max_hp * a.hp).total_cmp(&(b.max_hp * b.hp)).then(b.id.cmp(&a.id)))
                        .map(|u| u.id);
                    if best.is_some() {
                        self.out.push(Command::LeadSquad { hero: h.id, unit: best });
                    }
                }
                _ => {}
            }
        }
    }

    fn ready<'v>(&self, view: &'v HeroesView) -> Vec<&'v HeroView> {
        let captains_stay = self.at_war();
        (view.heroes.iter())
            .filter(|h| h.post == HeroPost::Home && h.hurt_until == 0)
            .filter(|h| !captains_stay || h.calling != Calling::Captain)
            .collect()
    }

    fn join_friends(&mut self, view: &HeroesView) {
        let ready = self.ready(view);
        let Some(i) = view.invites.first() else { return };
        // Whoever has seen the most of the road.
        let Some(h) = ready.iter().max_by_key(|h| (h.xp, h.id)) else {
            return;
        };
        let cost = trip_cost(self.age, i.quest, i.depth, 1, &[], 0.0);
        if self.plenty(&[(Resource::Gold, cost[0]), (Resource::Food, cost[1])], 2.0) {
            self.out.push(Command::JoinExpedition {
                trip: i.id,
                heroes: vec![h.id],
            });
        }
    }

    fn send_out(&mut self, view: &HeroesView) {
        let mut ready = self.ready(view);
        if ready.is_empty() || !self.mem.due(Chore::Expedition, self.now) {
            return;
        }
        ready.sort_by_key(|h| (std::cmp::Reverse(h.xp), h.id));
        ready.truncate(PARTY_MOST);
        let strength = |craft: Craft| {
            let each: Vec<u8> = ready.iter().map(|h| h.crafts[craft.index()]).collect();
            f32::from(party_craft(&each))
        };
        let promise = |quest: Quest, depth: u8, way: u32| {
            let [a, b] = quest.def().crafts;
            let odds = (strength(a) + strength(b)) / 2.0 - 4.0 - f32::from(depth);
            // Further pays better, once they are up to it.
            let pays = 0.8 * f32::from(depth) + if quest.on_map() { 0.0 } else { 0.6 };
            (odds.min(1.5) + pays - way as f32 / 900.0, odds)
        };
        let busy = |q: Quest, s: Option<u32>| {
            // One party to a place is enough, whichever of ours it is.
            view.trips
                .iter()
                .any(|t| t.civ == self.me && t.quest == q && s.is_none())
        };
        let mut best: Option<(f32, Quest, Option<u32>, u8)> = None;
        let places = (view.sites.iter())
            .filter(|s| !s.spent && s.needs.is_empty())
            .map(|s| (s.quest, Some(s.id), s.depth, s.way));
        let ways = (view.ways.iter())
            .filter(|w| w.needs.is_empty())
            .map(|w| (w.quest, None, w.depth, w.way));
        for (quest, site, depth, way) in places.chain(ways) {
            let (score, odds) = promise(quest, depth, way);
            let fire = quest == Quest::FirstFire;
            if fire && (ready.len() < PARTY_MOST || ready[0].level < 4 || odds < -2.0) || busy(quest, site) {
                continue;
            }
            let score = if fire { score + 10.0 } else { score };
            if odds > -3.0 && best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, quest, site, depth));
            }
        }
        let Some((_, quest, site, depth)) = best else {
            self.mem.pause(Chore::Expedition, self.now + MINUTE);
            return;
        };
        // What helps most often with what lies ahead.
        let mut kit: Vec<Kit> = Kit::ALL.to_vec();
        let uses = |k: Kit| {
            let choices = quest.def().scenes.iter().flat_map(|s| &s.def().choices);
            choices.filter(|c| c.kit == Some(k)).count()
        };
        kit.sort_by_key(|k| std::cmp::Reverse(uses(*k)));
        kit.truncate(2);
        let [gold, food] = trip_cost(self.age, quest, depth, ready.len(), &kit, 0.0);
        let cost = [(Resource::Gold, gold), (Resource::Food, food)];
        if !self.plenty(&cost, 1.6) {
            return;
        }
        let friends = self.civs.iter().any(|c| c.relation == Relation::Allied);
        let heroes = ready.iter().map(|h| h.id).collect();
        self.set_aside(&cost);
        // Others want to find something too.
        self.mem.pause(Chore::Expedition, self.now + 4 * MINUTE);
        self.out.push(Command::SendExpedition {
            quest,
            site,
            heroes,
            kit,
            // Harder things are better done together.
            open: friends && depth > 1,
        });
    }
}

/// Somebody at home who carries nothing in the place of this relic.
fn free_hands(view: &HeroesView, relic: Relic) -> Option<PersonId> {
    let slot = relic.def().slot.index();
    let free = |h: &&HeroView| h.post == HeroPost::Home && h.gear[slot].is_none();
    view.heroes.iter().find(free).map(|h| h.id)
}
