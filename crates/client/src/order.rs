//! `GameClient.command` arguments to `Command`s, strictly: a missing, unknown or mistyped argument is an error.

use godot::prelude::*;
use hm_content::{Resource, *};
use hm_protocol::*;

type Parsed<T> = Result<T, String>;

struct Args<'a> {
    dict: &'a VarDictionary,
    used: usize,
}

impl Args<'_> {
    /// `None` when absent or null.
    fn find(&mut self, key: &str) -> Option<Variant> {
        let value = self.dict.get(key)?;
        self.used += 1;
        (!value.is_nil()).then_some(value)
    }
    fn raw(&mut self, key: &str) -> Parsed<Variant> {
        self.find(key).ok_or_else(|| format!("\"{key}\" is missing"))
    }
    fn get<T: FromGodot>(&mut self, key: &str) -> Parsed<T> {
        typed(key, &self.raw(key)?)
    }
    fn int<T: TryFrom<i64>>(&mut self, key: &str) -> Parsed<T> {
        int(key, &self.raw(key)?)
    }
    fn kind<T>(&mut self, key: &str, from_id: fn(&str) -> Option<T>) -> Parsed<T> {
        kind(key, &self.raw(key)?, from_id)
    }
    fn pos(&mut self, key: &str) -> Parsed<Pos> {
        position(key, &self.raw(key)?)
    }
    fn tile(&mut self, key: &str) -> Parsed<TilePos> {
        tile(key, &self.raw(key)?)
    }
    fn tiles(&mut self, key: &str) -> Parsed<Vec<TilePos>> {
        let list: AnyArray = self.get(key)?;
        list.iter_shared().map(|v| tile(key, &v)).collect()
    }
    fn kinds<T>(&mut self, key: &str, from_id: fn(&str) -> Option<T>) -> Parsed<Vec<T>> {
        let list = self.raw(key)?;
        if list.get_type() == VariantType::PACKED_STRING_ARRAY {
            let packed: PackedStringArray = list.to();
            return packed
                .as_slice()
                .iter()
                .map(|s| kind(key, &s.to_variant(), from_id))
                .collect();
        }
        let list: AnyArray = typed(key, &list)?;
        list.iter_shared().map(|v| kind(key, &v, from_id)).collect()
    }
    fn units(&mut self) -> Parsed<Vec<UnitId>> {
        self.ids("units")
    }
    fn ids(&mut self, key: &str) -> Parsed<Vec<UnitId>> {
        let list = self.raw(key)?;
        if list.get_type() == VariantType::PACKED_INT32_ARRAY {
            let packed: PackedInt32Array = list.to();
            return packed
                .as_slice()
                .iter()
                .map(|i| int(key, &i.to_variant()).map(UnitId))
                .collect();
        }
        let list: AnyArray = typed(key, &list)?;
        list.iter_shared().map(|v| int(key, &v).map(UnitId)).collect()
    }
    fn people(&mut self, key: &str) -> Parsed<Vec<PersonId>> {
        Ok(self.ids(key)?.into_iter().map(|u| PersonId(u.0)).collect())
    }
    fn person(&mut self, key: &str) -> Parsed<PersonId> {
        self.int(key).map(PersonId)
    }
    fn building(&mut self, key: &str) -> Parsed<BuildingId> {
        self.int(key).map(BuildingId)
    }
    fn unit(&mut self, key: &str) -> Parsed<UnitId> {
        self.int(key).map(UnitId)
    }
    fn civ(&mut self, key: &str) -> Parsed<CivId> {
        self.int(key).map(CivId)
    }
}

fn typed<T: FromGodot>(key: &str, v: &Variant) -> Parsed<T> {
    v.try_to()
        .map_err(|_| format!("\"{key}\" has the wrong type: {:?} {v}", v.get_type()))
}

fn int<T: TryFrom<i64>>(key: &str, v: &Variant) -> Parsed<T> {
    typed::<i64>(key, v)?
        .try_into()
        .map_err(|_| format!("\"{key}\" is out of range: {v}"))
}

fn text(key: &str, v: &Variant) -> Parsed<String> {
    match v.try_to::<StringName>() {
        Ok(s) => Ok(s.to_string()),
        Err(_) => typed(key, v),
    }
}

fn kind<T>(key: &str, v: &Variant, from_id: fn(&str) -> Option<T>) -> Parsed<T> {
    let id = text(key, v)?;
    from_id(&id).ok_or_else(|| format!("\"{key}\" cannot be \"{id}\""))
}

fn position(key: &str, v: &Variant) -> Parsed<Pos> {
    let p: Vector2 = typed(key, v)?;
    if !p.is_finite() {
        return Err(format!("\"{key}\" is not a place: {p}"));
    }
    Ok(Pos::new(p.x, p.y))
}

