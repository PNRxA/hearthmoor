use crate::*;
use CommandError as Er;

impl Sim {
    /// Carries out an order from whoever rules `civ`. Everything in it is checked; nothing is trusted.
    pub fn command(&mut self, civ: CivId, cmd: &Command) -> Result<(), CommandError> {
        assert_eq!(
            self.book,
            book::fingerprint(),
            "another book is open than the one of this world"
        );
        let c = self.living(civ).ok_or(Er::NotYours)?;
        match cmd {
            Command::Build { kind, at } => self.build(civ, *kind, *at),
            Command::BuildRoad { tiles } => self.build_road(civ, tiles),
            Command::RemoveRoad { tiles } => self.remove_road(civ, tiles),
            Command::BuildWall { tiles } => self.build_wall(civ, tiles),
            Command::Demolish { building } => self.demolish(civ, *building),
            Command::SetPaused { building, paused } => {
                self.edit(civ, *building, |b| b.paused = *paused)?;
                Ok(())
            }
            Command::SetWorkers { building, workers } => {
                let max = self.own_building(civ, *building)?.def().workers;
                if max == 0 || workers.is_some_and(|w| u32::from(w) > max) {
                    return Err(Er::Invalid);
                }
                self.edit(civ, *building, |b| b.wanted = *workers)
            }
            Command::SetPriority { building, priority } => {
                if *priority > 2 {
                    return Err(Er::Invalid);
                }
                self.edit(civ, *building, |b| b.priority = *priority)
            }
            Command::Repair { building } => self.repair(civ, *building),
            Command::Train { building, unit } => self.train(civ, *building, *unit),
            Command::CancelTrain { building, index } => self.cancel_train(civ, *building, *index),
            Command::SetRally { building, at } => {
                if self.own_building(civ, *building)?.def().trains.is_empty() {
                    return Err(Er::Invalid);
                }
                let at = match at {
                    Some(p) => Some(self.on_map(*p).ok_or(Er::Invalid)?),
                    None => None,
                };
                self.edit(civ, *building, |b| b.rally = at)
            }

            Command::Move { units, to, attack } => self.order_move(civ, units, *to, *attack),
            Command::AttackUnit { units, target } => self.order_attack(civ, units, Target::Unit(*target)),
            Command::AttackBuilding { units, target } => self.order_attack(civ, units, Target::Building(*target)),
            Command::Stop { units } => self.order_stop(civ, units),
            Command::SetStance { units, stance } => self.set_stance(civ, units, *stance),
            Command::AutoExplore { units, on } => self.auto_explore(civ, units, *on),
            Command::FoundTown { unit } => self.found_town(civ, *unit),
            Command::Disband { units } => self.disband(civ, units),
            Command::Embark { units, ship } => self.embark(civ, units, *ship),
            Command::Disembark { ships, at, only } => self.disembark(civ, ships, *at, *only),

            Command::Research { tech } => self.research(c, *tech),
            Command::QueueResearch { techs } => self.queue_research(c, techs),
            Command::SetPolicy { slot, policy } => self.set_policy(c, *slot, *policy),
            Command::SetTaxes { rate } => {
                self.civs[c].taxes = *rate;
                Ok(())
            }
            Command::HoldFestival => self.hold_festival(c),
            Command::AnswerDilemma { dilemma, option } => self.answer_dilemma(c, *dilemma, *option),
            Command::RenameTown { town, name } => {
                if !self.own_building(civ, *town)?.is_town() {
                    return Err(Er::Invalid);
                }
                let clean: String = name.chars().filter(|c| !c.is_control()).take(MAX_NAME_LEN).collect();
                let clean = clean.trim().to_string();
                if clean.is_empty() {
                    return Err(Er::Invalid);
                }
                self.edit(civ, *town, |b| b.name = Some(clean))
            }

            Command::HireGovernor { choice } => self.hire_governor(c, *choice),
            Command::AssignGovernor { governor, town } => self.assign_governor(c, *governor, *town),
            Command::DismissGovernor { governor } => self.dismiss_governor(c, *governor),
            Command::AnswerPlea { governor, grant } => self.answer_plea(c, *governor, *grant),
            Command::SetFocus { town, focus } => self.set_focus(c, *town, *focus),
            Command::UpgradeHall { town } => self.start_work(c, *town, TownWork::Hall),
            Command::StartProject { town, project } => self.start_work(c, *town, TownWork::Project(*project)),
            Command::CancelProject { town } => self.cancel_work(c, *town),

            Command::MarketTrade { resource, amount } => self.market_trade(civ, *resource, *amount),
            Command::CreateRoute { caravan, from, to } => self.create_route(civ, *caravan, *from, *to),
            Command::CancelRoute { route } => self.cancel_route(civ, *route),

            Command::Propose { to, deal } => self.propose(civ, *to, deal),
            Command::Respond { offer, accept } => self.respond(civ, *offer, *accept),
            Command::DeclareWar { on } => self.declare_war(civ, *on),
            Command::BreakPact { with } => self.break_pact(civ, *with),
            Command::SendGift { to, resource, amount } => self.send_gift(civ, *to, *resource, *amount),

            Command::FoundFaith { faith, tenets } => self.found_faith(c, *faith, *tenets),
            Command::SetFaithStance { stance } => self.set_faith_stance(c, *stance),
            Command::HireAgent => self.hire_agent(c),
            Command::SendAgent { agent, town, mission } => self.send_agent(c, *agent, *town, *mission),
            Command::RecallAgent { agent } => self.recall_agent(c, *agent),
            Command::RansomAgent { agent } => self.ransom_agent(c, *agent),
            Command::FreeCaptive { agent } => self.free_captive(c, *agent),
            Command::Follow { person, on } => self.follow(c, *person, *on),
            Command::SendAid { hazard, to } => self.send_aid(c, *hazard, *to),
            Command::HireHero => self.hire_hero(civ),
            Command::TurnAwayHero => self.turn_away_hero(civ),
            Command::RetireHero { hero } => self.retire_hero(civ, *hero),
            Command::LearnKnack { hero, second } => self.learn_knack(civ, *hero, *second),
            Command::CarryRelic { relic, hero } => self.carry_relic(civ, *relic, *hero),
            Command::ShowRelic { relic, building } => self.show_relic(civ, *relic, *building),
            Command::GiveRelic { relic, to } => self.give_relic(civ, *relic, *to),
            Command::LeadSquad { hero, unit } => self.lead_squad(civ, *hero, *unit),
            Command::SendExpedition {
                quest,
                site,
                heroes,
                kit,
                open,
            } => self.send_expedition(civ, *quest, *site, heroes, kit, *open),
            Command::JoinExpedition { trip, heroes } => self.join_expedition(civ, *trip, heroes),
            Command::DecideExpedition { trip, step, choice } => self.decide_expedition(civ, *trip, *step, *choice),
            Command::RecallExpedition { trip } => self.recall_expedition(civ, *trip),
        }
    }

    fn edit(&mut self, civ: CivId, id: BuildingId, f: impl FnOnce(&mut Building)) -> Result<(), CommandError> {
        self.own_building(civ, id)?;
        if let Some(b) = self.buildings.get_mut(id.0) {
            f(b);
        }
        Ok(())
    }
}
