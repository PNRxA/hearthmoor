//! Everything in `hm-content` as one dictionary, for menus and tooltips.

use crate::dict::{amounts, dict_of, dicts, effects, or_null, strings};
use godot::prelude::*;
use hm_content::{Resource, *};
use hm_words::{known, known_in, many, say, signed};

/// One dictionary per kind, starting from its `id` and `name`.
macro_rules! list {
    ($kind:ident, |$k:ident| { $($key:literal: $value:expr),* $(,)? }) => {
        dicts($kind::ALL.iter().map(|&$k| dict_of! { "id": $k.id(), "name": $k.word(), $($key: $value),* }))
    };
}

fn percent(v: f32) -> i64 {
    (v * 100.0).round() as i64
}

fn words_of(items: impl IntoIterator<Item = String>) -> Vec<String> {
    items.into_iter().collect()
}

fn site_kind(site: Site) -> &'static str {
    match site {
        Site::Any => "any",
        Site::Near { .. } => "near",
        Site::Fertile => "fertile",
        Site::Shore => "shore",
    }
}

fn site_desc(site: Site) -> String {
    match site {
        Site::Any => String::new(),
        Site::Near {
            features,
            radius,
            ideal,
        } => say!(
            "Look for these within {radius} tiles: {features}. It works best with {ideal} or more.",
            radius,
            features = many(&words_of(features.iter().map(|f| f.word()))),
            ideal
        ),
        Site::Fertile => say!("Yields more on fertile land, and changes with the seasons"),
        Site::Shore => say!("Must touch water"),
    }
}

fn building(b: BuildingKind) -> VarDictionary {
    let d = b.def();
    let recipe = d
        .recipe
        .map(|r| dict_of! { "inputs": amounts(r.inputs), "outputs": amounts(r.outputs), "secs": r.secs });
    let (features, site_radius, site_ideal): (&[Feature], _, _) = match d.site {
        Site::Near {
            features,
            radius,
            ideal,
        } => (features, radius, ideal),
        _ => (&[], 0, 0),
    };
    dict_of! {
        "id": b.id(),
        "name": b.word(),
        "source": b.name(),
        "inside": known_in(BuildingKind::CONTEXT_INSIDE, &b.within_text(), &[]),
        "desc": known(d.desc, &[]),
        "category": d.category.id(),
        "size": d.size,
        "wild": b.is_wild(),
        "cost": amounts(d.cost),
        "build_secs": d.build_secs,
        "hp": d.hp,
        "workers": d.workers,
        "recipe": or_null(recipe),
        "site": site_desc(d.site),
        "site_kind": site_kind(d.site),
        "site_features": strings(features.iter().map(|f| f.id())),
        "site_radius": site_radius,
        "site_ideal": site_ideal,
        "services": strings(d.services.iter().map(|s| s.id())),
        "radius": d.radius,
        "upkeep": d.upkeep,
        "knowledge": d.knowledge,
        "culture": d.culture,
        "storage": d.storage,
        "trains": strings(d.trains.iter().map(|u| u.id())),
        "tech": or_null(d.tech.map(Tech::id)),
        "limit": d.limit,
        "wonder": b.is_wonder(),
    }
}

fn unit(u: UnitKind) -> VarDictionary {
    let d = u.def();
    let versus = |pick: fn(f32) -> bool| {
        strings(
            UnitClass::ALL
                .iter()
                .filter(move |c| pick(d.class.versus(**c)))
                .map(|c| c.id()),
        )
    };
    let mut multipliers = VarDictionary::new();
    for c in UnitClass::ALL {
        multipliers.set(c.id(), &d.class.versus(*c).to_variant());
    }
    let trained_at = BuildingKind::in_play()
        .filter(|b| b.def().trains.contains(&u))
        .map(|b| b.id());
    dict_of! {
        "id": u.id(),
        "name": u.word(),
        "inside": u.inside(),
        "desc": known(d.desc, &[]),
        "class": d.class.id(),
        "cost": amounts(d.cost),
        "pop": d.pop,
        "train_secs": d.train_secs,
        "hp": d.hp,
        "attack": d.attack,
        "armor": d.armor,
        "range": d.range,
        "attack_secs": d.attack_secs,
        "speed": d.speed,
        "vision": d.vision,
        "upkeep": d.upkeep,
        "tech": or_null(d.tech.map(Tech::id)),
        "figures": d.figures,
        "trainable": d.trainable,
        "military": u.is_military(),
        "ship": u.is_ship(),
        "hold": u.hold() as i64,
        "trades": u.trades(),
        "trained_at": strings(trained_at),
        "strong_against": versus(|m| m > 1.0),
        "weak_against": versus(|m| m < 1.0),
        "versus": multipliers,
        "versus_buildings": d.class.versus_buildings(),
    }
}