fn tile(key: &str, v: &Variant) -> Parsed<TilePos> {
    let p: Vector2i = typed(key, v)?;
    match (p.x.try_into(), p.y.try_into()) {
        (Ok(x), Ok(y)) => Ok(TilePos::new(x, y)),
        _ => Err(format!("\"{key}\" is off the map: {p}")),
    }
}

fn stance(id: &str) -> Option<Stance> {
    Some(match id {
        "aggressive" => Stance::Aggressive,
        "defensive" => Stance::Defensive,
        "hold_ground" => Stance::HoldGround,
        _ => return None,
    })
}

fn goods(args: &mut Args, key: &str) -> Parsed<Vec<(Resource, u32)>> {
    let Some(dict) = args.find(key) else {
        return Ok(Vec::new());
    };
    let dict: VarDictionary = typed(key, &dict)?;
    dict.iter_shared()
        .map(|(res, n)| Ok((kind(key, &res, Resource::from_id)?, int(key, &n)?)))
        .collect()
}

fn deal(v: &Variant) -> Parsed<Deal> {
    let dict: VarDictionary = typed("deal", v)?;
    let mut args = Args { dict: &dict, used: 0 };
    let name = text("type", &args.raw("type")?)?;
    if name == "relic" {
        let deal = Deal::Relic {
            relic: args.kind("relic", Relic::from_id)?,
            gold: args.int("gold")?,
        };
        finish(&args)?;
        return Ok(deal);
    }
    let (give, take) = (goods(&mut args, "give")?, goods(&mut args, "take")?);
    finish(&args)?;
    if name == "exchange" {
        return Ok(Deal::Exchange { give, take });
    }
    if !give.is_empty() || !take.is_empty() {
        return Err(format!("a \"{name}\" deal has no goods"));
    }
    Ok(match name.as_str() {
        "peace" => Deal::Peace,
        "non_aggression" => Deal::NonAggression,
        "trade_pact" => Deal::TradePact,
        "alliance" => Deal::Alliance,
        _ => return Err(format!("\"type\" cannot be \"{name}\"")),
    })
}

fn finish(args: &Args) -> Parsed<()> {
    if args.used < args.dict.len() {
        return Err(format!("there are arguments it does not take in {}", args.dict));
    }
    Ok(())
}

