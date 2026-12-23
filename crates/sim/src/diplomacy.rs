use crate::*;
use CommandError as Er;
use hm_words::say;

const OFFER_TICKS: u64 = 120 * TICKS_PER_SECOND as u64;
/// Peace holds for a season's third at the very least.
const TRUCE_TICKS: u64 = TICKS_PER_DAY;
/// Breaking a pact gives the other side a little warning.
const NOTICE_TICKS: u64 = 60 * TICKS_PER_SECOND as u64;
/// Most of one resource that can change hands in one deal or gift.
const MAX_SWAP: u32 = 100_000;
/// Proposals that follow another from the same realm sooner than this arrive without a notice.
const HERALD_TICKS: u64 = 10 * TICKS_PER_SECOND as u64;

fn key(a: CivId, b: CivId) -> (u16, u16) {
    (a.0.min(b.0), a.0.max(b.0))
}

fn deal_name(d: &Deal) -> String {
    match d {
        Deal::Peace => say!(in "deal"; "peace"),
        Deal::NonAggression => say!(in "deal"; "a non-aggression pact"),
        Deal::TradePact => say!(in "deal"; "a trade pact"),
        Deal::Alliance => say!(in "deal"; "an alliance"),
        Deal::Exchange { .. } => say!(in "deal"; "an exchange of goods"),
        Deal::Relic { .. } => say!(in "deal"; "the sale of a relic"),
    }
}

impl Sim {
    pub(crate) fn pact(&self, a: CivId, b: CivId) -> Pact {
        self.pacts.get(&key(a, b)).copied().unwrap_or_default()
    }
    pub(crate) fn pact_mut(&mut self, a: CivId, b: CivId) -> &mut Pact {
        self.pacts.entry(key(a, b)).or_default()
    }
    pub(crate) fn relation(&self, a: CivId, b: CivId) -> Relation {
        self.pact(a, b).relation
    }
    pub(crate) fn opinion(&self, of: CivId, about: CivId) -> f32 {
        self.civs[usize::from(of.0)]
            .opinions
            .get(&about.0)
            .copied()
            .unwrap_or(0.0)
    }
    pub(crate) fn shift_opinion(&mut self, of: CivId, about: CivId, by: f32) {
        let o = self.civs[usize::from(of.0)].opinions.entry(about.0).or_insert(0.0);
        *o = (*o + by).clamp(-100.0, 100.0);
    }

    /// A living realm other than `me` that `me` has met.
    pub(crate) fn neighbour(&self, me: CivId, other: CivId) -> Result<(), CommandError> {
        if me == other {
            return Err(Er::Invalid);
        }
        self.living(other).ok_or(Er::Gone)?;
        if self.civs[usize::from(me.0)].met.contains(&other.0) {
            Ok(())
        } else {
            Err(Er::NotNow)
        }
    }

    /// Whether a deal makes sense between two realms as things stand.
    fn check_deal(&self, a: CivId, b: CivId, deal: &Deal) -> Result<(), CommandError> {
        let p = self.pact(a, b);
        let ok = match deal {
            Deal::Peace => p.relation == Relation::War,
            Deal::NonAggression => p.relation == Relation::Neutral,
            Deal::TradePact => p.relation != Relation::War && !p.trade,
            Deal::Alliance => matches!(p.relation, Relation::Neutral | Relation::NonAggression),
            Deal::Exchange { give, take } => {
                let fair = |v: &Vec<(Resource, u32)>| {
                    v.len() <= Resource::COUNT && v.iter().all(|(_, n)| (1..=MAX_SWAP).contains(n))
                };
                if !fair(give) || !fair(take) || give.is_empty() && take.is_empty() {
                    return Err(Er::Invalid);
                }
                p.relation != Relation::War
            }
            Deal::Relic { relic, gold } => {
                if *gold > MAX_SWAP {
                    return Err(Er::Invalid);
                }
                self.relic_at_hand(a, *relic)?;
                p.relation != Relation::War
            }
        };
        if ok { Ok(()) } else { Err(Er::NotNow) }
    }

