//! Mods and scenarios that a server uses: asked for part by part, checked, and kept for the next visit.
//!
//! Runs on the network thread. What comes out is a finished book, which the main thread only has to open.

use hm_content::Book;
use hm_mods::{Hash, Loadout, Looks, pack::ENDING};
use hm_protocol::*;
use hm_words::{known, mark, say};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

/// Parts asked for before the first of them has arrived. Makes up for a long way to the server.
const AHEAD: usize = 6;
/// No server needs this long for one part.
const PATIENCE: Duration = Duration::from_secs(30);
/// What earlier visits may take up on disk.
const SHELF: u64 = 64 * 1024 * 1024;

/// What a world is made of, for those who show it.
#[derive(Default)]
pub struct Cargo {
    pub book: Option<&'static Book>,
    pub looks: Looks,
    /// The mods by name and version.
    pub names: Vec<(String, String)>,
    /// What the mods say in other languages.
    pub speech: Vec<hm_words::po::File>,
}

impl std::fmt::Debug for Cargo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Cargo({:?})", self.names)
    }
}

/// How far the fetching has come.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    /// What is being fetched.
    pub name: String,
    pub got: u32,
    pub of: u32,
}

#[derive(Default)]
pub struct Luggage {
    /// Where earlier visits have left theirs. `None` for our own server.
    shelf: Option<PathBuf>,
    wanted: Vec<PackInfo>,
    have: Vec<Vec<u8>>,
    done: Vec<bool>,
    asked: Option<(u8, u16)>,
    heard: Option<Instant>,
    /// Everything is here and has been handed over.
    open: bool,
    /// Something has been handed over before, even if that was only the plain game. A world does not change its mods.
    ever: bool,
}

/// What to do after hearing from the server.
#[derive(Debug)]
pub enum Next {
    /// Send this.
    Ask(Vec<ClientMsg>),
    /// Nothing is missing. The cargo is new unless `None`.
    Ready(Option<Box<Cargo>>),
}

const NOT_AS_SAID: &str =
    mark!("The server sent mods that are not what it said they were, so this game does not use them");

impl Luggage {
    pub fn new(shelf: Option<PathBuf>) -> Self {
        Self {
            shelf,
            ..Self::default()
        }
    }

    pub fn is_waiting(&self) -> bool {
        !self.open && !self.wanted.is_empty()
    }

    /// The server has gone silent about it.
    pub fn is_stuck(&self) -> bool {
        self.is_waiting() && self.heard.is_some_and(|t| t.elapsed() > PATIENCE)
    }

    /// Parts that were asked for before a drop will not come any more.
    pub fn start_over(&mut self) {
        self.asked = None;
        for (n, done) in self.done.iter().enumerate() {
            if !done {
                self.have[n].clear();
            }
        }
    }

    pub fn progress(&self) -> Progress {
        let at = self.done.iter().position(|d| !d);
        Progress {
            name: at.map(|n| self.wanted[n].name.clone()).unwrap_or_default(),
            got: self.have.iter().map(|b| b.len() as u32).sum(),
            of: self.wanted.iter().map(|p| p.size).sum(),
        }
    }

    /// The lobby says what this world needs.
    pub fn lobby(&mut self, packs: &[PackInfo]) -> Result<Next, String> {
        if self.open && self.wanted == packs {
            return Ok(Next::Ready(None));
        }
        if self.is_waiting() && self.wanted == packs && self.asked.is_some() {
            return Ok(Next::Ask(Vec::new()));
        }
        if self.ever && self.wanted != packs {
            return Err(say!("This server now plays with other mods. Please join it again"));
        }
        if !acceptable(packs) {
            return Err(say!(
                "This server wants to send more than this game accepts, so you cannot join it"
            ));
        }
        if self.wanted != packs {
            self.wanted = packs.to_vec();
            self.have = packs.iter().map(|p| self.take_down(p).unwrap_or_default()).collect();
            self.done = self.have.iter().map(|b| !b.is_empty()).collect();
        }
        self.open = false;
        self.asked = None;
        self.heard = Some(Instant::now());
        self.go_on()
    }

    pub fn part(&mut self, pack: u8, part: u16, bytes: &[u8]) -> Result<Next, String> {
        let n = usize::from(pack);
        let Some(info) = self.wanted.get(n).filter(|_| !self.open) else {
            // Nobody has asked. An honest server does not do this.
            return Err(known(NOT_AS_SAID, &[]));
        };
        let left = info.size as usize - self.have[n].len();
        let next = self.have[n].len() / PACK_PART;
        if self.done[n] || usize::from(part) != next || bytes.len() != left.min(PACK_PART) {
            return Err(known(NOT_AS_SAID, &[]));
        }
        self.have[n].extend(bytes);
        self.heard = Some(Instant::now());
        if bytes.len() == left {
            if Hash::of(&self.have[n]).0 != info.hash {
                return Err(known(NOT_AS_SAID, &[]));
            }
            self.done[n] = true;
            self.put_away(n);
        }
        self.go_on()
    }

