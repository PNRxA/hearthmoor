//! Neighbours in need, and the answers to what the wild asks.

use super::hazards::{Event, Toll};
use super::*;
use CommandError as Er;
use hm_words::say;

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
            let text = say!(
                "{name} is in trouble: {danger}. A few carts from you would be remembered.",
                name = self.civs[o].name,
                danger = e.kind.word()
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
        let text = say!(
            "Carts from {mine} roll in, with help and advice. The help is very welcome.",
            mine
        );
        self.tell(to, NoticeKind::Good, text, at);
        self.tell(
            me,
            NoticeKind::Good,
            say!("Your carts have reached {theirs}. They wave.", theirs),
            at,
        );
        let text = say!(
            "{mine} sent help to {theirs} in time of need: {danger}.",
            mine,
            theirs,
            danger = kind.word()
        );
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
            return say!("By the time anybody gets there, the beavers have moved on and taken the best sticks.");
        }
        match (d, option) {
            (Dilemma::MudBill, 0) => {
                self.feel(c, TempKind::RiverMud, 8 * day);
                say!(
                    "Eight cartloads out, and next year's bread in. The front door was collected by a man who said nothing."
                )
            }
            (Dilemma::MudBill, 1) => {
                if self.nature.rng.chance(0.5) {
                    self.civs[c].gain(Gold, 70.0);
                    say!("In the sixth cartload there is a strongbox, and it is still strong: +70 gold.")
                } else {
                    say!("In the sixth cartload there is a boot. It is very old. It is a left one.")
                }
            }
            (Dilemma::MudBill, _) => {
                self.feel(c, TempKind::MudIndoors, 2 * day);
                say!("It does not rain for two weeks. The mud learns everybody's name.")
            }
            (Dilemma::GreenShoots, 0) => match self.plant_the_ash(me) {
                0 => say!("By the time the spades arrive, the wood has started without them."),
                _ => say!("Children plant most of it, in rows that are straight at one end."),
            },
            (Dilemma::GreenShoots, 1) => {
                self.berries_in_the_ash(me, 7);
                say!("Fireweed first, then brambles, then people with baskets and purple teeth.")
            }
            (Dilemma::GreenShoots, _) => say!("Nobody does anything, and something grows. It usually does."),
            (Dilemma::ColdHearths, 0) => {
                self.feel(c, TempKind::WarmHearths, 2 * day);
                say!("Every chimney smokes. Somebody has knitted the hall a scarf.")
            }
            (Dilemma::ColdHearths, 1) => {
                self.add_culture(c, 50.0);
                say!("Four hundred verses, two engagements and one cow, all under the same roof: +50 culture.")
            }
            (Dilemma::ColdHearths, _) => {
                self.feel(c, TempKind::ThinCoats, 2 * day);
                say!("People wear everything they own. From behind, nobody can tell who is who.")
            }
            (Dilemma::DamAcrossTheStream, 0) => {
                say!("The miller moves his wheel four yards. The beavers move it back.")
            }
            (Dilemma::DamAcrossTheStream, 1) => {
                self.add_culture(c, 40.0);
                say!("The planks are inspected, gnawed to a better length, and accepted: +40 culture.")
            }
            (Dilemma::DamAcrossTheStream, _) => {
                self.civs[c].gain(Wood, 70.0);
                say!(
                    "It takes ten people all day. The beavers watch, then leave, and one of them shakes her head: +70 wood."
                )
            }
            _ => say!("Time passes."),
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
            return say!(
                "The tracks end at somebody else's camp. They got there first, and are already telling it wrong."
            );
        }
        let civ = &mut self.civs[c];
        match (l, fate) {
            (Legend::LanternStag, LegendFate::Hunted) => {
                civ.gain(Gold, 240.0);
                say!("The antlers hang in the hall. They have stopped shining, and nobody likes to sit under them.")
            }
            (Legend::LanternStag, LegendFate::Tamed) => {
                say!(
                    "He follows the hay carts home, and at dusk he walks through the streets. The lamplighter has retired."
                )
            }
            (Legend::LanternStag, _) => {
                say!(
                    "You look at each other for a while. Then the wood is dark, and everyone walks home quietly, and writes a poem."
                )
            }
            (Legend::GrandmotherMoss, LegendFate::Hunted) => {
                civ.gain(Food, 220.0);
                say!(
                    "It takes a day and most of the spears. The birch is planted on the green. It has not come into leaf."
                )
            }
            (Legend::GrandmotherMoss, LegendFate::Tamed) => {
                say!(
                    "She eats the honey, then the jar. In the morning the logs are stacked, by size, by somebody with claws."
                )
            }
            (Legend::GrandmotherMoss, _) => {
                say!(
                    "You go backwards, all of you, and wipe your feet. Some say their knees have been better ever since."
                )
            }
            (Legend::PaleWinter, LegendFate::Hunted) => {
                civ.gain(Gold, 200.0);
                say!("The pelt is as white as the first page of a book. The howling goes on for nine nights.")
            }
            (Legend::PaleWinter, LegendFate::Tamed) => {
                say!("She sleeps across the gate. Messengers have begun to arrive very fast indeed.")
            }
            (Legend::PaleWinter, _) => {
                say!(
                    "She gets up, shakes off the snow and goes. That winter the sheep are counted twice and none is missing."
                )
            }
            (Legend::TheAlderman, LegendFate::Hunted) => {
                civ.gain(Food, 300.0);
                say!("He feeds the realm for a week. The hedges miss him more than one would think.")
            }
            (Legend::TheAlderman, LegendFate::Tamed) => {
                say!("He is given a chain of office and a mud bath. Foundations are now dug in an afternoon, by nose.")
            }
            (Legend::TheAlderman, _) => {
                say!("The field is entered in the books as his. The turnips next to it have never been so large.")
            }
            (Legend::AuntieFathom, LegendFate::Hunted) => {
                civ.gain(Gold, 320.0);
                say!("The lamps burn bright all year. The ships' cats have gone ashore and will not say why.")
            }
            (Legend::AuntieFathom, LegendFate::Tamed) => {
                say!(
                    "It takes the whole choir and a tuba. She answers in a third part nobody had thought of, and stays."
                )
            }
            (Legend::AuntieFathom, _) => {
                say!(
                    "She blows once, like a very large kettle, and goes. The nets are full for reasons nobody can prove."
                )
            }
        }
    }
}