    pub(crate) fn propose(&mut self, from: CivId, to: CivId, deal: &Deal) -> Result<(), CommandError> {
        self.neighbour(from, to)?;
        self.check_deal(from, to, deal)?;
        if let Deal::Exchange { give, take } = deal {
            self.can_give(from, give)?;
            self.can_store(from, take)?;
        }
        // If the other side already asked for the same thing, shake on it.
        let mirror = (self.offers.iter())
            .find(|o| o.from == to && o.to == from && o.deal == *deal && !matches!(deal, Deal::Exchange { .. }))
            .map(|o| o.id);
        if let Some(id) = mirror {
            return self.respond(from, id, true);
        }
        let same =
            |o: &Offer| o.from == from && o.to == to && std::mem::discriminant(&o.deal) == std::mem::discriminant(deal);
        if let Some(id) = self.offers.iter().find(|o| same(o)).map(|o| o.id) {
            // A better offer replaces the last one; repeating yourself does not.
            if self.offers.get(id.0).is_some_and(|o| o.deal == *deal) {
                return Err(Er::NotNow);
            }
            self.offers.remove(id.0);
        }
        let id = OfferId(self.new_id());
        self.offers.push(Offer {
            id,
            from,
            to,
            deal: deal.clone(),
            until: self.tick + OFFER_TICKS,
        });
        // Counted apart from the offers, which can be withdrawn and made again for nothing.
        let heralds = &mut self.civs[usize::from(to.0)].heralds;
        if heralds.get(&from.0).is_none_or(|t| *t <= self.tick) {
            heralds.insert(from.0, self.tick + HERALD_TICKS);
            let text = say!(
                "{name} proposes a deal: {deal}.",
                name = self.civs[usize::from(from.0)].name,
                deal = deal_name(deal)
            );
            self.tell(to, NoticeKind::Info, text, None);
        }
        Ok(())
    }

    /// Whether all of these goods would fit in the stores, so that none are lost.
    fn can_store(&self, civ: CivId, goods: &[(Resource, u32)]) -> Result<(), CommandError> {
        for (r, _) in goods {
            let total: f32 = goods.iter().filter(|g| g.0 == *r).map(|g| g.1 as f32).sum();
            if self.civs[usize::from(civ.0)].room(*r) + 0.001 < total {
                return Err(Er::NoRoom);
            }
        }
        Ok(())
    }

    fn can_give(&self, civ: CivId, goods: &[(Resource, u32)]) -> Result<(), CommandError> {
        for (r, _) in goods {
            // The same resource may be listed twice.
            let total: f32 = goods.iter().filter(|g| g.0 == *r).map(|g| g.1 as f32).sum();
            if self.civs[usize::from(civ.0)].has(*r) + 0.001 < total {
                return Err(Er::NotEnough(*r));
            }
        }
        Ok(())
    }

    pub(crate) fn respond(&mut self, civ: CivId, id: OfferId, accept: bool) -> Result<(), CommandError> {
        let o = self.offers.get(id.0).ok_or(Er::Gone)?.clone();
        if o.to != civ {
            // Withdrawing your own offer is fine.
            if o.from == civ && !accept {
                self.offers.remove(id.0);
                return Ok(());
            }
            return Err(Er::NotYours);
        }
        let me = self.civs[usize::from(civ.0)].name.clone();
        if !accept {
            self.offers.remove(id.0);
            let text = say!("{name} has declined: {deal}.", name = me, deal = deal_name(&o.deal));
            self.tell(o.from, NoticeKind::Info, text, None);
            return Ok(());
        }
        if let Err(e) = self.check_deal(o.from, civ, &o.deal) {
            self.offers.remove(id.0);
            return Err(e);
        }
        if let Deal::Exchange { give, take } = &o.deal {
            self.can_give(civ, take)?;
            if self.can_give(o.from, give).is_err() {
                self.offers.remove(id.0);
                return Err(Er::Gone);
            }
            // The offer stands; there may be room later.
            self.can_store(civ, give)?;
            self.can_store(o.from, take)?;
        }
        if let Deal::Relic { gold, .. } = o.deal {
            self.can_give(civ, &[(Resource::Gold, gold)])?;
            self.can_store(o.from, &[(Resource::Gold, gold)])?;
        }
        self.offers.remove(id.0);
        self.strike_deal(o.from, civ, &o.deal);
        Ok(())
    }

