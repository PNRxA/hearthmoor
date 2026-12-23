//! Several files in one: what is exported, imported, and sent to whoever joins. Nothing in it is compressed, so it is never larger than
//! it looks, and no name in it is used before it has been compared with the few there may be.
//!
//! `HMPACK` and the format, kind, number of files, then for each file its name and contents with their lengths, then the SHA-256 of all
//! that. Files are in the order of their names, so the same files always make the same pack.

use crate::{
    limits,
    read::{Problem, is_id},
};
use hm_words::say;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fmt};

const MAGIC: &[u8; 8] = b"HMPACK\x00\x01";
/// The ending of an exported file.
pub const ENDING: &str = "hearthpack";

pub type Files = BTreeMap<String, Vec<u8>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Map,
    Scenario,
    Mod,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Map, Kind::Scenario, Kind::Mod];
    pub const fn id(self) -> &'static str {
        match self {
            Kind::Map => "map",
            Kind::Scenario => "scenario",
            Kind::Mod => "mod",
        }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }
}

/// SHA-256.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hash(pub [u8; 32]);

impl Hash {
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }
    pub fn hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }
}
impl fmt::Debug for Hash {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

/// The language of a file such as `lang/pt-br.po`: small letters, digits and hyphens.
pub(crate) fn language(name: &str) -> Option<&str> {
    let code = name.strip_prefix("lang/")?.strip_suffix(".po")?;
    let fine = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-';
    ((2..=12).contains(&code.len()) && code.bytes().all(fine) && !code.starts_with('-')).then_some(code)
}

/// Whether a file of this name has any business in a pack of this kind.
pub fn belongs(kind: Kind, name: &str) -> bool {
    let within = |dir: &str, ending: &str| {
        let id = name.strip_prefix(dir).and_then(|n| n.strip_suffix(ending));
        id.is_some_and(is_id)
    };
    match kind {
        Kind::Map => name == "map.toml",
        Kind::Scenario => matches!(name, "map.toml" | "scenario.toml"),
        Kind::Mod => {
            matches!(
                name,
                "mod.toml" | "buildings.toml" | "units.toml" | "stories.toml" | "names.toml"
            ) || within("maps/", ".toml")
                || within("scenarios/", ".toml")
                || within("art/", ".png")
                || language(name).is_some()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pack {
    pub kind: Kind,
    pub files: Files,
}

impl Pack {
    /// Complains if there is too much, or anything that does not belong.
    pub fn new(kind: Kind, files: Files) -> Result<Self, Problem> {
        if files.len() > limits::FILES {
            let what = say!(
                "There are {n} files. There may be {most}.",
                n = files.len(),
                most = limits::FILES
            );
            return Err(Problem::plain(what));
        }
        if let Some(n) = files.keys().find(|n| !belongs(kind, n)) {
            let n: String = n.chars().filter(|c| !c.is_control()).take(60).collect();
            return Err(Problem::new(&n, "", say!("A file of this name does not belong here.")));
        }
        let all: usize = files.values().map(Vec::len).sum();
        if all > limits::PACK {
            let what = say!(
                "This takes up {n} KB. There is room for {most} KB.",
                n = all / 1024,
                most = limits::PACK / 1024
            );
            return Err(Problem::plain(what));
        }
        Ok(Self { kind, files })
    }

    pub fn file(&self, name: &str) -> &[u8] {
        self.files.get(name).map_or(&[], Vec::as_slice)
    }

    pub fn write(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.push(self.kind as u8);
        out.extend((self.files.len() as u16).to_le_bytes());
        for (name, bytes) in &self.files {
            out.push(name.len() as u8);
            out.extend(name.as_bytes());
            out.extend((bytes.len() as u32).to_le_bytes());
            out.extend(bytes);
        }
        let sum = Hash::of(&out);
        out.extend(sum.0);
        out
    }

    pub fn hash(&self) -> Hash {
        Hash::of(&self.write())
    }

    pub fn read(bytes: &[u8]) -> Result<Self, Problem> {
        let damaged = || Problem::plain(say!("This file is damaged or incomplete."));
        if bytes.len() > limits::PACK + 64 * 1024 {
            return Err(Problem::plain(say!(
                "This file is too large for a map, scenario or mod."
            )));
        }
        let Some(body) = bytes.strip_prefix(&MAGIC[..6]) else {
            return Err(Problem::plain(say!(
                "This is not a map, scenario or mod for Hearthmoor."
            )));
        };
        if !body.starts_with(&MAGIC[6..]) {
            return Err(Problem::plain(say!(
                "This file was made by another version of Hearthmoor."
            )));
        }
        let (all, sum) = bytes.split_last_chunk::<32>().ok_or_else(damaged)?;
        if Hash::of(all).0 != *sum {
            return Err(damaged());
        }
        let mut rest = all.get(MAGIC.len()..).ok_or_else(damaged)?;
        let mut take = |n: usize| -> Result<&[u8], Problem> {
            let (a, b) = rest.split_at_checked(n).ok_or_else(damaged)?;
            rest = b;
            Ok(a)
        };
        let kind = usize::from(take(1)?[0]);
        let kind = Kind::ALL.get(kind).copied().ok_or_else(damaged)?;
        let n = u16::from_le_bytes(take(2)?.try_into().expect("two bytes"));
        let mut files = Files::new();
        for _ in 0..n {
            let len = usize::from(take(1)?[0]);
            let name = std::str::from_utf8(take(len)?).map_err(|_| damaged())?.to_string();
            let len = u32::from_le_bytes(take(4)?.try_into().expect("four bytes"));
            let bytes = take(len as usize)?.to_vec();
            // In order, and none of them twice.
            if files.last_key_value().is_some_and(|(last, _)| *last >= name) {
                return Err(damaged());
            }
            files.insert(name, bytes);
        }
        if !rest.is_empty() {
            return Err(damaged());
        }
        Self::new(kind, files)
    }
}
