//! Living with the wild: levees in time, cisterns and foresters before they are missed, and carts for neighbours.

use super::plan::Wish;
use super::*;
use BuildingKind as B;
use Resource as R;

const TREES: &[Feature] = &[Feature::Forest, Feature::Pine, Feature::Palm];

impl Mind<'_> {
    /// What the wild makes worth building. Stewards see to the cheap and the urgent only.
    pub(super) fn wild_wishes(&self, out: &mut Vec<Wish>) {
        if self.sim.wildness().is_none() {
            return;
        }
        let towns = self.towns.iter().filter(|t| t.done).count();
        let n = |k: B| self.count(k);
        let pop = self.own.population as f32;
        // One of each for a town that has something to protect.
        if pop > 24.0 && n(B::FireWatch) < towns && self.all_done(B::FireWatch) {
            let wooded = (self.mine.iter())
                .filter(|b| b.kind == B::House)
                .take(12)
                .any(|b| self.features(center(b.kind, b.at), 5.0, TREES) >= 6);
            if wooded {
                out.push((44.0, B::FireWatch));
            }
        }
        let farms = n(B::Farm) + n(B::Pasture);
        if farms >= 3 && n(B::Cistern) < towns && self.all_done(B::Cistern) {
            out.push((45.0, B::Cistern));
        }
        // Lumberjacks who have to walk far for a tree.
        let thin = (self.mine.iter())
            .filter(|b| b.kind == B::LumberCamp && done(b) && self.quality(b.kind, b.at) < 0.8)
            .count();
        if thin > 0 && n(B::ForesterLodge) < towns + thin / 4 && self.all_done(B::ForesterLodge) {
            out.push((52.0, B::ForesterLodge));
        }
    }

    /// The levees that matter most, while the river is still only brown.
    pub(super) fn levees(&mut self) {
        if self.sim.wildness().is_none() {
            return;
        }
        // One at a time: the next is chosen when this one is on the map.
        if self.count(B::Levee) < 24
            && self.affords(B::Levee.def().cost)
            && let Some((at, _)) = self.sim.levee_spot(self.me)
        {
            self.order(B::Levee, at);
        }
    }

    /// Sends help to those we like, and to those we would like to like us.
    pub(super) fn relief(&mut self) {
        if self.sim.wildness().is_none() || self.at_war() || !self.mem.take(Chore::Relief, self.now, 14 * SECOND) {
            return;
        }
        let view = self.sim.nature_for(self.me);
        for h in &view.hazards {
            for a in h.aid.iter().filter(|a| !a.sent) {
                let friendly = self
                    .civ(a.to)
                    .is_some_and(|c| c.relation != Relation::Neutral || c.trade_pact);
                let kind = self.feeling(a.to) + if friendly { 12.0 } else { 0.0 } - 14.0 * self.persona.war;
                if kind > 2.0 && self.plenty(&a.cost, 3.0) {
                    self.set_aside(&a.cost);
                    self.out.push(Command::SendAid { hazard: h.id, to: a.to });
                    return;
                }
            }
        }
    }

    /// Whether to hunt, befriend or spare a legendary beast, and what else the wild asks. Best first.
    pub(super) fn wild_choice(&self, d: Dilemma) -> &'static [u8] {
        let p = self.persona;
        match d {
            Dilemma::MudBill => &[0, 1],
            Dilemma::GreenShoots if self.stock(R::Food) < 200.0 => &[1],
            Dilemma::GreenShoots => &[0, 1],
            Dilemma::ColdHearths => &[1, 0],
            Dilemma::DamAcrossTheStream if p.build > 1.35 => &[2],
            Dilemma::DamAcrossTheStream => &[1, 0],
            // Stewards leave such things to whoever comes home.
            _ if self.steward => &[2],
            _ if p.war > 1.15 => &[0],
            _ if p.spread > 1.0 || p.trade > 1.2 => &[1, 2],
            _ => &[2],
        }
    }
}