    fn strike_deal(&mut self, a: CivId, b: CivId, deal: &Deal) {
        let now = self.tick;
        let (an, bn) = (
            self.civs[usize::from(a.0)].name.clone(),
            self.civs[usize::from(b.0)].name.clone(),
        );
        let mut warmth = 10.0;
        match deal {
            Deal::Peace => {
                let p = self.pact_mut(a, b);
                p.relation = Relation::Neutral;
                p.truce_until = now + TRUCE_TICKS;
                self.stand_down(a, b);
                self.notice(
                    Audience::All,
                    NoticeKind::Good,
                    say!("{one} and {other} have made peace.", one = an, other = bn),
                    None,
                );
                self.chronicle(
                    Some(a),
                    ChronicleKind::Peace,
                    say!("{one} and {other} made peace.", one = an, other = bn),
                );
            }
            Deal::NonAggression => self.pact_mut(a, b).relation = Relation::NonAggression,
            Deal::TradePact => self.pact_mut(a, b).trade = true,
            Deal::Alliance => {
                self.pact_mut(a, b).relation = Relation::Allied;
                warmth = 20.0;
                self.notice(
                    Audience::All,
                    NoticeKind::Info,
                    say!("{one} and {other} are now allies.", one = an, other = bn),
                    None,
                );
                // Two who break up and make up all day are not worth the ink.
                if !self.told_lately(ChronicleKind::Peace, [&an, &bn]) {
                    self.chronicle(
                        Some(a),
                        ChronicleKind::Peace,
                        say!("{one} and {other} became allies.", one = an, other = bn),
                    );
                }
            }
            // Below, as it is the only one that needs no words of its own.
            Deal::Relic { .. } => {}
            Deal::Exchange { give, take } => {
                let worth = |v: &[(Resource, u32)]| v.iter().map(|(r, n)| r.base_price() * *n as f32).sum::<f32>();
                let edge = worth(give) - worth(take);
                for (from, to, goods) in [(a, b, give), (b, a, take)] {
                    for (r, n) in goods {
                        let got = self.civs[usize::from(from.0)].take(*r, *n as f32);
                        self.civs[usize::from(to.0)].gain(*r, got);
                    }
                }
                // The better bargain leaves the warmer feelings.
                warmth = 2.0;
                self.shift_opinion(b, a, (edge / 12.0).clamp(-5.0, 10.0));
                self.shift_opinion(a, b, (-edge / 12.0).clamp(-5.0, 10.0));
                if edge != 0.0 {
                    let (giver, taker) = if edge > 0.0 { (a, b) } else { (b, a) };
                    self.owe_favour(taker, giver);
                }
            }
        }
        if let Deal::Relic { relic, gold } = deal {
            warmth = 4.0;
            let paid = self.civs[usize::from(b.0)].take(Resource::Gold, *gold as f32);
            self.civs[usize::from(a.0)].gain(Resource::Gold, paid);
            self.hand_relic(a, b, *relic);
        }
        for (x, y, n) in [(a, b, &bn), (b, a, &an)] {
            self.shift_opinion(x, y, warmth);
            if !matches!(deal, Deal::Peace | Deal::Alliance) {
                let text = say!("You and {name} have agreed: {deal}.", name = n, deal = deal_name(deal));
                self.tell(x, NoticeKind::Good, text, None);
            }
        }
    }