pub fn parse(name: &str, dict: &VarDictionary) -> Parsed<Command> {
    let mut args = Args { dict, used: 0 };
    let a = &mut args;
    let command = match name {
        "build" => Command::Build {
            kind: a.kind("kind", BuildingKind::from_id)?,
            at: a.tile("at")?,
        },
        "build_road" => Command::BuildRoad {
            tiles: a.tiles("tiles")?,
        },
        "remove_road" => Command::RemoveRoad {
            tiles: a.tiles("tiles")?,
        },
        "build_wall" => Command::BuildWall {
            tiles: a.tiles("tiles")?,
        },
        "demolish" => Command::Demolish {
            building: a.building("building")?,
        },
        "set_paused" => Command::SetPaused {
            building: a.building("building")?,
            paused: a.get("paused")?,
        },
        "set_workers" => Command::SetWorkers {
            building: a.building("building")?,
            workers: a.find("workers").map(|v| int("workers", &v)).transpose()?,
        },
        "set_priority" => Command::SetPriority {
            building: a.building("building")?,
            priority: a.int("priority")?,
        },
        "repair" => Command::Repair {
            building: a.building("building")?,
        },
        "train" => Command::Train {
            building: a.building("building")?,
            unit: a.kind("unit", UnitKind::from_id)?,
        },
        "cancel_train" => Command::CancelTrain {
            building: a.building("building")?,
            index: a.int("index")?,
        },
        "set_rally" => Command::SetRally {
            building: a.building("building")?,
            at: a.find("at").map(|v| position("at", &v)).transpose()?,
        },
        "move" => Command::Move {
            units: a.units()?,
            to: a.pos("to")?,
            attack: a.get("attack")?,
        },
        "attack_unit" => Command::AttackUnit {
            units: a.units()?,
            target: a.unit("target")?,
        },
        "attack_building" => Command::AttackBuilding {
            units: a.units()?,
            target: a.building("target")?,
        },
        "stop" => Command::Stop { units: a.units()? },
        "set_stance" => Command::SetStance {
            units: a.units()?,
            stance: a.kind("stance", stance)?,
        },
        "auto_explore" => Command::AutoExplore {
            units: a.units()?,
            on: a.get("on")?,
        },
        "found_town" => Command::FoundTown { unit: a.unit("unit")? },
        "disband" => Command::Disband { units: a.units()? },
        "embark" => Command::Embark {
            units: a.units()?,
            ship: a.unit("ship")?,
        },
        "disembark" => Command::Disembark {
            ships: a.ids("ships")?,
            at: a.pos("at")?,
            only: a.find("only").map(|v| int("only", &v).map(UnitId)).transpose()?,
        },
        "research" => Command::Research {
            tech: a.kind("tech", Tech::from_id)?,
        },
        "queue_research" => Command::QueueResearch {
            techs: a.kinds("techs", Tech::from_id)?,
        },
        "set_policy" => Command::SetPolicy {
            slot: a.int("slot")?,
            policy: a
                .find("policy")
                .map(|v| kind("policy", &v, Policy::from_id))
                .transpose()?,
        },
        "set_taxes" => Command::SetTaxes {
            rate: a.kind("rate", TaxRate::from_id)?,
        },
        "hold_festival" => Command::HoldFestival,
        "answer_dilemma" => Command::AnswerDilemma {
            dilemma: a.kind("dilemma", Dilemma::from_id)?,
            option: a.int("option")?,
        },
        "rename_town" => Command::RenameTown {
            town: a.building("town")?,
            name: a.get("name")?,
        },
        "hire_governor" => Command::HireGovernor {
            choice: a.int("choice")?,
        },
        "assign_governor" => Command::AssignGovernor {
            governor: a.int("governor")?,
            town: a.find("town").map(|v| int("town", &v).map(BuildingId)).transpose()?,
        },
        "dismiss_governor" => Command::DismissGovernor {
            governor: a.int("governor")?,
        },
        "answer_plea" => Command::AnswerPlea {
            governor: a.int("governor")?,
            grant: a.get("grant")?,
        },
        "set_focus" => Command::SetFocus {
            town: a.building("town")?,
            focus: a.kind("focus", Focus::from_id)?,
        },
        "upgrade_hall" => Command::UpgradeHall {
            town: a.building("town")?,
        },
        "start_project" => Command::StartProject {
            town: a.building("town")?,
            project: a.kind("project", Project::from_id)?,
        },
        "cancel_project" => Command::CancelProject {
            town: a.building("town")?,
        },
        "market_trade" => Command::MarketTrade {
            resource: a.kind("resource", Resource::from_id)?,
            amount: a.int("amount")?,
        },
        "create_route" => Command::CreateRoute {
            caravan: a.unit("caravan")?,
            from: a.building("from")?,
            to: a.building("to")?,
        },
        "cancel_route" => Command::CancelRoute {
            route: a.int("route").map(RouteId)?,
        },
        "propose" => Command::Propose {
            to: a.civ("to")?,
            deal: deal(&a.raw("deal")?)?,
        },
        "respond" => Command::Respond {
            offer: a.int("offer").map(OfferId)?,
            accept: a.get("accept")?,
        },
        "declare_war" => Command::DeclareWar { on: a.civ("on")? },
        "break_pact" => Command::BreakPact { with: a.civ("with")? },
        "send_gift" => Command::SendGift {
            to: a.civ("to")?,
            resource: a.kind("resource", Resource::from_id)?,
            amount: a.int("amount")?,
        },
        "found_faith" => Command::FoundFaith {
            faith: a.kind("faith", Faith::from_id)?,
            tenets: (a.kinds("tenets", Tenet::from_id)?.try_into())
                .map_err(|_| format!("a faith has {TENETS} tenets"))?,
        },
        "set_faith_stance" => Command::SetFaithStance {
            stance: a.kind("stance", FaithStance::from_id)?,
        },
        "hire_agent" => Command::HireAgent,
        "send_agent" => Command::SendAgent {
            agent: a.int("agent")?,
            town: a.building("town")?,
            mission: a.kind("mission", Mission::from_id)?,
        },
        "recall_agent" => Command::RecallAgent { agent: a.int("agent")? },
        "ransom_agent" => Command::RansomAgent { agent: a.int("agent")? },
        "free_captive" => Command::FreeCaptive { agent: a.int("agent")? },
        "follow" => Command::Follow {
            person: a.int("person").map(PersonId)?,
            on: a.get("on")?,
        },
        "send_aid" => Command::SendAid {
            hazard: a.int("hazard")?,
            to: CivId(a.int("to")?),
        },
        "hire_hero" => Command::HireHero,
        "turn_away_hero" => Command::TurnAwayHero,
        "retire_hero" => Command::RetireHero {
            hero: a.person("hero")?,
        },
        "learn_knack" => Command::LearnKnack {
            hero: a.person("hero")?,
            second: a.get("second")?,
        },
        "carry_relic" => Command::CarryRelic {
            relic: a.kind("relic", Relic::from_id)?,
            hero: a.find("hero").map(|v| int("hero", &v).map(PersonId)).transpose()?,
        },
        "show_relic" => Command::ShowRelic {
            relic: a.kind("relic", Relic::from_id)?,
            building: a.building("building")?,
        },
        "give_relic" => Command::GiveRelic {
            relic: a.kind("relic", Relic::from_id)?,
            to: a.civ("to")?,
        },
        "lead_squad" => Command::LeadSquad {
            hero: a.person("hero")?,
            unit: a.find("unit").map(|v| int("unit", &v).map(UnitId)).transpose()?,
        },
        "send_expedition" => Command::SendExpedition {
            quest: a.kind("quest", Quest::from_id)?,
            site: a.find("site").map(|v| int("site", &v)).transpose()?,
            heroes: a.people("heroes")?,
            kit: a.kinds("kit", Kit::from_id)?,
            open: a.get("open")?,
        },
        "join_expedition" => Command::JoinExpedition {
            trip: a.int("trip")?,
            heroes: a.people("heroes")?,
        },
        "decide_expedition" => Command::DecideExpedition {
            trip: a.int("trip")?,
            step: a.int("step")?,
            choice: a.int("choice")?,
        },
        "recall_expedition" => Command::RecallExpedition { trip: a.int("trip")? },
        _ => return Err("there is no such command".into()),
    };
    finish(&args)?;
    Ok(command)
}

