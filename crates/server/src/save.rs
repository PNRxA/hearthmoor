//! Save files: a small container around the simulation's own bytes plus who ruled what.
//!
//! Layout: magic, format version (u32 LE), length of the sessions block (u64 LE), sessions (postcard),
//! simulation bytes, SHA-256 of everything before it.

use crate::{away::Away, kept::Kept, proof::WorldSeed};
use anyhow::{Context, Result, bail, ensure};
use hm_protocol::CivId;
use hm_words::say;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    ffi::OsString,
    fs::{self, File, TryLockError},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

const MAGIC: &[u8; 8] = b"HEARTHSV";
const FORMAT: u32 = 5;
const HEADER: usize = 20;
const BACKUPS: u32 = 3;

/// SHA-256 of a player's secret token. The token itself is never stored.
pub type TokenHash = [u8; 32];

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Sessions {
    pub accounts: HashMap<TokenHash, Account>,
    /// What each civ last saw of tiles and buildings that are now out of sight.
    pub memories: Vec<(CivId, crate::view::SavedMemory)>,
    /// When a human last ruled each civ, by [`Clock`].
    pub last_ruled: BTreeMap<CivId, u64>,
    /// [`Clock`] time of this save.
    pub saved_at: u64,
    /// The mods and the like that this world needs.
    pub kept: Kept,
    /// Realms whose rulers are all gone, and what has happened since. Follows the rest in the save, so that saves
    /// from before it existed still load.
    #[serde(skip)]
    pub away: BTreeMap<CivId, Away>,
    /// Tells this world from all others, see [`crate::proof::WorldKey`]. Last in the save for the same reason.
    /// Older saves get one when they are loaded.
    #[serde(skip)]
    pub world: Option<WorldSeed>,
}

impl Sessions {
    pub fn pack(&self) -> Result<Vec<u8>> {
        let mut bytes = postcard::to_stdvec(self)?;
        bytes.extend(postcard::to_stdvec(&self.away)?);
        bytes.extend(self.world.unwrap_or_default());
        Ok(bytes)
    }

    fn unpack(bytes: &[u8]) -> Result<Self> {
        let (mut sessions, rest) = postcard::take_from_bytes::<Self>(bytes)?;
        if !rest.is_empty() {
            let (away, rest) = postcard::take_from_bytes(rest)?;
            sessions.away = away;
            sessions.world = rest.try_into().ok().filter(|seed| *seed != [0; 32]);
        }
        Ok(sessions)
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Account {
    /// The civ this player returns to.
    pub civ: Option<CivId>,
    /// Every civ they have ever been let into.
    pub ruled: Vec<CivId>,
    /// Name of the realm somebody else took over while they were away, until they have been told.
    pub lost: Option<String>,
}

/// Milliseconds since 1970 that never run backwards. The system clock is read once, at startup, to learn how long
/// the server was down; later changes to it have no effect, and a clock that is behind the save counts as no time.
pub struct Clock {
    base: u64,
    started: Instant,
}

impl Clock {
    pub fn start(saved_at: u64) -> Self {
        let wall = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        Self::starting_at(saved_at, wall)
    }

    fn starting_at(saved_at: u64, wall: Duration) -> Self {
        Self {
            base: saved_at.max(wall.as_millis() as u64),
            started: Instant::now(),
        }
    }

    pub fn now(&self) -> u64 {
        self.base.saturating_add(self.started.elapsed().as_millis() as u64)
    }
}

/// Exclusive owner of one save file and its backups.
pub struct Store {
    path: PathBuf,
    _lock: Lock,
}

/// Keeps other servers away from a file for as long as it exists.
pub struct Lock {
    path: PathBuf,
    file: Option<File>,
}

impl Lock {
    pub fn new(of: &Path) -> Result<Self> {
        let path = with_suffix(of, ".lock");
        // Without emptying it: Windows may refuse that while another server holds the lock.
        let mut options = File::options();
        options.write(true).create(true).truncate(false);
        let file = options
            .open(&path)
            .with_context(|| format!("creating {}", path.display()))?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => bail!(say!(
                "{file} is in use by another server",
                file = of.display().to_string()
            )),
            // Some network file systems cannot lock; carry on without.
            Err(TryLockError::Error(e)) => tracing::warn!("cannot lock {}: {e}", path.display()),
        }
        Ok(Self { path, file: Some(file) })
    }
}

/// Whether a server has a [`Lock`] on this file.
pub fn is_locked(of: &Path) -> bool {
    let lock = File::options().write(true).open(with_suffix(of, ".lock"));
    lock.is_ok_and(|f| matches!(f.try_lock(), Err(TryLockError::WouldBlock)))
}

impl Drop for Lock {
    fn drop(&mut self) {
        self.file = None;
        let _ = fs::remove_file(&self.path);
    }
}

pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut s = OsString::from(path);
    s.push(suffix);
    s.into()
}

