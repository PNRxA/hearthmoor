//! Everything in `hm-content` as one dictionary, for menus and tooltips.

use crate::dict::{amounts, dict_of, dicts, or_null, strings};
use godot::prelude::*;
use hm_content::{Resource, *};

/// One dictionary per kind, starting from its `id` and `name`.
macro_rules! list {
    ($kind:ident, |$k:ident| { $($key:literal: $value:expr),* $(,)? }) => {
        dicts($kind::ALL.iter().map(|&$k| dict_of! { "id": $k.id(), "name": $k.name(), $($key: $value),* }))
    };
}

fn effects(list: &[Effect]) -> Array<GString> {
    list.iter().map(|e| GString::from(&e.describe())).collect()
}

fn names<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    items.into_iter().collect::<Vec<_>>().join(", ")
}

fn percent(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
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
        } => format!(
            "Needs {} within {radius} tiles; best with {ideal} or more",
            names(features.iter().map(|f| f.name()))
        ),
        Site::Fertile => "Yields more on fertile land, and changes with the seasons".into(),
        Site::Shore => "Must touch water".into(),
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
        "name": b.name(),
        "desc": d.desc,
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
    let trained_at = BuildingKind::ALL
        .iter()
        .filter(|b| b.def().trains.contains(&u))
        .map(|b| b.id());
    dict_of! {
        "id": u.id(),
        "name": u.name(),
        "desc": d.desc,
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
    let buildings = BuildingKind::ALL
        .iter()
        .filter(|b| b.def().tech == Some(t))
        .map(|b| b.id());
    let units = UnitKind::ALL.iter().filter(|u| u.def().tech == Some(t)).map(|u| u.id());
    let leads_to = Tech::ALL
        .iter()
        .filter(|o| o.def().requires.contains(&t))
        .map(|o| o.id());
    dict_of! {
        "id": t.id(),
        "name": t.name(),
        "desc": d.desc,
        "age": d.age.id(),
        "branch": d.branch.id(),
        "cost": d.cost,
        "requires": strings(d.requires.iter().map(|r| r.id())),
        "effects": effects(d.effects),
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
        .map(|(label, hint)| dict_of! { "label": *label, "hint": *hint });
    dict_of! {
        "id": d.id(), "name": d.name(), "desc": d.def().text, "text": d.def().text, "options": dicts(options),
        "feast": or_null(d.feast().map(Season::id)),
    }
}

fn house_tier((i, t): (usize, &HouseTier)) -> VarDictionary {
    let desc = match t.needs {
        [] => "Where every family starts".into(),
        needs => format!("Needs {}", names(needs.iter().map(|s| s.name()))),
    };
    dict_of! {
        "id": t.name.to_lowercase(),
        "name": t.name,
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
    let providers: Vec<_> = BuildingKind::ALL
        .iter()
        .filter(|b| b.def().services.contains(&s))
        .collect();
    dict_of! {
        "id": s.id(),
        "name": s.name(),
        "desc": format!("From {}", names(providers.iter().map(|b| b.name()))),
        "providers": strings(providers.iter().map(|b| b.id())),
    }
}

fn terrain_desc(t: Terrain) -> String {
    let walk = match t.move_cost() {
        None => "Impassable on foot",
        Some(c) if c > 1.0 => "Slow going",
        Some(_) => "Easy going",
    };
    match t.fertility() {
        f if f > 0.0 => format!("{walk}. Fertility {}", percent(f)),
        _ => format!("{walk}. Nothing grows here"),
    }
}

fn feature_desc(f: Feature) -> String {
    match f.yields() {
        Some(r) => format!("Gather {} here", r.name().to_lowercase()),
        None => match f {
            Feature::Stumps => "It will be woodland again, unless somebody builds here",
            Feature::Saplings => "Give them a little time",
            Feature::Charred => "Under the ash it is already green",
            Feature::BeaverDam => "It tames the floods downstream",
            _ => "",
        }
        .into(),
    }
}

fn age_desc(a: Age) -> String {
    match a.techs_needed() {
        0 => "Where every people begins".into(),
        n => format!("Begins once {n} technologies are known"),
    }
}

pub fn build() -> VarDictionary {
    let mut all = tables();
    crate::trial::catalogue(&mut all);
    crate::nature::catalog(&mut all);
    all
}

fn tables() -> VarDictionary {
    dict_of! {
        "resources": list!(Resource, |r| { "desc": r.desc(), "base_price": r.base_price() }),
        "buildings": dicts(BuildingKind::ALL.iter().map(|b| building(*b))),
        "units": dicts(UnitKind::ALL.iter().map(|u| unit(*u))),
        "techs": dicts(Tech::ALL.iter().map(|t| tech(*t))),
        "policies": list!(Policy, |p| {
            "desc": p.def().desc, "age": p.def().age.id(), "effects": effects(p.def().effects),
        }),
        "cultures": list!(Culture, |c| {
            "desc": c.def().desc, "motto": c.def().motto, "leader": c.def().leader,
            "effects": effects(c.def().effects), "town_names": strings(c.def().town_names.iter().copied()),
        }),
        "ages": list!(Age, |a| { "desc": age_desc(a), "techs_needed": a.techs_needed() }),
        "dilemmas": dicts(Dilemma::ALL.iter().map(|d| dilemma(*d))),
        "house_tiers": dicts(HOUSE_TIERS.iter().enumerate().map(house_tier)),
        "taxes": list!(TaxRate, |t| {
            "desc": format!("{} of normal income, {:+.0} happiness", percent(t.income_mult()), t.happiness()),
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
            "desc": format!("Harvests at {}", percent(s.farm_mult())), "farm_mult": s.farm_mult(),
        }),
        "weathers": list!(Weather, |w| { "desc": "" }),
        "pois": list!(PoiKind, |p| { "desc": "" }),
        "governor_traits": crate::life::traits(),
        "natures": crate::folk::natures(),
        "fame": crate::folk::fame(),
        "pleas": list!(Plea, |p| { "desc": p.def().text, "cost": amounts(p.def().cost) }),
        "focuses": crate::life::focuses(),
        "halls": crate::life::halls(),
        "projects": crate::life::projects(),
        "deeds": list!(Deed, |d| { "desc": d.def().desc, "prestige": DEED_PRESTIGE, "once": d.def().again == 0 }),
        "saga": crate::life::saga(),
        "faiths": crate::belief::faiths(),
        "tenets": crate::belief::tenets(),
        "faith_stances": crate::belief::stances(),
        "missions": crate::belief::missions(),
    }
}
