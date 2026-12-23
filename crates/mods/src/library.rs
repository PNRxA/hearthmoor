//! Maps, scenarios and mods on disk: the only place in this crate that touches files. It opens nothing outside its folder, follows no
//! links, and makes up no names: every one is an id, or one of the few that a mod may have.
//!
//! ```text
//! maps/<id>.toml   scenarios/<id>.toml   mods/<id>/mod.toml ...   mods/<id>.hearthpack
//! ```

use crate::{
    Kind, Loadout, MapFile, Mod, Pack, limits,
    pack::{ENDING, Files, belongs},
    package::compile,
    read::{Pen, Problem, Problems, is_device, is_id},
    rules, samples,
    scenario::Source,
};
use hm_words::say;
use std::{
    fs, io,
    io::{Read, Write},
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
    no(say!("The file could not be read or written: {e}.", e = e.to_string()))
}
fn all(p: &Problems) -> Vec<String> {
    p.iter().map(Problem::said).collect()
}

/// Reads a plain file, but not more of it than `most` bytes.
fn slurp(path: &Path, most: usize) -> io::Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::Error::other(say!("it is not a plain file")));
    }
    let mut out = Vec::new();
    fs::File::open(path)?.take(most as u64 + 1).read_to_end(&mut out)?;
    if out.len() > most {
        return Err(io::Error::other(say!(
            "it is larger than {most} KB",
            most = most / 1024
        )));
    }
    Ok(out)
}

/// Writes beside the old file first and looks whether all of it has arrived, so that neither a power cut nor a full disk costs anybody
/// their map.
fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let draft = path.with_extension("tmp");
    let done = write(&draft, bytes).and_then(|()| fs::rename(&draft, path));
    if done.is_err() {
        let _ = fs::remove_file(&draft);
    }
    done
}

/// Writes a file and reads it back.
fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut f = fs::File::create(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    if fs::read(path)? != bytes {
        return Err(io::Error::other(say!(
            "what was written is not what the disk gives back"
        )));
    }
    Ok(())
}