/// Renames, replacing what is there. On Windows this fails while anyone looks at either file, and virus scanners and
/// backup programs look at new files at once, so it is worth a few tries.
fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut tries = if cfg!(windows) { 20 } else { 0 };
    loop {
        match fs::rename(from, to) {
            Err(e) if e.kind() == ErrorKind::PermissionDenied && tries > 0 => {
                tries -= 1;
                std::thread::sleep(Duration::from_millis(50));
            }
            done => return done,
        }
    }
}

impl Store {
    /// Locks the save so that two servers can never write the same file.
    pub fn open(path: PathBuf) -> Result<Self> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let lock = Lock::new(&path)?;
        Ok(Self { path, _lock: lock })
    }

    /// `None` if there is no save yet. A save that exists but cannot be read is an error, never overwritten.
    pub fn load(&self) -> Result<Option<(Sessions, Vec<u8>)>> {
        let bytes = match fs::read(&self.path) {
            Ok(b) => b,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).with_context(|| format!("reading {}", self.path.display())),
        };
        unpack(&bytes)
            .with_context(|| {
                say!(
                    "cannot load {file}; it was left untouched. Earlier versions are in {file}.bak1 to .bak{last}",
                    file = self.path.display().to_string(),
                    last = BACKUPS
                )
            })
            .map(Some)
    }

    /// Replaces the save atomically and rotates the previous ones into `.bak1`, `.bak2`, ...
    pub fn write(&self, sessions: &[u8], sim: &[u8]) -> Result<()> {
        let tmp = with_suffix(&self.path, ".tmp");
        let mut f = File::create(&tmp).with_context(|| format!("creating {}", tmp.display()))?;
        f.write_all(&pack(sessions, sim))?;
        f.sync_all()?;
        drop(f);
        if self.path.exists() {
            let bak = |n: u32| with_suffix(&self.path, &format!(".bak{n}"));
            for n in (1..BACKUPS).rev() {
                let _ = fs::rename(bak(n), bak(n + 1));
            }
            // Link rather than move, so there is no moment without a main save.
            let _ = fs::remove_file(bak(1));
            if fs::hard_link(&self.path, bak(1)).is_err() {
                fs::copy(&self.path, bak(1)).context("backing up the previous save")?;
            }
        }
        replace(&tmp, &self.path).with_context(|| format!("replacing {}", self.path.display()))?;
        #[cfg(unix)]
        if let Some(dir) = self.path.parent().filter(|d| !d.as_os_str().is_empty()) {
            let _ = File::open(dir).and_then(|d| d.sync_all());
        }
        Ok(())
    }
}

fn pack(sessions: &[u8], sim: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER + sessions.len() + sim.len() + 32);
    out.extend(MAGIC);
    out.extend(FORMAT.to_le_bytes());
    out.extend((sessions.len() as u64).to_le_bytes());
    out.extend(sessions);
    out.extend(sim);
    let sum = Sha256::digest(&out);
    out.extend(sum);
    out
}

