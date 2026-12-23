//! Maps, scenarios and mods on disk: the only place in this crate that touches files. It opens nothing outside its folder, follows no
//! links, and makes up no names: every one is an id, or one of the few that a mod may have.
//!
//! ```text
//! maps/<id>.toml   scenarios/<id>.toml   mods/<id>/mod.toml ...   mods/<id>.hearthpack
//! ```

use crate::{
    Kind, Loadout, MapFile, Mod, Pack, limits,
    pack::{ENDING, Files, belongs},
    read::{Problem, Problems, is_id},
    samples,
    scenario::Source,
};
use std::{
    fs, io,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct Library {
    root: PathBuf,
}

/// Something in the library, for a list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub about: String,
    pub version: String,
    /// It comes with the game and cannot be changed.
    pub sample: bool,
    /// Why it cannot be used, all of it.
    pub problems: Vec<String>,
    /// Of a map.
    pub size: (u16, u16),
    pub starts: usize,
}

fn no(what: impl Into<String>) -> Problems {
    vec![Problem::plain(what)]
}
fn failed(e: &io::Error) -> Problems {
    no(format!("The file could not be read or written: {e}."))
}
fn all(p: &Problems) -> Vec<String> {
    p.iter().map(Problem::to_string).collect()
}

/// Reads a plain file, but not more of it than `most` bytes.
fn slurp(path: &Path, most: usize) -> io::Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::Error::other("it is not a plain file"));
    }
    let mut out = Vec::new();
    fs::File::open(path)?.take(most as u64 + 1).read_to_end(&mut out)?;
    if out.len() > most {
        return Err(io::Error::other(format!("it is larger than {} KB", most / 1024)));
    }
    Ok(out)
}

/// Writes beside the old file first, so that a power cut costs nobody their map.
fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let draft = path.with_extension("tmp");
    fs::write(&draft, bytes)?;
    fs::rename(&draft, path)
}

/// Names in a folder, in order. Links are left out.
fn names(dir: &Path, folders: bool) -> Vec<String> {
    let Ok(all) = fs::read_dir(dir) else { return Vec::new() };
    let fits = |e: &fs::DirEntry| {
        e.file_type()
            .is_ok_and(|t| if folders { t.is_dir() } else { t.is_file() })
    };
    let all = all.flatten().take(2000).filter(fits);
    let mut out: Vec<String> = all.filter_map(|e| e.file_name().into_string().ok()).collect();
    out.sort();
    out
}

/// The files of a mod in a folder. Anything that is clearly not meant for the game is left alone.
pub fn folder(dir: &Path) -> Result<Files, Problems> {
    let mut files = Files::new();
    let mut sum = 0;
    let mut problems = Problems::new();
    for sub in ["", "maps/", "scenarios/", "art/"] {
        for n in names(&dir.join(sub), false) {
            let name = format!("{sub}{n}");
            if !belongs(Kind::Mod, &name) {
                if !n.starts_with('.') && (n.ends_with(".toml") || sub == "art/" && n.ends_with(".png")) {
                    let what =
                        "No file of this name belongs here. Names have only small letters, digits and underscores.";
                    problems.push(Problem::new(&name, "", what));
                }
                continue;
            }
            let bytes = slurp(&dir.join(&name), limits::FILE);
            let bytes = bytes.map_err(|e| vec![Problem::new(&name, "", format!("This file cannot be read: {e}."))])?;
            sum += bytes.len();
            if sum > limits::PACK || files.len() >= limits::FILES {
                return Err(no(format!(
                    "The folder has more than {} KB in it.",
                    limits::PACK / 1024
                )));
            }
            files.insert(name, bytes);
        }
    }
    if problems.is_empty() { Ok(files) } else { Err(problems) }
}