    /// Soldiers of two realms stop fighting each other.
    fn stand_down(&mut self, a: CivId, b: CivId) {
        let foe = |sim: &Self, u: &Unit, t: Target| {
            let other = match t {
                Target::Unit(id) => sim.units.get(id.0).and_then(|t| t.owner),
                Target::Building(id) => sim.buildings.get(id.0).map(|t| t.owner),
            };
            u.owner == Some(a) && other == Some(b) || u.owner == Some(b) && other == Some(a)
        };
        for i in 0..self.units.len() {
            let u = &self.units[i];
            if u.target.is_some_and(|t| foe(self, u, t)) {
                let u = &mut self.units[i];
                u.target = None;
                u.order = Order::Idle;
                u.post = u.pos;
                u.path.clear();
                u.want = None;
            }
        }
    }

    pub(crate) fn declare_war(&mut self, me: CivId, on: CivId) -> Result<(), CommandError> {
        self.neighbour(me, on)?;
        let p = self.pact(me, on);
        match p.relation {
            Relation::War => return Err(Er::NotNow),
            Relation::NonAggression | Relation::Allied => return Err(Er::PactInForce),
            Relation::Neutral => {}
        }
        if p.truce_until > self.tick {
            let left = (p.truce_until - self.tick).div_ceil(u64::from(TICKS_PER_SECOND));
            return Err(Er::Truce(left as u32));
        }
        if self.civs[usize::from(on.0)].protected_until > self.tick {
            return Err(Er::Protected);
        }
        // Whoever starts a war no longer needs protection from one.
        self.civs[usize::from(me.0)].protected_until = 0;
        self.go_to_war(me, on);
        let (mine, theirs) = (
            self.civs[usize::from(me.0)].name.clone(),
            self.civs[usize::from(on.0)].name.clone(),
        );
        let at = self.capital(me);
        self.chronicle(
            Some(me),
            ChronicleKind::War,
            say!("{mine} declared war on {theirs}.", mine, theirs),
        );
        self.notice(
            Audience::All,
            NoticeKind::Warning,
            say!("{mine} has declared war on {theirs}!", mine, theirs),
            None,
        );
        self.tell(
            on,
            NoticeKind::Danger,
            say!("{mine} marches against you. To arms!", mine),
            at,
        );
        self.shift_opinion(on, me, -60.0);
        for c in 0..self.civs.len() {
            let other = CivId(c as u16);
            if self.civs[c].fallen || other == me || other == on {
                continue;
            }
            let theirs_rel = self.relation(other, on);
            let shift = match theirs_rel {
                Relation::Allied => -35.0,
                Relation::NonAggression => -10.0,
                Relation::Neutral => -4.0,
                Relation::War => 12.0,
            };
            self.shift_opinion(other, me, shift);
            // Allies of the victim come to its defence, unless they are bound to the aggressor as well.
            let bound = matches!(self.relation(other, me), Relation::Allied | Relation::War);
            if theirs_rel == Relation::Allied && !bound {
                self.introduce(other, me);
                self.civs[c].protected_until = 0;
                self.go_to_war(other, me);
                let text = say!("{name} joins the war in defence of its ally.", name = self.civs[c].name);
                self.notice(Audience::All, NoticeKind::Warning, text, None);
            }
        }
        Ok(())
    }

    fn go_to_war(&mut self, a: CivId, b: CivId) {
        let p = self.pact_mut(a, b);
        p.relation = Relation::War;
        p.trade = false;
        let stale: Vec<OfferId> = (self.offers.iter())
            .filter(|o| key(o.from, o.to) == key(a, b))
            .map(|o| o.id)
            .collect();
        for id in stale {
            self.offers.remove(id.0);
        }
    }

    pub(crate) fn break_pact(&mut self, me: CivId, with: CivId) -> Result<(), CommandError> {
        self.neighbour(me, with)?;
        let now = self.tick;
        let p = self.pact_mut(me, with);
        let hurt = match p.relation {
            Relation::Allied => -45.0,
            Relation::NonAggression => -30.0,
            _ if p.trade => -12.0,
            _ => return Err(Er::NotNow),
        };
        if p.relation != Relation::War {
            p.relation = Relation::Neutral;
        }
        p.trade = false;
        p.truce_until = p.truce_until.max(now + NOTICE_TICKS);
        self.shift_opinion(with, me, hurt);
        let name = self.civs[usize::from(me.0)].name.clone();
        self.tell(
            with,
            NoticeKind::Warning,
            say!("{name} has ended your pact.", name),
            None,
        );
        // Word gets around.
        for c in 0..self.civs.len() {
            let o = CivId(c as u16);
            if o != me && o != with && !self.civs[c].fallen {
                self.shift_opinion(o, me, -3.0);
            }
        }
        Ok(())
    }