/// A folder of our own, and not a link to one of somebody else's.
fn is_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// Removes whatever is there. Of a link only the link goes, not what is behind it.
fn clear(path: &Path) -> io::Result<()> {
    let done = match fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(e) => Err(e),
    };
    done.or_else(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            Ok(())
        } else {
            Err(e)
        }
    })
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
    for sub in ["", "maps/", "scenarios/", "art/", "lang/"] {
        let inside = dir.join(sub.trim_end_matches('/'));
        // The folder of a mod may itself be a link that its maker has put there. Those within could lead anywhere.
        if !sub.is_empty() && !is_folder(&inside) {
            continue;
        }
        for n in names(&inside, false) {
            let name = format!("{sub}{n}");
            if !belongs(Kind::Mod, &name) {
                if !n.starts_with('.')
                    && (n.ends_with(".toml")
                        || sub == "art/" && n.ends_with(".png")
                        || sub == "lang/" && n.ends_with(".po"))
                {
                    let what = say!(
                        "No file of this name belongs here. Names have only small letters, digits and underscores."
                    );
                    problems.push(Problem::new(&name, "", what));
                }
                continue;
            }
            let bytes = slurp(&dir.join(&name), limits::FILE);
            let bytes = bytes.map_err(|e| {
                vec![Problem::new(
                    &name,
                    "",
                    say!("This file cannot be read: {e}.", e = e.to_string()),
                )]
            })?;
            sum += bytes.len();
            if sum > limits::PACK || files.len() >= limits::FILES {
                return Err(no(say!(
                    "The folder has more than {most} KB in it.",
                    most = limits::PACK / 1024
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
            return Err(no(crate::read::id_rule()));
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
                for n in names(&self.dir(kind), true) {
                    n.strip_prefix(OLD).filter(|id| is_id(id)).inspect(|id| self.mend(id));
                }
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
        if !path.exists() {
            let missing = || {
                no(match kind {
                    Kind::Map => say!("There is no map \"{id}\" here.", id),
                    Kind::Scenario => say!("There is no scenario \"{id}\" here.", id),
                    Kind::Mod => say!("There is no mod \"{id}\" here.", id),
                })
            };
            return samples::text(kind, id).map(<[u8]>::to_vec).ok_or_else(missing);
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
        self.mend(id);
        let m = if is_folder(&dir) {
            Mod::from_files(folder(&dir)?)?
        } else if self.packed(id).exists() {
            let bytes = slurp(&self.packed(id), limits::PACK + 64 * 1024).map_err(|e| failed(&e))?;
            Mod::open(Pack::read(&bytes).map_err(|p| vec![p])?)?
        } else {
            Mod::from_files(samples::files(id).ok_or_else(|| no(say!("There is no mod \"{id}\" here.", id)))?)?
        };
        if m.info.id != id {
            let what = say!("The folder is called \"{id}\", so this has to be the same.", id);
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
            Kind::Scenario => match self.scenario(id) {
                Ok(s) => {
                    match s.card() {
                        Ok(c) => (e.name, e.author, e.about) = (c.name, c.author, c.tagline),
                        // Even one that is full of mistakes is easier to find by its name.
                        Err(_) => e.name = s.name().unwrap_or(e.name),
                    }
                    // All of it, for whoever wants to play it reads every field.
                    e.problems = all(&self.gather(Vec::new(), Some(s), None).err().unwrap_or_default());
                }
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
        let id = if is_device(&id) {
            format!("{id}_{}", kind.id())
        } else {
            id
        };
        let taken = |id: &str| self.has(kind, id) || samples::ids(kind).any(|s| s == id);
        let more = (2..10_000).map(|n| format!("{id}_{n}"));
        std::iter::once(id.clone())
            .chain(more)
            .find(|id| !taken(id))
            .unwrap_or(id)
    }

    pub fn save_map(&self, id: &str, m: &MapFile) -> Result<(), Problems> {
        let (path, text) = (self.path(Kind::Map, id)?, m.write());
        // Whatever is saved has to open again. If it would not, the old file stays.
        MapFile::read(&format!("maps/{id}.toml"), text.as_bytes())?;
        put(&path, text.as_bytes()).map_err(|e| failed(&e))
    }
    pub fn save_scenario(&self, id: &str, s: &Source) -> Result<(), Problems> {
        let (path, text) = (self.path(Kind::Scenario, id)?, s.text());
        Source::read(&format!("scenarios/{id}.toml"), text.as_bytes()).map_err(|p| vec![p])?;
        put(&path, text.as_bytes()).map_err(|e| failed(&e))
    }
    /// Keeps the files of a mod as they are. An older one stays until all of the new one is there.
    pub fn save_mod(&self, m: &Mod) -> Result<(), Problems> {
        let id = &m.info.id;
        let path = self.path(Kind::Mod, id)?;
        self.mend(id);
        let (new, old) = (self.beside(NEW, id), self.beside(OLD, id));
        let lay_out = || -> io::Result<()> {
            clear(&new)?;
            for (name, bytes) in &m.pack.files {
                // `Pack::new` has made sure of it. It costs nothing to look again before writing.
                if belongs(Kind::Mod, name) {
                    let file = new.join(name);
                    file.parent().map_or(Ok(()), fs::create_dir_all)?;
                    write(&file, bytes)?;
                }
            }
            clear(&old)
        };
        let swap = || -> io::Result<()> {
            if fs::symlink_metadata(&path).is_ok() {
                fs::rename(&path, &old)?;
            }
            fs::rename(&new, &path)
        };
        if let Err(e) = lay_out().and_then(|()| swap()) {
            let _ = clear(&new);
            self.mend(id);
            return Err(failed(&e));
        }
        // From here on the new one counts, whatever else is still lying around.
        let _ = clear(&old);
        let _ = fs::remove_file(self.packed(id));
        Ok(())
    }
    fn beside(&self, what: &str, id: &str) -> PathBuf {
        self.dir(Kind::Mod).join(format!("{what}{id}"))
    }
    /// Puts back what [`Self::save_mod`] has moved aside, if the game was cut off before the new one was in its place.
    fn mend(&self, id: &str) {
        let (path, old) = (self.dir(Kind::Mod).join(id), self.beside(OLD, id));
        if fs::symlink_metadata(&path).is_err() && fs::symlink_metadata(&old).is_ok() {
            let _ = fs::rename(old, path);
        }
    }

    /// What the scenarios are called that are played on this map. If it comes with the game, they can do without the player's.
    pub fn played_on(&self, map: &str) -> Vec<String> {
        if samples::ids(Kind::Map).any(|s| s == map) {
            return Vec::new();
        }
        let all = self.ids(Kind::Scenario).into_iter();
        all.filter_map(|id| {
            let s = self.scenario(&id).ok()?;
            let on = s.table.get("map").and_then(toml::Value::as_str) == Some(map);
            on.then(|| s.name().unwrap_or(id))
        })
        .collect()
    }

    /// Only what the player owns. It is no mistake if there is nothing.
    pub fn delete(&self, kind: Kind, id: &str) -> Result<(), Problems> {
        let path = self.path(kind, id)?;
        let done = match kind {
            Kind::Mod => {
                let _ = fs::remove_file(self.packed(id));
                // Or it would come back.
                let _ = clear(&self.beside(OLD, id));
                clear(&path)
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
                // Nobody has any use for one that cannot be played.
                let l = self.gather(Vec::new(), Some(s.clone()), None)?;
                // The map of a mod comes with that mod.
                let own = |m: &String| from_mod(m).is_none() && theirs(m, &s, l.mods()).is_none();
                if let Some(m) = s.card()?.map.filter(own) {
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
                // The map of a mod is not in here, but with that mod.
                let with_mod =
                    |m: &String| from_mod(m).is_some() || s.home.is_some() && pack.file("map.toml").is_empty();
                let map = (card.map.as_ref().filter(|m| !with_mod(m)))
                    .map(|_| MapFile::read("map.toml", pack.file("map.toml")))
                    .transpose()?;
                self.look_over(&s, &card.mods, map.as_ref())?;
                if let Some(m) = map {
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
                    return Err(no(already()));
                }
                self.save_mod(&m)?;
                Ok((Kind::Mod, m.info.id))
            }
        }
    }

    /// Whether a scenario from somebody else makes sense. Its mods may still be missing, and then so are their names.
    fn look_over(&self, s: &Source, mods: &[String], map: Option<&MapFile>) -> Result<(), Problems> {
        let mut ids: Vec<&String> = mods.iter().chain(&s.home).collect();
        ids.sort();
        ids.dedup();
        let here: Vec<Mod> = ids.iter().filter_map(|id| self.a_mod(id).ok()).collect();
        let mut wrong = map.map(|m| s.on_map(m)).unwrap_or_default();
        let refs: Vec<&Mod> = here.iter().collect();
        wrong.extend(compile(&refs, Some(s), &Pen::dry()).err().unwrap_or_default());
        if here.len() < ids.len() {
            wrong.retain(|p| !rules::may_need_a_mod(p));
        }
        if wrong.is_empty() { Ok(()) } else { Err(wrong) }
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
                        return Err(no(say!("There is no scenario \"{s}\" here.", s)));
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
        ids.extend(card.map.as_deref().and_then(from_mod).map(|m| m.0));
        ids.extend(card.mods);
        ids.extend(source.as_ref().and_then(|s| s.home.clone()));
        ids.sort();
        ids.dedup();
        let mods = ids.iter().map(|id| {
            self.a_mod(id).map_err(|p| {
                p.into_iter()
                    .map(|p| Problem::plain(format!("{id}: {}", p.said())))
                    .collect::<Problems>()
            })
        });
        let mods: Vec<Mod> = mods.collect::<Result<_, _>>()?;
        let wanted = map.map(String::from).or(card.map);
        let map = match wanted {
            None => None,
            Some(id) => {
                let plain = Source::default();
                Some(match theirs(&id, source.as_ref().unwrap_or(&plain), &mods) {
                    Some(m) => m.clone(),
                    None if from_mod(&id).is_some() => return Err(no(say!("There is no map \"{id}\" here.", id))),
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

/// The map that a scenario asks for, if it is one of a mod.
fn theirs<'a>(id: &str, s: &Source, mods: &'a [Mod]) -> Option<&'a MapFile> {
    let (m, i) = from_mod(id).or_else(|| Some((s.home.clone()?, id.to_string())))?;
    mods.iter().find(|x| x.info.id == m)?.maps.get(&i)
}

/// In front of the folders that a mod is changed with. No id begins like this.
const NEW: &str = ".new_";
const OLD: &str = ".old_";

/// Said when a mod would replace another one.
pub fn already() -> String {
    say!("There is a mod with this id already.")
}