fn tech(t: Tech) -> VarDictionary {
    let d = t.def();
    let buildings = BuildingKind::in_play()
        .filter(|b| b.def().tech == Some(t))
        .map(|b| b.id());
    let units = UnitKind::in_play().filter(|u| u.def().tech == Some(t)).map(|u| u.id());
    let leads_to = Tech::ALL
        .iter()
        .filter(|o| o.def().requires.contains(&t))
        .map(|o| o.id());
    dict_of! {
        "id": t.id(),
        "name": t.word(),
        "desc": known(d.desc, &[]),
        "age": d.age.id(),
        "branch": d.branch.id(),
        "cost": d.cost,
        "requires": strings(d.requires.iter().map(|r| r.id())),
        "effects": effects(d.effects.iter().copied()),
        "unlocks_buildings": strings(buildings),
        "unlocks_units": strings(units),
        "leads_to": strings(leads_to),
    }
}

fn dilemma(d: Dilemma) -> VarDictionary {
    let options = d
        .def()
        .options
        .iter()
        .map(|(label, hint)| dict_of! { "label": known_in(texts::ANSWER, label, &[]), "hint": known(hint, &[]) });
    dict_of! {
        "id": d.id(), "name": d.word(), "desc": known(d.def().text, &[]), "text": known(d.def().text, &[]), "options": dicts(options),
        "feast": or_null(d.feast().map(Season::id)),
    }
}

fn house_tier((i, t): (usize, &HouseTier)) -> VarDictionary {
    let desc = match t.needs {
        [] => say!("Where every family starts"),
        needs => say!(
            "Needs: {what}",
            services = many(&words_of(needs.iter().map(|s| s.word())))
        ),
    };
    dict_of! {
        "id": t.name.to_lowercase(),
        "name": t.word(),
        "desc": desc,
        "tier": i as i64 + 1,
        "capacity": t.capacity,
        "tax": t.tax,
        "needs": strings(t.needs.iter().map(|s| s.id())),
        "consumes": amounts(t.consumes),
        "upgrade_cost": amounts(t.upgrade_cost),
    }
}

fn service(s: Service) -> VarDictionary {
    let providers: Vec<_> = BuildingKind::in_play()
        .filter(|b| b.def().services.contains(&s))
        .collect();
    dict_of! {
        "id": s.id(),
        "name": s.word(),
        "desc": say!("Comes from: {buildings}", buildings = many(&words_of(providers.iter().map(|b| b.word())))),
        "providers": strings(providers.iter().map(|b| b.id())),
    }
}

fn terrain_desc(t: Terrain) -> String {
    let walk = match t.move_cost() {
        None => say!("Impassable on foot."),
        Some(c) if c > 1.0 => say!("Slow going."),
        Some(_) => say!("Easy going."),
    };
    let soil = match t.fertility() {
        f if f > 0.0 => say!("Fertility: {n}%", n = percent(f)),
        _ => say!("Nothing grows here."),
    };
    format!("{walk} {soil}")
}

fn feature_desc(f: Feature) -> String {
    match f.yields() {
        Some(r) => say!("To gather here: {goods}", goods = r.word()),
        None => match f {
            Feature::Stumps => say!("It will be woodland again, unless somebody builds here"),
            Feature::Saplings => say!("Give them a little time"),
            Feature::Charred => say!("Under the ash it is already green"),
            Feature::BeaverDam => say!("It tames the floods downstream"),
            _ => String::new(),
        },
    }
}