    pub(crate) fn send_gift(&mut self, me: CivId, to: CivId, r: Resource, n: u32) -> Result<(), CommandError> {
        self.neighbour(me, to)?;
        if n == 0 || n > MAX_SWAP {
            return Err(Er::Invalid);
        }
        if self.relation(me, to) == Relation::War {
            return Err(Er::NotNow);
        }
        // Send no more than fits in their stores.
        let to_c = usize::from(to.0);
        let n = (n as f32).min(self.civs[to_c].room(r).floor());
        if n < 1.0 {
            return Err(Er::NoRoom);
        }
        self.civs[usize::from(me.0)].pay(&[(r, n)])?;
        self.civs[to_c].gain(r, n);
        self.owe_favour(to, me);
        // Many small gifts impress no more than one large one, and friends expect them.
        let recent = self.civs[to_c].gifts.entry(me.0).or_insert(0.0);
        let before = *recent;
        *recent += n * r.base_price();
        let thanks = |worth: f32| (worth / 6.0).sqrt() * 2.2;
        let warmth = (thanks(*recent) - thanks(before)) * (1.0 - self.opinion(to, me).max(0.0) / 130.0);
        self.shift_opinion(to, me, warmth.min(25.0));
        let text = say!(
            "{name} sends you a gift: {goods}.",
            name = self.civs[usize::from(me.0)].name,
            goods = r.change(n)
        );
        self.tell(to, NoticeKind::Good, text, None);
        Ok(())
    }

    pub(crate) fn diplomacy_step(&mut self) {
        let now = self.tick;
        if !now.is_multiple_of(50) {
            return;
        }
        let stale: Vec<OfferId> = self.offers.iter().filter(|o| o.until <= now).map(|o| o.id).collect();
        for id in stale {
            self.offers.remove(id.0);
        }
        // Feelings settle slowly towards what the situation warrants.
        for a in 0..self.civs.len() {
            if self.civs[a].fallen {
                continue;
            }
            let me = CivId(a as u16);
            // Half forgotten after three minutes.
            self.civs[a].gifts.retain(|_, worth| {
                *worth *= 0.98;
                *worth > 1.0
            });
            for b in 0..self.civs.len() {
                if a == b || self.civs[b].fallen {
                    continue;
                }
                let you = CivId(b as u16);
                let goal = self.natural_opinion(me, you);
                let o = self.civs[a].opinions.entry(you.0).or_insert(0.0);
                *o += (goal - *o).clamp(-0.35, 0.35);
            }
        }
    }

    fn natural_opinion(&self, me: CivId, you: CivId) -> f32 {
        let p = self.pact(me, you);
        let mut o = match p.relation {
            Relation::War => -70.0,
            Relation::Neutral => 0.0,
            Relation::NonAggression => 15.0,
            Relation::Allied => 45.0,
        };
        if p.trade {
            o += 15.0;
        }
        o += self.faith_feeling(me, you);
        if p.relation != Relation::Allied {
            o -= (p.friction as f32 * 0.7).min(28.0);
        }
        let mut common = 0.0f32;
        for c in 0..self.civs.len() {
            let x = CivId(c as u16);
            if x == me || x == you || self.civs[c].fallen {
                continue;
            }
            let (mine, yours) = (self.relation(me, x), self.relation(you, x));
            match (mine, yours) {
                (Relation::War, Relation::War) => common += 18.0,
                (Relation::Allied, Relation::Allied) => common += 10.0,
                (Relation::War, Relation::Allied) | (Relation::Allied, Relation::War) => common -= 15.0,
                _ => {}
            }
        }
        (o + common.clamp(-35.0, 35.0)).clamp(-100.0, 100.0)
    }
}