impl Library {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    fn dir(&self, kind: Kind) -> PathBuf {
        self.root.join(match kind {
            Kind::Map => "maps",
            Kind::Scenario => "scenarios",
            Kind::Mod => "mods",
        })
    }
    /// Where something of this id lies, if it is an id.
    fn path(&self, kind: Kind, id: &str) -> Result<PathBuf, Problems> {
        if !is_id(id) {
            return Err(no(crate::read::ID_RULE));
        }
        let dir = self.dir(kind);
        Ok(if kind == Kind::Mod {
            dir.join(id)
        } else {
            dir.join(format!("{id}.toml"))
        })
    }
    fn packed(&self, id: &str) -> PathBuf {
        self.dir(Kind::Mod).join(format!("{id}.{ENDING}"))
    }

    pub fn ids(&self, kind: Kind) -> Vec<String> {
        let mut out: Vec<String> = match kind {
            Kind::Mod => {
                let packed = names(&self.dir(kind), false).into_iter();
                let packed = packed.filter_map(|n| n.strip_suffix(&format!(".{ENDING}")).map(String::from));
                names(&self.dir(kind), true).into_iter().chain(packed).collect()
            }
            _ => {
                let all = names(&self.dir(kind), false).into_iter();
                all.filter_map(|n| n.strip_suffix(".toml").map(String::from)).collect()
            }
        };
        out.extend(samples::ids(kind).map(String::from));
        out.retain(|id| is_id(id));
        out.sort();
        out.dedup();
        out
    }
    /// Whether the player has one of this id. Samples do not count.
    pub fn has(&self, kind: Kind, id: &str) -> bool {
        self.path(kind, id).is_ok_and(|p| p.exists()) || kind == Kind::Mod && is_id(id) && self.packed(id).exists()
    }

    fn text(&self, kind: Kind, id: &str) -> Result<Vec<u8>, Problems> {
        let path = self.path(kind, id)?;
        if !path.exists()
            && let Some(s) = samples::text(kind, id)
        {
            return Ok(s.to_vec());
        }
        slurp(&path, limits::FILE).map_err(|e| failed(&e))
    }
    pub fn map(&self, id: &str) -> Result<MapFile, Problems> {
        MapFile::read(&format!("maps/{id}.toml"), &self.text(Kind::Map, id)?)
    }
    pub fn scenario(&self, id: &str) -> Result<Source, Problems> {
        Source::read(&format!("scenarios/{id}.toml"), &self.text(Kind::Scenario, id)?).map_err(|p| vec![p])
    }
    pub fn a_mod(&self, id: &str) -> Result<Mod, Problems> {
        let dir = self.path(Kind::Mod, id)?;
        let m = if dir.is_dir() {
            Mod::from_files(folder(&dir)?)?
        } else if self.packed(id).exists() {
            let bytes = slurp(&self.packed(id), limits::PACK + 64 * 1024).map_err(|e| failed(&e))?;
            Mod::open(Pack::read(&bytes).map_err(|p| vec![p])?)?
        } else {
            Mod::from_files(samples::files(id).ok_or_else(|| no(format!("There is no mod \"{id}\" here.")))?)?
        };
        if m.info.id != id {
            let what = format!("The folder is called \"{id}\", so this has to be the same.");
            return Err(vec![Problem::new("mod.toml", "id", what)]);
        }
        Ok(m)
    }

    pub fn entry(&self, kind: Kind, id: &str) -> Entry {
        let mut e = Entry {
            id: id.into(),
            name: id.into(),
            sample: !self.has(kind, id),
            ..Entry::default()
        };
        match kind {
            Kind::Map => match self.map(id) {
                Ok(m) => {
                    e.size = (m.w, m.h);
                    e.starts = m.starts.len();
                    (e.name, e.author, e.about) = (m.name, m.author, m.about);
                }
                Err(p) => e.problems = all(&p),
            },
            Kind::Scenario => match self.scenario(id).and_then(|s| s.card()) {
                Ok(c) => (e.name, e.author, e.about) = (c.name, c.author, c.tagline),
                Err(p) => e.problems = all(&p),
            },
            Kind::Mod => match self.a_mod(id) {
                Ok(m) => {
                    (e.name, e.author, e.about, e.version) = (m.info.name, m.info.author, m.info.about, m.info.version)
                }
                Err(p) => e.problems = all(&p),
            },
        }
        e
    }
    pub fn list(&self, kind: Kind) -> Vec<Entry> {
        self.ids(kind).iter().map(|id| self.entry(kind, id)).collect()
    }

