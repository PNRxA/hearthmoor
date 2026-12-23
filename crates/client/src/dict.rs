//! Protocol views as Godot dictionaries, field for field. Missing values are `null`.

use godot::prelude::*;
use hm_content::{Resource, *};
use hm_protocol::*;

/// A message in the language of the player, see `hm_words`.
pub fn shown(text: &str) -> GString {
    GString::from(&hm_words::told(text))
}

/// Lists of texts from the tables of the game.
pub fn texts(all: &[&str]) -> Array<GString> {
    (all.iter().map(|t| shown(&hm_words::known(t, &[])))).collect()
}

/// How `dict_of` hands over a value: text is put into the language of the player, whichever message it is.
pub struct Hand<'a, T>(pub &'a T);
pub trait HandText {
    fn hand(&self) -> Variant;
}
impl HandText for Hand<'_, String> {
    fn hand(&self) -> Variant {
        shown(self.0).to_variant()
    }
}
impl HandText for Hand<'_, Option<String>> {
    fn hand(&self) -> Variant {
        self.0.as_deref().map_or_else(Variant::nil, |t| shown(t).to_variant())
    }
}
pub trait HandAny {
    fn hand(&self) -> Variant;
}
impl<T: ToGodot> HandAny for &Hand<'_, T> {
    fn hand(&self) -> Variant {
        self.0.to_variant()
    }
}

/// Builds a `VarDictionary` from anything Godot understands. Text that is a message becomes words.
macro_rules! dict_of {
    ($($key:literal: $value:expr),* $(,)?) => {{
        let mut d = ::godot::builtin::VarDictionary::new();
        $( {
            #[allow(unused_imports)]
            use $crate::dict::{HandAny as _, HandText as _};
            d.set($key, &(&$crate::dict::Hand(&$value)).hand());
        } )*
        d
    }};
}
pub(crate) use dict_of;

pub fn or_null<T: ToGodot>(value: Option<T>) -> Variant {
    value.map_or_else(Variant::nil, |v| v.to_variant())
}

pub fn strings<'a>(items: impl IntoIterator<Item = &'a str>) -> Array<GString> {
    items.into_iter().map(shown).collect()
}

pub fn dicts(items: impl IntoIterator<Item = VarDictionary>) -> Array<VarDictionary> {
    items.into_iter().collect()
}

/// What laws, faiths and discoveries do: `{text, good}`.
pub fn effects(all: impl IntoIterator<Item = Effect>) -> Array<VarDictionary> {
    dicts((all.into_iter()).map(|e| dict_of! { "text": e.describe(), "good": e.is_good() }))
}

pub fn tile(t: TilePos) -> Vector2i {
    Vector2i::new(t.x.into(), t.y.into())
}

pub fn pos(p: Pos) -> Vector2 {
    Vector2::new(p.x, p.y)
}

/// Amounts keyed by resource id.
pub fn amounts<T: ToGodot + Copy>(items: &[(Resource, T)]) -> VarDictionary {
    let mut d = VarDictionary::new();
    for (r, v) in items {
        d.set(r.id(), &v.to_variant());
    }
    d
}

/// A vector indexed by `Resource::index()`, keyed by id. Always has every resource.
fn per_resource(values: &[f32]) -> VarDictionary {
    let mut d = VarDictionary::new();
    for r in Resource::ALL {
        d.set(r.id(), &values.get(r.index()).copied().unwrap_or(0.0).to_variant());
    }
    d
}

fn pairs<T: ToGodot>(items: &[(String, T)]) -> VarArray {
    let pair = |(label, v): &(String, T)| -> Variant {
        let pair: VarArray = [shown(label).to_variant(), v.to_variant()].into_iter().collect();
        pair.to_variant()
    };
    items.iter().map(pair).collect()
}

fn score(s: &ScoreCard) -> VarDictionary {
    dict_of! {
        "people": s.people, "land": s.land, "knowledge": s.knowledge, "culture": s.culture,
        "wealth": s.wealth, "might": s.might, "wonders": s.wonders, "prestige": s.prestige, "total": s.total(),
    }
}

fn deal(deal: &Deal) -> VarDictionary {
    if let Deal::Relic { relic, gold } = deal {
        return dict_of! { "type": "relic", "relic": relic.id(), "gold": *gold };
    }
    let (kind, give, take): (_, &[_], &[_]) = match deal {
        Deal::Peace => ("peace", &[], &[]),
        Deal::NonAggression => ("non_aggression", &[], &[]),
        Deal::TradePact => ("trade_pact", &[], &[]),
        Deal::Alliance => ("alliance", &[], &[]),
        Deal::Exchange { give, take } => ("exchange", give, take),
        Deal::Relic { .. } => ("relic", &[], &[]),
    };
    dict_of! { "type": kind, "give": amounts(give), "take": amounts(take) }
}

