//! What a save remembers about the mods, scenario and map its world was made with.
//!
//! The scenario is kept whole, since nobody else needs it. Of mods only the name and the hash are kept: they have to be in the
//! library, and they have to be the same.

use anyhow::{Result, anyhow, bail};
use hm_mods::{Hash, Kind, Library, Loadout, Mod, Problems, scenario::Source};
use hm_words::say;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    mods: Vec<KeptMod>,
    scenario: Option<KeptScenario>,
    /// Only its name. The land itself is in the world.
    pub map: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptMod {
    id: String,
    name: String,
    version: String,
    hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptScenario {
    text: String,
    /// The mod it came with.
    home: Option<String>,
}

/// A message.
pub fn in_words(problems: &Problems) -> String {
    let all: Vec<String> = problems.iter().map(|p| p.said()).collect();
    all.join("\n")
}

impl Kept {
    pub fn of(l: &Loadout) -> Self {
        Self {
            mods: (l.mods().iter())
                .map(|m| KeptMod {
                    id: m.info.id.clone(),
                    name: m.info.name.clone(),
                    version: m.info.version.clone(),
                    hash: m.hash.0,
                })
                .collect(),
            scenario: l.scenario().map(|s| KeptScenario {
                text: s.text(),
                home: s.home.clone(),
            }),
            map: l.map().map(|m| m.name.clone()),
        }
    }

    /// Finds everything again, or says what is missing.
    pub fn find(&self, library: &Library) -> Result<Loadout> {
        let (mut mods, mut missing) = (Vec::new(), Vec::new());
        for k in &self.mods {
            match k.find(library) {
                Ok(m) => mods.push(m),
                Err(e) => missing.push(e),
            }
        }
        if !missing.is_empty() {
            bail!(say!(
                "{missing} The save was left untouched.",
                missing = hm_words::sentences(&missing)
            ));
        }
        let mut scenario = None;
        if let Some(k) = &self.scenario {
            match Source::read("scenario.toml", k.text.as_bytes()) {
                Ok(mut s) => {
                    s.home.clone_from(&k.home);
                    scenario = Some(s);
                }
                Err(p) => bail!(say!("the scenario in this save cannot be read: {why}", why = p.said())),
            }
        }
        Loadout::new(mods, scenario, None).map_err(|p| anyhow!(in_words(&p)))
    }
}

impl KeptMod {
    fn find(&self, library: &Library) -> Result<Mod, String> {
        let Self {
            id,
            name,
            version,
            hash,
        } = self;
        if !library.ids(Kind::Mod).contains(id) {
            return Err(say!(
                "This world was made with the mod \"{name}\" ({id}, version {version}), which is not here. Put it back among your mods and try again.",
                name,
                id,
                version
            ));
        }
        match library.a_mod(id) {
            Err(p) => Err(say!(
                "This world was made with the mod \"{name}\" ({id}), which cannot be used as it is now: {why}",
                name,
                id,
                why = in_words(&p)
            )),
            Ok(m) if m.hash != Hash(*hash) => Err(say!(
                "This world was made with version {version} of the mod \"{name}\" ({id}), and yours has been changed since (it is version {now} now). Bring back the one the world was made with and try again.",
                version,
                name,
                id,
                now = m.info.version.as_str()
            )),
            Ok(m) => Ok(m),
        }
    }
}