    /// An id that is still free, from what somebody calls their work.
    pub fn free_id(&self, kind: Kind, name: &str) -> String {
        let mut id = String::new();
        for c in name.to_lowercase().chars() {
            match c {
                'a'..='z' | '0'..='9' => id.push(c),
                _ if !id.is_empty() && !id.ends_with('_') => id.push('_'),
                _ => {}
            }
        }
        let id = id.trim_matches('_');
        let id: String = if id.starts_with(|c: char| c.is_ascii_lowercase()) {
            id.into()
        } else {
            format!("{}_{id}", kind.id())
        };
        let id: String = id.trim_matches('_').chars().take(26).collect();
        let taken = |id: &str| self.has(kind, id) || samples::ids(kind).any(|s| s == id);
        let more = (2..10_000).map(|n| format!("{id}_{n}"));
        std::iter::once(id.clone())
            .chain(more)
            .find(|id| !taken(id))
            .unwrap_or(id)
    }

    pub fn save_map(&self, id: &str, m: &MapFile) -> Result<(), Problems> {
        put(&self.path(Kind::Map, id)?, m.write().as_bytes()).map_err(|e| failed(&e))
    }
    pub fn save_scenario(&self, id: &str, s: &Source) -> Result<(), Problems> {
        put(&self.path(Kind::Scenario, id)?, s.text().as_bytes()).map_err(|e| failed(&e))
    }
    /// Keeps the files of a mod as they are.
    pub fn save_mod(&self, m: &Mod) -> Result<(), Problems> {
        let dir = self.path(Kind::Mod, &m.info.id)?;
        self.delete(Kind::Mod, &m.info.id)?;
        for (name, bytes) in &m.pack.files {
            // `Pack::new` has made sure of it. It costs nothing to look again before writing.
            if belongs(Kind::Mod, name) {
                put(&dir.join(name), bytes).map_err(|e| failed(&e))?;
            }
        }
        Ok(())
    }

    /// Only what the player owns. It is no mistake if there is nothing.
    pub fn delete(&self, kind: Kind, id: &str) -> Result<(), Problems> {
        let path = self.path(kind, id)?;
        let done = match kind {
            Kind::Mod => {
                let _ = fs::remove_file(self.packed(id));
                match fs::symlink_metadata(&path) {
                    Ok(m) if m.is_dir() => fs::remove_dir_all(&path),
                    // Somebody else's folder is behind a link. Only the link goes.
                    Ok(_) => fs::remove_file(&path),
                    Err(e) => Err(e),
                }
            }
            _ => fs::remove_file(&path),
        };
        match done {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(failed(&e)),
            _ => Ok(()),
        }
    }

    /// One file with everything somebody else needs, apart from mods that a scenario asks for.
    pub fn export(&self, kind: Kind, id: &str) -> Result<Vec<u8>, Problems> {
        let files = match kind {
            Kind::Map => {
                self.map(id)?;
                Files::from([("map.toml".into(), self.text(kind, id)?)])
            }
            Kind::Scenario => {
                let s = self.scenario(id)?;
                let mut files = Files::from([("scenario.toml".into(), self.text(kind, id)?)]);
                if let Some(m) = s.card()?.map {
                    self.map(&m)?;
                    files.insert("map.toml".into(), self.text(Kind::Map, &m)?);
                }
                files
            }
            Kind::Mod => self.a_mod(id)?.pack.files,
        };
        Pack::new(kind, files).map(|p| p.write()).map_err(|p| vec![p])
    }