pub fn own(o: &OwnCiv) -> VarDictionary {
    let routes = o.routes.iter().map(|r| {
        dict_of! {
            "id": r.id.0, "caravan": r.caravan.0, "from": r.from.0, "to": r.to.0,
            "label": r.label, "gold_per_minute": r.gold_per_minute, "by_sea": r.by_sea,
        }
    });
    let offers = o.offers.iter().map(|f| {
        dict_of! {
            "id": f.id.0, "from": f.from.0, "to": f.to.0, "deal": deal(&f.deal), "ticks_left": f.ticks_left,
        }
    });
    let objectives = o.objectives.iter().map(|g| {
        dict_of! {
            "id": g.id, "title": g.title, "hint": g.hint, "progress": g.progress, "goal": g.goal, "reward": g.reward,
        }
    });
    let dilemma = o
        .dilemma
        .map(|d| dict_of! { "dilemma": d.dilemma.id(), "ticks_left": d.ticks_left });
    let policies: VarArray = o.policies.iter().map(|p| or_null(p.map(Policy::id))).collect();
    dict_of! {
        "stock": per_resource(&o.stock),
        "rates": per_resource(&o.rates),
        "storage": o.storage,
        "population": o.population,
        "housing": o.housing,
        "employed": o.employed,
        "jobs": o.jobs,
        "builders": o.builders,
        "happiness": o.happiness,
        "happiness_factors": pairs(&o.happiness_factors),
        "health": o.health,
        "health_factors": pairs(&o.health_factors),
        "growth": o.growth,
        "knowledge_rate": o.knowledge_rate,
        "culture": o.culture,
        "culture_rate": o.culture_rate,
        "researching": or_null(o.researching.map(Tech::id)),
        "research_points": o.research_points,
        "research_queue": strings(o.research_queue.iter().map(|t| t.id())),
        "known": strings(o.known.iter().map(|t| t.id())),
        "policies": policies,
        "taxes": or_null(o.taxes.map(TaxRate::id)),
        "festival_ticks": o.festival_ticks,
        "festival_cooldown": o.festival_cooldown,
        "upkeep": o.upkeep,
        "score": score(&o.score),
        "routes": dicts(routes),
        "offers": dicts(offers),
        "dilemma": or_null(dilemma),
        "objectives": dicts(objectives),
        "protected_ticks": o.protected_ticks,
        "modifiers": pairs(&o.modifiers),
        "life": crate::life::life(&o.life),
        "faith": crate::belief::faith(&o.faith),
        "agents": crate::belief::agents(&o.agents),
        "trial": or_null(o.trial.as_ref().map(crate::trial::trial)),
    }
}

fn ruler(r: Ruler) -> &'static str {
    match r {
        Ruler::Human => "human",
        Ruler::Steward => "steward",
        Ruler::Ai => "ai",
        Ruler::Fallen => "fallen",
    }
}

pub fn civ(c: &CivPublic) -> VarDictionary {
    let relation = match c.relation {
        Relation::War => "war",
        Relation::Neutral => "neutral",
        Relation::NonAggression => "non_aggression",
        Relation::Allied => "allied",
    };
    dict_of! {
        "id": c.id.0,
        "name": c.name,
        "culture": c.culture.id(),
        "color": c.color,
        "ruler": ruler(c.ruler),
        "rulers": strings(c.rulers.iter().map(String::as_str)),
        "age": c.age.id(),
        "score": c.score,
        "population": c.population,
        "capital": or_null(c.capital.map(tile)),
        "relation": relation,
        "trade_pact": c.trade_pact,
        "opinion": c.opinion,
        "met": c.met,
        "wonders": strings(c.wonders.iter().map(|w| w.id())),
        "laurels": c.laurels,
        "feast": or_null(c.feast.map(Season::id)),
        "faith": or_null(c.faith.map(Faith::id)),
        "stance": c.stance.id(),
    }
}

pub fn world(w: &WorldInfo) -> VarDictionary {
    dict_of! {
        "tick": w.tick as i64, "season": w.season.id(), "year": w.year, "time_of_day": w.time_of_day,
        "weather": w.weather.id(), "speed": w.speed,
    }
}

pub fn market(prices: &[f32], history: &[Vec<f32>]) -> VarDictionary {
    let mut lines = VarDictionary::new();
    for r in Resource::ALL {
        let line = history.get(r.index()).map_or(&[][..], Vec::as_slice);
        lines.set(r.id(), &PackedFloat32Array::from(line).to_variant());
    }
    dict_of! { "prices": per_resource(prices), "history": lines }
}

pub fn player(p: &PlayerInfo) -> VarDictionary {
    dict_of! {
        "id": p.id.0, "name": p.name, "civ": or_null(p.civ.map(|c| c.0)), "ping_ms": p.ping_ms, "host": p.host,
    }
}

