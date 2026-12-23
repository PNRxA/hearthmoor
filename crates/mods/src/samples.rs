//! What comes with the game as an example. It is read in the same way as everything else.

use crate::{Kind, pack::Files};

const MAPS: &[(&str, &[u8])] = &[
    ("four_rivers", include_bytes!("../samples/maps/four_rivers.toml")),
    ("lantern_isles", include_bytes!("../samples/maps/lantern_isles.toml")),
];
const SCENARIOS: &[(&str, &[u8])] = &[("lamplighters", include_bytes!("../samples/scenarios/lamplighters.toml"))];

macro_rules! sample_mod {
    ($id:literal: $($file:literal),+ $(,)?) => {
        ($id, &[$(($file, include_bytes!(concat!("../samples/mods/", $id, "/", $file)))),+])
    };
}
type SampleMod = (&'static str, &'static [(&'static str, &'static [u8])]);
const MODS: &[SampleMod] = &[sample_mod!("ferry_tales":
    "mod.toml",
    "buildings.toml",
    "units.toml",
    "stories.toml",
    "names.toml",
    "art/ferry_bakery.png",
)];

pub fn ids(kind: Kind) -> impl Iterator<Item = &'static str> {
    let maps = MAPS.iter().filter(move |_| kind == Kind::Map).map(|m| m.0);
    let scenarios = SCENARIOS.iter().filter(move |_| kind == Kind::Scenario).map(|m| m.0);
    let mods = MODS.iter().filter(move |_| kind == Kind::Mod).map(|m| m.0);
    maps.chain(scenarios).chain(mods)
}

pub fn text(kind: Kind, id: &str) -> Option<&'static [u8]> {
    let all = match kind {
        Kind::Map => MAPS,
        Kind::Scenario => SCENARIOS,
        Kind::Mod => return None,
    };
    all.iter().find(|m| m.0 == id).map(|m| m.1)
}

pub fn files(id: &str) -> Option<Files> {
    let m = MODS.iter().find(|m| m.0 == id)?;
    Some(m.1.iter().map(|(n, b)| (n.to_string(), b.to_vec())).collect())
}
