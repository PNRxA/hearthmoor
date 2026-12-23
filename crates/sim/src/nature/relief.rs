//! Neighbours in need, and the answers to what the wild asks.

use super::hazards::{Event, Toll, article};
use super::*;
use CommandError as Er;

/// How many may help the same realm in the same trouble.
const HELPERS: usize = 3;

impl Sim {
    /// What help costs `me`, given to `to`. Older realms need more of it.
    fn aid_cost(&self, e: &Event, to: usize) -> Vec<Amount> {
        let scale = 1.0 + 0.5 * self.civs[to].age.index() as f32;
        (e.kind.def().aid.iter())
            .map(|(r, a)| (*r, (a * scale / 5.0).round() * 5.0))
            .collect()
    }

    /// Whether `me` could send help to `to`, apart from the price.
    fn may_help(&self, c: usize, e: &Event, to: usize) -> bool {
        let (me, them) = (CivId(c as u16), CivId(to as u16));
        c != to
            && self.tick >= e.begins()
            && e.toll.get(&them.0).is_some_and(Toll::needs_help)
            && !self.civs[to].fallen
            && self.civs[c].met.contains(&them.0)
            && self.relation(me, them) != Relation::War
            // The same carts going to and fro help nobody.
            && !e.aid.contains(&(them.0, me.0))
    }

    pub(super) fn aid_views(&self, c: usize, e: &Event) -> Vec<AidView> {
        (e.toll.keys().map(|o| usize::from(*o)))
            .filter(|o| self.may_help(c, e, *o))
            .map(|o| AidView {
                to: CivId(o as u16),
                cost: self.aid_cost(e, o),
                sent: e.aid.contains(&(c as u16, o as u16)),
            })
            .collect()
    }

    /// Tells those who could help that somebody could use it.
    pub(super) fn neighbours_hear(&mut self, e: &Event) {
        for c in 0..self.civs.len() {
            if self.civs[c].fallen || self.civs[c].controller != Controller::Human {
                continue;
            }
            let Some(o) = e.toll.keys().map(|o| usize::from(*o)).find(|o| self.may_help(c, e, *o)) else {
                continue;
            };
            let text = format!(
                "{} is having trouble with {}. A few carts from you would be remembered.",
                self.civs[o].name,
                article(e.kind)
            );
            self.nag(CivId(c as u16), Nag::Neighbour, 200, NoticeKind::Info, text, Some(e.at));
        }
    }

    pub(crate) fn send_aid(&mut self, c: usize, hazard: u32, to: CivId) -> Result<(), CommandError> {
        let k = (self.nature.hazards.iter().position(|e| e.id == hazard)).ok_or(Er::Gone)?;
        let o = self.living(to).ok_or(Er::Gone)?;
        let me = CivId(c as u16);
        let e = &self.nature.hazards[k];
        if !self.may_help(c, e, o) || e.aid.contains(&(me.0, to.0)) {
            return Err(Er::NotNow);
        }
        if e.aid.iter().filter(|a| a.1 == to.0).count() >= HELPERS {
            return Err(Er::NoRoom);
        }
        let (cost, kind) = (self.aid_cost(e, o), e.kind);
        self.civs[c].pay(&cost)?;
        self.nature.hazards[k].aid.insert((me.0, to.0));
        // Help comes in handy whether or not there is a shelf for it.
        self.civs[o].refund(&cost, 1.0);
        self.feel(o, TempKind::HelpCame, 2 * TICKS_PER_DAY);
        self.fate(c).helped += 1;
        self.civs[c].life.prestige += 4;
        // Worth more than a gift of the same size: it came when it was needed.
        self.shift_opinion(to, me, 18.0);
        self.owe_favour(to, me);
        for x in 0..self.civs.len() {
            if x != c && x != o && self.relation(CivId(x as u16), to) == Relation::Allied {
                self.shift_opinion(CivId(x as u16), me, 4.0);
            }
        }
        let (mine, theirs) = (self.civs[c].name.clone(), self.civs[o].name.clone());
        let at = self.capital(to);
        let text = format!("Carts from {mine} roll in, with help and advice. The help is very welcome.");
        self.tell(to, NoticeKind::Good, text, at);
        self.tell(
            me,
            NoticeKind::Good,
            format!("Your carts have reached {theirs}. They wave."),
            at,
        );
        let text = format!("{mine} sent help to {theirs} during {}.", article(kind));
        self.chronicle(Some(me), ChronicleKind::Wild, text);
        Ok(())
    }

    // -- dilemmas --

    /// Whether what the wild wants to know still makes sense.
    pub(crate) fn wild_story_fits(&self, c: usize, d: Dilemma) -> bool {
        match d.legend() {
            // Stewards leave such things to whoever comes home.
            Some(l) => self.legend_free(l) && self.civs[c].controller != Controller::Steward,
            None if d == Dilemma::DamAcrossTheStream => self.dam_in_question(CivId(c as u16)).is_some(),
            None => self.wildness().is_some(),
        }
    }