pub fn lobby(l: &Lobby) -> VarDictionary {
    let civs = l.civs.iter().map(|c| {
        dict_of! {
            "id": c.id.0, "name": c.name, "culture": c.culture.id(), "color": c.color, "ruler": ruler(c.ruler),
            "rulers": strings(c.rulers.iter().map(String::as_str)), "age": c.age.id(), "score": c.score,
            "population": c.population,
        }
    });
    let packs = l.packs.iter().map(|p| {
        dict_of! { "name": p.name, "version": p.version, "scenario": p.scenario, "size": p.size }
    });
    dict_of! {
        "server_name": l.server_name,
        "players": l.players,
        "max_players": l.max_players,
        "year": l.year,
        "season": l.season.id(),
        "civs": dicts(civs),
        "yours": or_null(l.yours.map(|c| c.0)),
        "scenario": or_null(l.scenario.map(|s| s.0.id())), "stage": or_null(l.scenario.map(|s| crate::trial::stage(s.1))),
        "map": or_null(l.map.as_deref()), "packs": dicts(packs),
    }
}

fn services(s: &[Service]) -> Array<GString> {
    strings(s.iter().map(|s| s.id()))
}

pub fn building(b: &BuildingView) -> VarDictionary {
    let (state, value) = match b.state {
        BuildingState::Constructing(f) => ("constructing", f.to_variant()),
        BuildingState::Working => ("working", Variant::nil()),
        BuildingState::Passive => ("passive", Variant::nil()),
        BuildingState::Paused => ("paused", Variant::nil()),
        BuildingState::NoWorkers => ("no_workers", Variant::nil()),
        BuildingState::MissingInput(r) => ("missing_input", r.id().to_variant()),
        BuildingState::StorageFull(r) => ("storage_full", r.id().to_variant()),
        BuildingState::Burning => ("burning", Variant::nil()),
    };
    let detail = b.detail.as_ref().map(|d| {
        dict_of! {
            "workers": d.workers,
            "workers_wanted": or_null(d.workers_wanted),
            "priority": d.priority,
            "efficiency": d.efficiency,
            "progress": d.progress,
            "flows": amounts(&d.flows),
            "residents": d.residents,
            "capacity": d.capacity,
            "services": services(&d.services),
            "missing": services(&d.missing),
            "queue": strings(d.queue.iter().map(|u| u.id())),
            "train_progress": d.train_progress,
            "rally": or_null(d.rally.map(pos)),
            "trouble": or_null(d.trouble.map(Trouble::id)),
        }
    });
    dict_of! {
        "id": b.id.0,
        "kind": b.kind.id(),
        "owner": b.owner.0,
        "at": tile(b.at),
        "tier": b.tier,
        "hp": b.hp,
        "max_hp": b.max_hp,
        "state": dict_of! { "type": state, "value": value },
        "name": or_null(b.name.as_deref()),
        "focus": or_null(b.focus.map(|f| f.0.id())),
        "rank": b.focus.map_or(0, |f| f.1),
        "faith": or_null(b.faith.map(Faith::id)),
        "detail": or_null(detail),
    }
}

pub fn unit(u: &UnitView) -> VarDictionary {
    let activity = match u.activity {
        UnitActivity::Idle => "idle",
        UnitActivity::Moving => "moving",
        UnitActivity::Fighting => "fighting",
        UnitActivity::Trading => "trading",
        UnitActivity::Exploring => "exploring",
        UnitActivity::Fishing => "fishing",
    };
    let stance = match u.stance {
        Stance::Aggressive => "aggressive",
        Stance::Defensive => "defensive",
        Stance::HoldGround => "hold_ground",
    };
    let cargo = (u.cargo.iter()).map(|c| dict_of! { "id": c.id.0, "kind": c.kind.id(), "hp": c.hp });
    dict_of! {
        "id": u.id.0,
        "kind": u.kind.id(),
        "owner": or_null(u.owner.map(|c| c.0)),
        "pos": pos(u.pos),
        "hp": u.hp,
        "max_hp": u.max_hp,
        "activity": activity,
        "target": or_null(u.target.map(pos)),
        "stance": stance,
        "rank": u.rank,
        "cargo": dicts(cargo),
    }
}

/// Name, place in tiles and extra data of the `fx` signal. Effects on buildings are placed at their middle.
pub fn fx(fx: &Fx) -> (&'static str, Vector2, VarDictionary) {
    let middle = |at: TilePos, kind: BuildingKind| tile(at).to_vector2() + Vector2::splat(kind.def().size as f32 / 2.0);
    match *fx {
        Fx::Built { at, kind } => (
            "built",
            middle(at, kind),
            dict_of! { "kind": kind.id(), "tile": tile(at) },
        ),
        Fx::Destroyed { at, kind } => (
            "destroyed",
            middle(at, kind),
            dict_of! { "kind": kind.id(), "tile": tile(at) },
        ),
        Fx::UnitDied { at, kind } => ("unit_died", pos(at), dict_of! { "kind": kind.id() }),
        Fx::Shot { from, to, siege } => ("shot", pos(from), dict_of! { "to": pos(to), "siege": siege }),
        Fx::HouseUpgraded { at } => (
            "house_upgraded",
            middle(at, BuildingKind::House),
            dict_of! { "tile": tile(at) },
        ),
        Fx::TownFounded { at } => (
            "town_founded",
            middle(at, BuildingKind::TownCenter),
            dict_of! { "tile": tile(at) },
        ),
        Fx::Coins { at, amount } => ("coins", pos(at), dict_of! { "amount": amount }),
    }
}
