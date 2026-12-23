//! What a world is made of beyond the game itself: some mods, perhaps a scenario, perhaps a map.

use crate::{
    Hash, Kind, MapFile, Mod, Pack, check, limits,
    pack::Files,
    package::{Looks, compile},
    read::{Pen, Problem, Problems},
    scenario::Source,
};
use hm_content::{Book, Scenario, book};
use hm_sim::{Sim, SimConfig};
use hm_words::say;

/// Raise this when the meaning of any field changes, so that nobody takes an old book for a new one.
const EDITION: u8 = 1;

/// One of the packs that everybody in a world needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ref {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub version: String,
    pub size: u32,
    pub hash: Hash,
}

#[derive(Clone, Debug, Default)]
pub struct Loadout {
    /// In the order of their ids.
    mods: Vec<Mod>,
    scenario: Option<Source>,
    map: Option<MapFile>,
}

impl Loadout {
    /// Everything is checked here, so whatever comes out can be played.
    pub fn new(mut mods: Vec<Mod>, scenario: Option<Source>, map: Option<MapFile>) -> Result<Self, Problems> {
        mods.sort_by(|a, b| a.info.id.cmp(&b.info.id));
        let mut problems = Problems::new();
        if let Some(w) = mods.windows(2).find(|w| w[0].info.id == w[1].info.id) {
            let what = say!(
                "There are two mods with the id \"{id}\". Choose one of them.",
                id = w[0].info.id
            );
            problems.push(Problem::plain(what));
        }
        let size: usize = mods.iter().flat_map(|m| m.pack.files.values()).map(Vec::len).sum();
        if size > limits::PACKS {
            let what = say!(
                "Together these mods take up more than {most} MB.",
                most = limits::PACKS / 1024 / 1024
            );
            problems.push(Problem::plain(what));
        }
        if let Some(s) = &scenario {
            let card = s.card()?;
            for id in card.mods.iter().chain(&s.home) {
                if !mods.iter().any(|m| m.info.id == *id) {
                    let what = say!("This scenario needs the mod \"{id}\", which is not here.", id);
                    problems.push(Problem::new(&s.file, "mods", what));
                }
            }
            if let Some(m) = &map {
                problems.extend(s.on_map(m));
            }
        }
        if let Some(f) = map.as_ref().and_then(check::obstacle) {
            problems.push(Problem::new("map", "", f.text));
        }
        if !problems.is_empty() {
            return Err(problems);
        }
        let l = Self { mods, scenario, map };
        l.compile(&Pen::dry())?;
        Ok(l)
    }

    pub fn mods(&self) -> &[Mod] {
        &self.mods
    }
    pub fn scenario(&self) -> Option<&Source> {
        self.scenario.as_ref()
    }
    pub fn map(&self) -> Option<&MapFile> {
        self.map.as_ref()
    }
    /// The game as it comes, at least as far as its rules go.
    pub fn is_plain(&self) -> bool {
        self.mods.is_empty() && self.scenario.is_none()
    }

    fn compile(&self, pen: &Pen) -> Result<(Book, Looks), Problems> {
        let mods: Vec<&Mod> = self.mods.iter().collect();
        compile(&mods, self.scenario.as_ref(), pen)
    }

    pub fn fingerprint(&self) -> book::Fingerprint {
        if self.is_plain() {
            return book::PLAIN;
        }
        let mut all = vec![EDITION];
        for m in &self.mods {
            all.extend(shown(m).hash().0);
        }
        if let Some(s) = &self.scenario {
            all.extend(Hash::of(s.text().as_bytes()).0);
        }
        Hash::of(&all).0
    }