/// The name `parse` knows a command by.
pub fn name(command: &Command) -> &'static str {
    match command {
        Command::Build { .. } => "build",
        Command::BuildRoad { .. } => "build_road",
        Command::RemoveRoad { .. } => "remove_road",
        Command::BuildWall { .. } => "build_wall",
        Command::Demolish { .. } => "demolish",
        Command::SetPaused { .. } => "set_paused",
        Command::SetWorkers { .. } => "set_workers",
        Command::SetPriority { .. } => "set_priority",
        Command::Repair { .. } => "repair",
        Command::Train { .. } => "train",
        Command::CancelTrain { .. } => "cancel_train",
        Command::SetRally { .. } => "set_rally",
        Command::Move { .. } => "move",
        Command::AttackUnit { .. } => "attack_unit",
        Command::AttackBuilding { .. } => "attack_building",
        Command::Stop { .. } => "stop",
        Command::SetStance { .. } => "set_stance",
        Command::AutoExplore { .. } => "auto_explore",
        Command::FoundTown { .. } => "found_town",
        Command::Disband { .. } => "disband",
        Command::Embark { .. } => "embark",
        Command::Disembark { .. } => "disembark",
        Command::Research { .. } => "research",
        Command::QueueResearch { .. } => "queue_research",
        Command::SetPolicy { .. } => "set_policy",
        Command::SetTaxes { .. } => "set_taxes",
        Command::HoldFestival => "hold_festival",
        Command::AnswerDilemma { .. } => "answer_dilemma",
        Command::RenameTown { .. } => "rename_town",
        Command::HireGovernor { .. } => "hire_governor",
        Command::AssignGovernor { .. } => "assign_governor",
        Command::DismissGovernor { .. } => "dismiss_governor",
        Command::AnswerPlea { .. } => "answer_plea",
        Command::SetFocus { .. } => "set_focus",
        Command::UpgradeHall { .. } => "upgrade_hall",
        Command::StartProject { .. } => "start_project",
        Command::CancelProject { .. } => "cancel_project",
        Command::MarketTrade { .. } => "market_trade",
        Command::CreateRoute { .. } => "create_route",
        Command::CancelRoute { .. } => "cancel_route",
        Command::Propose { .. } => "propose",
        Command::Respond { .. } => "respond",
        Command::DeclareWar { .. } => "declare_war",
        Command::BreakPact { .. } => "break_pact",
        Command::SendGift { .. } => "send_gift",
        Command::FoundFaith { .. } => "found_faith",
        Command::SetFaithStance { .. } => "set_faith_stance",
        Command::HireAgent => "hire_agent",
        Command::SendAgent { .. } => "send_agent",
        Command::RecallAgent { .. } => "recall_agent",
        Command::RansomAgent { .. } => "ransom_agent",
        Command::FreeCaptive { .. } => "free_captive",
        Command::Follow { .. } => "follow",
        Command::SendAid { .. } => "send_aid",
        Command::HireHero => "hire_hero",
        Command::TurnAwayHero => "turn_away_hero",
        Command::RetireHero { .. } => "retire_hero",
        Command::LearnKnack { .. } => "learn_knack",
        Command::CarryRelic { .. } => "carry_relic",
        Command::ShowRelic { .. } => "show_relic",
        Command::GiveRelic { .. } => "give_relic",
        Command::LeadSquad { .. } => "lead_squad",
        Command::SendExpedition { .. } => "send_expedition",
        Command::JoinExpedition { .. } => "join_expedition",
        Command::DecideExpedition { .. } => "decide_expedition",
        Command::RecallExpedition { .. } => "recall_expedition",
    }
}