    fn go_on(&mut self) -> Result<Next, String> {
        if self.done.iter().all(|d| *d) {
            self.open = true;
            return self.unpack().map(|c| Next::Ready(Some(Box::new(c))));
        }
        // Everything still to come, in order, up to a few parts beyond what has arrived.
        let all = (0..self.wanted.len()).filter(|n| !self.done[*n]).flat_map(|n| {
            let from = self.have[n].len() / PACK_PART;
            (from as u16..self.wanted[n].parts()).map(move |part| (n as u8, part))
        });
        let new: Vec<_> = all.take(AHEAD).filter(|p| self.asked.is_none_or(|a| *p > a)).collect();
        self.asked = new.last().copied().or(self.asked);
        let ask = new.into_iter().map(|(pack, part)| ClientMsg::WantPack { pack, part });
        Ok(Next::Ask(ask.collect()))
    }

    fn unpack(&mut self) -> Result<Cargo, String> {
        let words = |p: hm_mods::Problems| {
            let first = p.first().map(|p| p.said()).unwrap_or_default();
            say!(
                "This server plays with mods that this game cannot use. {why}",
                why = first
            )
        };
        let l = Loadout::from_packs(&self.have).map_err(words)?;
        self.ever = true;
        // They are on disk, or a moment away. The book is what counts.
        self.have.iter_mut().for_each(|b| *b = Vec::new());
        Ok(Cargo {
            book: l.book().map_err(words)?,
            looks: l.looks(),
            names: (l.mods().iter())
                .map(|m| (m.info.name.clone(), m.info.version.clone()))
                .collect(),
            speech: l.mods().iter().flat_map(|m| m.speech.clone()).collect(),
        })
    }

    fn place(&self, hash: &[u8; 32]) -> Option<PathBuf> {
        Some(self.shelf.as_ref()?.join(format!("{}.{ENDING}", Hash(*hash).hex())))
    }

    /// From an earlier visit, if it is still what it was.
    fn take_down(&self, info: &PackInfo) -> Option<Vec<u8>> {
        let path = self.place(&info.hash)?;
        if fs::symlink_metadata(&path).ok()?.len() != u64::from(info.size) {
            return None;
        }
        let bytes = fs::read(&path).ok()?;
        (Hash::of(&bytes).0 == info.hash).then_some(bytes)
    }

    /// For the next visit. If it does not work out, it is fetched again then.
    fn put_away(&self, n: usize) {
        let (Some(dir), Some(path)) = (&self.shelf, self.place(&self.wanted[n].hash)) else {
            return;
        };
        let _ = fs::create_dir_all(dir);
        make_room(dir, SHELF.saturating_sub(self.have[n].len() as u64));
        let draft = path.with_extension("tmp");
        if fs::write(&draft, &self.have[n])
            .and_then(|()| fs::rename(&draft, &path))
            .is_err()
        {
            let _ = fs::remove_file(&draft);
        }
    }
}