    /// Takes something in. Mods replace the one with the same id if `replace` is set; maps and scenarios get an id of their own.
    pub fn import(&self, bytes: &[u8], replace: bool) -> Result<(Kind, String), Problems> {
        let one = |p: Problem| vec![p];
        let pack = Pack::read(bytes).map_err(one)?;
        match pack.kind {
            Kind::Map => {
                let m = MapFile::read("map.toml", pack.file("map.toml"))?;
                let id = self.free_id(Kind::Map, &m.name);
                self.save_map(&id, &m)?;
                Ok((Kind::Map, id))
            }
            Kind::Scenario => {
                let mut s = Source::read("scenario.toml", pack.file("scenario.toml")).map_err(one)?;
                let card = s.card()?;
                if card.map.is_some() {
                    let m = MapFile::read("map.toml", pack.file("map.toml"))?;
                    let id = self.free_id(Kind::Map, &m.name);
                    self.save_map(&id, &m)?;
                    s.table.insert("map".into(), toml::Value::String(id));
                }
                let id = self.free_id(Kind::Scenario, &card.name);
                self.save_scenario(&id, &s)?;
                Ok((Kind::Scenario, id))
            }
            Kind::Mod => {
                let m = Mod::open(pack)?;
                if self.has(Kind::Mod, &m.info.id) && !replace {
                    return Err(no(ALREADY));
                }
                self.save_mod(&m)?;
                Ok((Kind::Mod, m.info.id))
            }
        }
    }

    /// Everything a world needs, by id. A scenario or map of a mod is called `mod_id/its_id`. A scenario brings its own map and mods.
    pub fn loadout(&self, mods: &[String], scenario: Option<&str>, map: Option<&str>) -> Result<Loadout, Problems> {
        let mut ids = mods.to_vec();
        let mut source = None;
        if let Some(s) = scenario {
            source = Some(match from_mod(s) {
                Some((m, i)) => {
                    ids.push(m.clone());
                    let m = self.a_mod(&m)?;
                    if !m.scenarios().contains(&i) {
                        return Err(no(format!("There is no scenario \"{s}\" here.")));
                    }
                    m.scenario(&i)
                }
                None => self.scenario(s)?,
            });
        }
        self.gather(ids, source, map)
    }

    /// The same for a scenario that may not have been saved yet.
    pub fn gather(&self, mut ids: Vec<String>, source: Option<Source>, map: Option<&str>) -> Result<Loadout, Problems> {
        ids.extend(map.and_then(from_mod).map(|m| m.0));
        let card = source.as_ref().map(Source::card).transpose()?.unwrap_or_default();
        ids.extend(card.mods);
        ids.extend(source.as_ref().and_then(|s| s.home.clone()));
        ids.sort();
        ids.dedup();
        let mods = ids.iter().map(|id| {
            self.a_mod(id).map_err(|p| {
                p.into_iter()
                    .map(|p| Problem::plain(format!("{id}: {p}")))
                    .collect::<Problems>()
            })
        });
        let mods: Vec<Mod> = mods.collect::<Result<_, _>>()?;
        let wanted = map.map(String::from).or(card.map);
        let map = match wanted {
            None => None,
            Some(id) => {
                let home = source.as_ref().and_then(|s| s.home.clone());
                let place = from_mod(&id).or(home.map(|h| (h, id.clone())));
                let theirs = place.and_then(|(m, i)| mods.iter().find(|x| x.info.id == m)?.maps.get(&i).cloned());
                Some(match theirs {
                    Some(m) => m,
                    None => self.map(&id)?,
                })
            }
        };
        Loadout::new(mods, source, map)
    }
}

/// "mod_id/its_id" in two.
fn from_mod(id: &str) -> Option<(String, String)> {
    id.split_once('/').map(|(m, i)| (m.to_string(), i.to_string()))
}

/// Said when a mod would replace another one.
pub const ALREADY: &str = "There is a mod with this id already.";