fn unpack(bytes: &[u8]) -> Result<(Sessions, Vec<u8>)> {
    ensure!(
        bytes.len() >= HEADER + 32 && bytes.starts_with(MAGIC),
        say!("this is not a Hearthmoor save")
    );
    let format = u32::from_le_bytes(bytes[8..12].try_into()?);
    ensure!(
        format == FORMAT,
        say!(
            "this save was made by a different version of Hearthmoor (file format {found}, this game reads {expected})",
            found = format,
            expected = FORMAT
        )
    );
    let (body, sum) = bytes.split_at(bytes.len() - 32);
    ensure!(Sha256::digest(body)[..] == *sum, say!("the file is damaged"));
    let len = u64::from_le_bytes(bytes[12..20].try_into()?) as usize;
    let (sessions, sim) = body[HEADER..]
        .split_at_checked(len)
        .with_context(|| say!("the file is damaged"))?;
    let sessions = Sessions::unpack(sessions).map_err(|e| match hm_sim::Sim::readable(sim) {
        // Say what is really wrong, should a change of the sessions ever go without a new format again.
        Err(v @ hm_sim::LoadError::Version { .. }) => v.into(),
        _ => e.context("reading sessions"),
    })?;
    Ok((sessions, sim.to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sessions() -> Vec<u8> {
        let mut s = Sessions::default();
        s.accounts.insert(
            [7; 32],
            Account {
                civ: Some(CivId(3)),
                ruled: vec![CivId(3)],
                lost: None,
            },
        );
        postcard::to_stdvec(&s).unwrap()
    }

    #[test]
    fn round_trip_backups_and_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/world.sav");
        let store = Store::open(path.clone()).unwrap();
        assert!(Store::open(path.clone()).is_err(), "locked");
        assert!(store.load().unwrap().is_none());
        for i in 0..6u8 {
            store.write(&sessions(), &[i]).unwrap();
        }
        let (s, sim) = store.load().unwrap().unwrap();
        assert_eq!((s.accounts[&[7; 32]].civ, sim), (Some(CivId(3)), vec![5]));
        for n in 1..=3u8 {
            let bak = fs::read(with_suffix(&path, &format!(".bak{n}"))).unwrap();
            assert_eq!(unpack(&bak).unwrap().1, [5 - n]);
        }
        drop(store);
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 4, "no litter");
        Store::open(path).unwrap();
    }

    #[test]
    fn older_saves_are_told_apart_from_damaged_ones() {
        let reseal = |mut b: Vec<u8>| {
            b.truncate(b.len() - 32);
            let sum = Sha256::digest(&b);
            b.extend(sum);
            b
        };
        let why = |b: &[u8]| {
            unpack(b)
                .err()
                .map(|e| hm_words::english(&format!("{e:#}")))
                .unwrap_or_default()
        };
        let sim = hm_sim::Sim::new(hm_sim::SimConfig {
            width: 128,
            height: 128,
            ..Default::default()
        })
        .save();
        // The format before what players remember of the land had floods and fires in it.
        let mut old = pack(&sessions(), &sim);
        old[8..12].copy_from_slice(&3u32.to_le_bytes());
        assert!(why(&reseal(old)).contains("different version of Hearthmoor (file format 3"));
        // Sessions nobody can read, next to a world of another version: the version is to blame.
        let mut other = sim.clone();
        let at = other.len() - hm_sim::Sim::readable(&sim).unwrap().len() - 4;
        other[at..at + 4].copy_from_slice(&8u32.to_le_bytes());
        assert!(why(&pack(&[0xff; 9], &other)).contains("different version of Hearthmoor (save format 8"));
        assert!(why(&pack(&[0xff; 9], &sim)).contains("reading sessions"));
    }

    #[test]
    fn absences_are_saved_and_optional() {
        let mut s = Sessions::unpack(&sessions()).expect("saves from before they existed load");
        assert!(s.away.is_empty() && s.accounts.len() == 1);
        let sim = hm_sim::Sim::new(hm_sim::SimConfig {
            width: 128,
            height: 128,
            ..Default::default()
        });
        s.away.insert(CivId(0), Away::new(&sim, CivId(0)).unwrap());
        // As saved before worlds had a number of their own.
        let mut older = s.pack().unwrap();
        older.truncate(older.len() - 16);
        let older = Sessions::unpack(&older).unwrap();
        assert_eq!((older.away.len(), older.world), (1, None));
        s.world = Some([9; 32]);
        let s = Sessions::unpack(&s.pack().unwrap()).unwrap();
        assert_eq!((s.away.len(), s.accounts.len(), s.world), (1, 1, Some([9; 32])));
    }

    #[test]
    fn clocks_never_run_backwards() {
        let day = 24 * 3600 * 1000;
        let at = |days: u64| Duration::from_millis(days * day);
        // Down for two days.
        let now = Clock::starting_at(100 * day, at(102)).now() - 100 * day;
        assert!((2 * day..2 * day + 1000).contains(&now));
        // Started with a dead clock battery, then saved and restarted with the right time: one day away is one day.
        let saved = Clock::starting_at(100 * day, at(0)).now();
        assert!((100 * day..100 * day + 1000).contains(&saved));
        assert_eq!((Clock::starting_at(saved, at(101)).now() - saved + 1000) / day, 1);
        Clock::starting_at(u64::MAX, at(1)).now();
    }

    #[test]
    fn damage_is_detected() {
        let good = pack(&sessions(), b"world");
        assert!(unpack(&good).is_ok());
        for i in 0..good.len() {
            let mut bad = good.clone();
            bad[i] ^= 1;
            assert!(unpack(&bad).is_err());
            assert!(unpack(&good[..i]).is_err());
        }
    }

    #[test]
    fn older_files_say_so() {
        let mut old = pack(&sessions(), b"world");
        old[8] = 2;
        let text = unpack(&old).err().expect("cannot be read").to_string();
        assert!(text.contains("different version"), "{text}");
    }
}