    /// The book for this world, to be opened with `book::turn_to`.
    pub fn book(&self) -> Result<Option<&'static Book>, Problems> {
        if self.is_plain() {
            return Ok(None);
        }
        let fingerprint = self.fingerprint();
        if let Some(b) = book::find(&fingerprint) {
            return Ok(Some(b));
        }
        let full = |_| {
            let what = say!(
                "The game has loaded so many different mods that its memory for them is used up. Please restart it and try again."
            );
            vec![Problem::plain(what)]
        };
        let pen = Pen::dry();
        self.compile(&pen)?;
        // The tables themselves, and room for what a list needs beyond its entries.
        let bytes = pen.used() * 2 + 64 * 1024;
        if !book::has_room(bytes) {
            return Err(full(book::Full));
        }
        let (mut book, _) = self.compile(&Pen::wet())?;
        book.fingerprint = fingerprint;
        book::shelve(book, bytes).map(Some).map_err(full)
    }

    /// How everything that was added looks.
    pub fn looks(&self) -> Looks {
        self.compile(&Pen::dry()).map(|l| l.1).unwrap_or_default()
    }

    /// What everybody who joins needs, and nothing else: no scenario that is still to be played, no whole map.
    pub fn packs(&self) -> Vec<(Ref, Vec<u8>)> {
        let mut out: Vec<_> = (self.mods.iter())
            .map(|m| {
                let bytes = shown(m).write();
                let r = Ref {
                    kind: Kind::Mod,
                    id: m.info.id.clone(),
                    name: m.info.name.clone(),
                    version: m.info.version.clone(),
                    size: bytes.len() as u32,
                    hash: Hash::of(&bytes),
                };
                (r, bytes)
            })
            .collect();
        if let Some(s) = &self.scenario {
            let files = Files::from([("scenario.toml".to_string(), s.redacted().text().into_bytes())]);
            let pack = Pack {
                kind: Kind::Scenario,
                files,
            };
            let bytes = pack.write();
            let r = Ref {
                kind: Kind::Scenario,
                id: "scenario".into(),
                name: s.card().map(|c| c.name).unwrap_or_default(),
                version: String::new(),
                size: bytes.len() as u32,
                hash: Hash::of(&bytes),
            };
            out.push((r, bytes));
        }
        out
    }

    /// The other end of [`Self::packs`]: puts together what has arrived.
    pub fn from_packs(packs: &[Vec<u8>]) -> Result<Self, Problems> {
        let (mut mods, mut scenario) = (Vec::new(), None);
        for bytes in packs {
            let p = Pack::read(bytes).map_err(|p| vec![p])?;
            match p.kind {
                Kind::Mod => mods.push(Mod::open(p)?),
                Kind::Scenario => {
                    let s = Source::read("scenario.toml", p.file("scenario.toml")).map_err(|p| vec![p])?;
                    scenario = Some(s);
                }
                Kind::Map => return Err(vec![Problem::plain(say!("Nobody has asked for a map."))]),
            }
        }
        Self::new(mods, scenario, None)
    }

    /// Settings of the world: those of the scenario if there is one, or else `usual`. The book has to be open.
    pub fn config(&self, usual: SimConfig) -> SimConfig {
        let Some(s) = &self.scenario else { return usual };
        SimConfig {
            // Another land every time, unless whoever made it wants this very one.
            seed: s.seed().unwrap_or(usual.seed),
            ..SimConfig::scenario(Scenario::Added)
        }
    }

    /// Makes the world. The book has to be open.
    pub fn world(&self, cfg: SimConfig) -> Sim {
        match &self.map {
            Some(m) => Sim::on(cfg, m.made()),
            None => Sim::new(cfg),
        }
    }
}

/// The files of a mod that somebody who joins has any use for. Its maps and scenarios would only give away what is in them.
fn shown(m: &Mod) -> Pack {
    let files = m.pack.files.iter();
    let files = files.filter(|(n, _)| !n.starts_with("maps/") && !n.starts_with("scenarios/"));
    Pack {
        kind: Kind::Mod,
        files: files.map(|(n, b)| (n.clone(), b.clone())).collect(),
    }
}