/// Removes the oldest packs until the others take up no more than `most`. Files that are not ours are left alone.
fn make_room(dir: &Path, most: u64) {
    let is_ours = |name: &str| {
        let stem = name.strip_suffix(&format!(".{ENDING}"));
        stem.is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    let Ok(all) = fs::read_dir(dir) else { return };
    let all = all.flatten().filter(|e| e.file_name().to_str().is_some_and(is_ours));
    let mut all: Vec<(SystemTime, u64, PathBuf)> = all
        .filter_map(|e| {
            let m = e.metadata().ok().filter(|m| m.is_file())?;
            Some((m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len(), e.path()))
        })
        .collect();
    all.sort();
    let mut sum: u64 = all.iter().map(|f| f.1).sum();
    for (_, len, path) in all {
        if sum <= most {
            break;
        }
        if fs::remove_file(path).is_ok() {
            sum -= len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hm_mods::Library;

    /// What a server has to give, and what its lobby says about it.
    fn offer() -> (Vec<PackInfo>, Vec<Vec<u8>>) {
        let l = Library::new("/nowhere").loadout(&["ferry_tales".into()], Some("lamplighters"), None);
        let packs = l.unwrap().packs();
        let info = |r: &hm_mods::Ref| PackInfo {
            name: r.name.clone(),
            version: r.version.clone(),
            scenario: r.kind == hm_mods::Kind::Scenario,
            size: r.size,
            hash: r.hash.0,
        };
        (
            packs.iter().map(|p| info(&p.0)).collect(),
            packs.into_iter().map(|p| p.1).collect(),
        )
    }

    fn fetch(l: &mut Luggage, info: &[PackInfo], bytes: &[Vec<u8>]) -> (Box<Cargo>, usize) {
        let mut next = l.lobby(info).unwrap();
        let mut asked = 0;
        let mut queue = std::collections::VecDeque::new();
        loop {
            match next {
                Next::Ready(c) => return (c.expect("new"), asked),
                Next::Ask(more) => {
                    asked += more.len();
                    queue.extend(more);
                }
            }
            let Some(ClientMsg::WantPack { pack, part }) = queue.pop_front() else {
                panic!("stuck")
            };
            let b = bytes[pack as usize].chunks(PACK_PART).nth(part as usize).unwrap();
            next = l.part(pack, part, b).unwrap();
        }
    }

    #[test]
    fn fetched_once_and_kept() {
        let dir = std::env::temp_dir().join(format!("hearthmoor-packs-{}", std::process::id()));
        let (info, bytes) = offer();
        let mut l = Luggage::new(Some(dir.clone()));
        let (cargo, asked) = fetch(&mut l, &info, &bytes);
        assert_eq!(asked, info.iter().map(|p| p.parts() as usize).sum::<usize>());
        assert_eq!(cargo.book.unwrap().added_buildings, 2);
        assert_eq!(cargo.looks.buildings.len(), 2);
        assert!(matches!(l.lobby(&info), Ok(Next::Ready(None))));
        // Other mods than before are for people who have not been playing yet.
        assert!(l.lobby(&info[..1]).is_err());
        let again = Luggage::new(Some(dir.clone())).lobby(&info);
        assert!(matches!(again, Ok(Next::Ready(Some(_)))));
        // Somebody has been at it.
        let path = l.place(&info[0].hash).unwrap();
        let mut bad = fs::read(&path).unwrap();
        bad[40] ^= 1;
        fs::write(&path, bad).unwrap();
        assert_eq!(
            fetch(&mut Luggage::new(Some(dir.clone())), &info, &bytes).1,
            info[0].parts() as usize
        );
        fs::write(dir.join("notes.txt"), "mine").unwrap();
        make_room(&dir, 0);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_file(dir.join("notes.txt")).unwrap();
        fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn a_dishonest_server_is_refused() {
        let (info, bytes) = offer();
        let start = || {
            let mut l = Luggage::new(None);
            assert!(matches!(l.lobby(&info), Ok(Next::Ask(_))));
            l
        };
        let first = &bytes[0][..PACK_PART.min(bytes[0].len())];
        assert!(start().part(0, 1, first).is_err(), "another part");
        assert!(start().part(1, 0, first).is_err(), "another length");
        assert!(start().part(7, 0, first).is_err(), "another pack");
        assert!(start().part(0, 0, &first[1..]).is_err(), "too little");
        let mut wrong = first.to_vec();
        wrong[30] ^= 1;
        let mut l = start();
        let end = l.part(0, 0, &wrong);
        assert!(end.is_err() || first.len() < bytes[0].len(), "other bytes");
        // Too much altogether.
        let big = |size: u32, n: usize| {
            vec![
                PackInfo {
                    size,
                    ..info[0].clone()
                };
                n
            ]
        };
        for bad in [big(u32::MAX, 1), big(MAX_PACK as u32, 5), big(0, 1), big(1, 40)] {
            assert!(Luggage::new(None).lobby(&bad).is_err());
        }
        // The right bytes, but nothing this game can read.
        let junk = b"HEARTHPKjunk".to_vec();
        let lie = PackInfo {
            size: junk.len() as u32,
            hash: Hash::of(&junk).0,
            ..info[0].clone()
        };
        let mut l = Luggage::new(None);
        l.lobby(&[lie]).unwrap();
        assert!(l.part(0, 0, &junk).unwrap_err().contains("cannot use"));
    }

    #[test]
    fn worlds_without_mods_need_nothing() {
        let mut l = Luggage::new(None);
        let Ok(Next::Ready(Some(c))) = l.lobby(&[]) else {
            panic!()
        };
        assert!(c.book.is_none() && c.names.is_empty());
        assert!(matches!(l.lobby(&[]), Ok(Next::Ready(None))));
    }
}