fn age_desc(a: Age) -> String {
    match a.techs_needed() {
        0 => say!("Where every people begins"),
        n => say!(n => "Begins once {n} technology is known", "Begins once {n} technologies are known"),
    }
}

pub fn build() -> VarDictionary {
    let mut all = tables();
    crate::trial::catalogue(&mut all);
    crate::nature::catalog(&mut all);
    crate::heroes::catalog(&mut all);
    all
}

fn tables() -> VarDictionary {
    dict_of! {
        "resources": list!(Resource, |r| { "source": r.name(), "inside": r.inside(), "desc": known(r.desc(), &[]), "base_price": r.base_price() }),
        "buildings": dicts(BuildingKind::in_play().map(building)),
        "units": dicts(UnitKind::in_play().map(unit)),
        "techs": dicts(Tech::ALL.iter().map(|t| tech(*t))),
        "policies": list!(Policy, |p| {
            "desc": known(p.def().desc, &[]), "age": p.def().age.id(), "effects": effects(p.def().effects.iter().copied()),
        }),
        "cultures": dicts(Culture::ALL.iter().map(|c| dict_of! {
            "id": c.id(), "name": c.name(),
            "desc": known(c.def().desc, &[]), "motto": known(c.def().motto, &[]), "leader": known_in(texts::LEADER, c.def().leader, &[]),
            "effects": effects(c.def().effects.iter().copied()), "town_names": strings(c.town_names().iter().copied()),
        })),
        "ages": list!(Age, |a| { "desc": age_desc(a), "techs_needed": a.techs_needed() }),
        "dilemmas": dicts(Dilemma::in_play().map(dilemma)),
        "house_tiers": dicts(HOUSE_TIERS.iter().enumerate().map(house_tier)),
        "taxes": list!(TaxRate, |t| {
            "desc": say!("Income: {n}% of the usual. Happiness: {change}", n = percent(t.income_mult()), change = signed(t.happiness(), 0)),
            "income_mult": t.income_mult(), "happiness": t.happiness(),
        }),
        "services": dicts(Service::ALL.iter().map(|s| service(*s))),
        "terrain": list!(Terrain, |t| {
            "desc": terrain_desc(t), "buildable": t.buildable(), "water": t.is_water(), "fertility": t.fertility(),
            "move_cost": or_null(t.move_cost()),
        }),
        "features": list!(Feature, |f| {
            "desc": feature_desc(f), "yields": or_null(f.yields().map(Resource::id)), "clearable": f.clearable(),
            "move_cost": f.move_cost(),
        }),
        "categories": list!(BuildCategory, |c| { "desc": "" }),
        "branches": list!(TechBranch, |b| { "desc": "" }),
        "unit_classes": list!(UnitClass, |c| { "desc": "" }),
        "seasons": list!(Season, |s| {
            "inside": s.inside(),
            "desc": say!("Harvests: {n}% of the usual", n = percent(s.farm_mult())), "farm_mult": s.farm_mult(),
        }),
        "weathers": list!(Weather, |w| { "desc": "" }),
        "pois": list!(PoiKind, |p| { "desc": "" }),
        "governor_traits": crate::life::traits(),
        "natures": crate::folk::natures(),
        "fame": crate::folk::fame(),
        "pleas": list!(Plea, |p| { "desc": known(p.def().text, &[]), "cost": amounts(p.def().cost) }),
        "focuses": crate::life::focuses(),
        "halls": crate::life::halls(),
        "projects": crate::life::projects(),
        "deeds": list!(Deed, |d| { "desc": known(d.def().desc, &[]), "prestige": DEED_PRESTIGE, "once": d.def().again == 0 }),
        "saga": crate::life::saga(),
        "faiths": crate::belief::faiths(),
        "tenets": crate::belief::tenets(),
        "faith_stances": crate::belief::stances(),
        "missions": crate::belief::missions(),
    }
}