    pub(crate) fn wild_story(&mut self, c: usize, d: Dilemma, option: u8) -> String {
        use Resource::*;
        let me = CivId(c as u16);
        let day = TICKS_PER_DAY;
        if let Some(l) = d.legend() {
            return self.meeting(c, d, l, option);
        }
        if d == Dilemma::DamAcrossTheStream && !self.beavers_of(me, option < 2) {
            self.civs[c].refund(crate::stories::price(d, option), 1.0);
            return "By the time anybody gets there, the beavers have moved on and taken the best sticks.".into();
        }
        match (d, option) {
            (Dilemma::MudBill, 0) => {
                self.feel(c, TempKind::RiverMud, 8 * day);
                "Eight cartloads out, and next year's bread in. The front door was collected by a man who said nothing."
                    .into()
            }
            (Dilemma::MudBill, 1) => {
                if self.nature.rng.chance(0.5) {
                    self.civs[c].gain(Gold, 70.0);
                    "In the sixth cartload there is a strongbox, and it is still strong: +70 gold.".into()
                } else {
                    "In the sixth cartload there is a boot. It is very old. It is a left one.".into()
                }
            }
            (Dilemma::MudBill, _) => {
                self.feel(c, TempKind::MudIndoors, 2 * day);
                "It does not rain for two weeks. The mud learns everybody's name.".into()
            }
            (Dilemma::GreenShoots, 0) => match self.plant_the_ash(me) {
                0 => "By the time the spades arrive, the wood has started without them.".into(),
                _ => "Children plant most of it, in rows that are straight at one end.".into(),
            },
            (Dilemma::GreenShoots, 1) => {
                self.berries_in_the_ash(me, 7);
                "Fireweed first, then brambles, then people with baskets and purple teeth.".into()
            }
            (Dilemma::GreenShoots, _) => "Nobody does anything, and something grows. It usually does.".into(),
            (Dilemma::ColdHearths, 0) => {
                self.feel(c, TempKind::WarmHearths, 2 * day);
                "Every chimney smokes. Somebody has knitted the hall a scarf.".into()
            }
            (Dilemma::ColdHearths, 1) => {
                self.add_culture(c, 50.0);
                "Four hundred verses, two engagements and one cow, all under the same roof: +50 culture.".into()
            }
            (Dilemma::ColdHearths, _) => {
                self.feel(c, TempKind::ThinCoats, 2 * day);
                "People wear everything they own. From behind, nobody can tell who is who.".into()
            }
            (Dilemma::DamAcrossTheStream, 0) => {
                "The miller moves his wheel four yards. The beavers move it back.".into()
            }
            (Dilemma::DamAcrossTheStream, 1) => {
                self.add_culture(c, 40.0);
                "The planks are inspected, gnawed to a better length, and accepted: +40 culture.".into()
            }
            (Dilemma::DamAcrossTheStream, _) => {
                self.civs[c].gain(Wood, 70.0);
                "It takes ten people all day. The beavers watch, then leave, and one of them shakes her head: +70 wood."
                    .into()
            }
            _ => "Time passes.".into(),
        }
    }

    fn meeting(&mut self, c: usize, d: Dilemma, l: Legend, option: u8) -> String {
        use Resource::*;
        let fate = match option {
            0 => LegendFate::Hunted,
            1 => LegendFate::Tamed,
            _ => LegendFate::Spared,
        };
        if !self.settle_legend(c, l, fate) {
            // Nobody pays for a meeting that did not happen.
            self.civs[c].refund(crate::stories::price(d, option), 1.0);
            return "The tracks end at somebody else's camp. They got there first, and are already telling it wrong."
                .into();
        }
        let civ = &mut self.civs[c];
        match (l, fate) {
            (Legend::LanternStag, LegendFate::Hunted) => {
                civ.gain(Gold, 240.0);
                "The antlers hang in the hall. They have stopped shining, and nobody likes to sit under them.".into()
            }
            (Legend::LanternStag, LegendFate::Tamed) => {
                "He follows the hay carts home, and at dusk he walks through the streets. The lamplighter has retired.".into()
            }
            (Legend::LanternStag, _) => {
                "You look at each other for a while. Then the wood is dark, and everyone walks home quietly, and writes a poem."
                    .into()
            }
            (Legend::GrandmotherMoss, LegendFate::Hunted) => {
                civ.gain(Food, 220.0);
                "It takes a day and most of the spears. The birch is planted on the green. It has not come into leaf.".into()
            }
            (Legend::GrandmotherMoss, LegendFate::Tamed) => {
                "She eats the honey, then the jar. In the morning the logs are stacked, by size, by somebody with claws.".into()
            }
            (Legend::GrandmotherMoss, _) => {
                "You go backwards, all of you, and wipe your feet. Some say their knees have been better ever since.".into()
            }
            (Legend::PaleWinter, LegendFate::Hunted) => {
                civ.gain(Gold, 200.0);
                "The pelt is as white as the first page of a book. The howling goes on for nine nights.".into()
            }
            (Legend::PaleWinter, LegendFate::Tamed) => {
                "She sleeps across the gate. Messengers have begun to arrive very fast indeed.".into()
            }
            (Legend::PaleWinter, _) => {
                "She gets up, shakes off the snow and goes. That winter the sheep are counted twice and none is missing.".into()
            }
            (Legend::TheAlderman, LegendFate::Hunted) => {
                civ.gain(Food, 300.0);
                "He feeds the realm for a week. The hedges miss him more than one would think.".into()
            }
            (Legend::TheAlderman, LegendFate::Tamed) => {
                "He is given a chain of office and a mud bath. Foundations are now dug in an afternoon, by nose.".into()
            }
            (Legend::TheAlderman, _) => {
                "The field is entered in the books as his. The turnips next to it have never been so large.".into()
            }
            (Legend::AuntieFathom, LegendFate::Hunted) => {
                civ.gain(Gold, 320.0);
                "The lamps burn bright all year. The ships' cats have gone ashore and will not say why.".into()
            }
            (Legend::AuntieFathom, LegendFate::Tamed) => {
                "It takes the whole choir and a tuba. She answers in a third part nobody had thought of, and stays.".into()
            }
            (Legend::AuntieFathom, _) => {
                "She blows once, like a very large kettle, and goes. The nets are full for reasons nobody can prove.".into()
            }
        }
    }
}
