//! What the client keeps on disk: its identity and solo saves.

use crate::address::Address;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const SAVE_EXT: &str = "hearth";
const MAX_SAVE_NAME: usize = 40;

/// The secret behind who we are everywhere, created on first use. Only our own embedded server may see it; others
/// get [`identity_for`].
pub fn identity(path: &Path) -> io::Result<[u8; 32]> {
    match fs::read(path) {
        Ok(bytes) => {
            if let Ok(token) = bytes.try_into() {
                return Ok(token);
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        // Do not replace an identity that is there but cannot be read right now.
        Err(e) => return Err(e),
    }
    let mut token = [0; 32];
    getrandom::fill(&mut token).map_err(io::Error::other)?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    io::Write::write_all(&mut options.open(path)?, &token)?;
    Ok(token)
}

/// The secret that proves who we are to one server. Each gets its own, because whoever runs a server can read what we
/// send and could otherwise pose as us elsewhere. It depends on the address we dialled and nothing the server says:
/// a hostile one could claim to be any other.
pub fn identity_for(root: &[u8; 32], server: &Address) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(root).expect("any key length will do");
    mac.update(b"hearthmoor server identity\0");
    mac.update(server.canonical().as_bytes());
    mac.finalize().into_bytes().into()
}

/// Where our key in a world comes from that we join with a code. Unlike an address, its number stays the same when the world is
/// opened again another day.
pub fn seed_for(root: &[u8; 32], world: &[u8; 32]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(root).expect("any key length will do");
    mac.update(b"hearthmoor world key\0");
    mac.update(world);
    mac.finalize().into_bytes().into()
}

/// Turns whatever the player typed into a name that is safe as a file name everywhere.
pub fn sanitise(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || " -_'".contains(c) {
                c
            } else {
                '_'
            }
        })
        .take(MAX_SAVE_NAME)
        .collect();
    let clean = clean.trim();
    let upper = clean.to_uppercase();
    // Windows keeps these for itself, whatever the extension. It also counts the raised digits of "COM¹".
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&upper.as_str())
        || (upper.chars().count() == 4 && (upper.starts_with("COM") || upper.starts_with("LPT")));
    match clean {
        "" => "World".into(),
        _ if device => format!("{clean}_"),
        _ => clean.into(),
    }
}

/// Where a save of this name is or would be. Files that somebody put there may have names we would not choose, so
/// anything [`list_saves`] returns means exactly that file.
pub fn save_path(dir: &Path, name: &str) -> PathBuf {
    let listed = list_saves(dir).iter().any(|(n, _)| n == name);
    let stem = if listed { name.into() } else { sanitise(name) };
    dir.join(format!("{stem}.{SAVE_EXT}"))
}

/// Name and modification time (Unix seconds) of every save, newest first.
pub fn list_saves(dir: &Path) -> Vec<(String, i64)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut saves: Vec<_> = entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let name = path.file_stem()?.to_str()?.to_owned();
            let modified = e.metadata().ok().filter(|m| m.is_file())?.modified().ok()?;
            let secs = modified.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
            (path.extension()? == SAVE_EXT).then_some((name, secs))
        })
        .collect();
    saves.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    saves
}

/// Deletes a save and the backups the server keeps next to it (`<save>.bak1` and so on).
pub fn delete_save(dir: &Path, name: &str) -> io::Result<()> {
    let path = save_path(dir, name);
    fs::remove_file(&path)?;
    let prefix = format!("{}.", path.file_name().unwrap_or_default().to_string_lossy());
    for entry in fs::read_dir(dir)?.flatten() {
        if entry.file_name().to_string_lossy().starts_with(&prefix) {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("hm-client-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn identity_persists() {
        let dir = temp("identity");
        let path = dir.join("identity");
        let first = identity(&path).unwrap();
        assert_ne!(first, [0; 32]);
        assert_eq!(identity(&path).unwrap(), first);
        fs::write(&path, "short").unwrap();
        assert_ne!(identity(&path).unwrap(), first);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn every_server_gets_its_own_identity() {
        let root = [7; 32];
        let to = |address: &str| identity_for(&root, &Address::parse(address).unwrap());
        assert_eq!(to("Example.org"), to("ws://example.org:7777"));
        assert_ne!(to("example.org"), to("example.org:7778"));
        assert_ne!(to("example.org"), to("example.net"));
        assert_ne!(to("example.org"), root);
        assert_ne!(
            to("example.org"),
            identity_for(&[8; 32], &Address::parse("example.org").unwrap())
        );
        // Changing how this is derived would cost everyone their realms.
        assert_eq!(to("example.org")[..4], [238, 155, 219, 176]);
    }

    #[test]
    fn every_world_gets_its_own_key() {
        let root = [7; 32];
        assert_ne!(seed_for(&root, &[1; 32]), seed_for(&root, &[2; 32]));
        assert_ne!(seed_for(&root, &[1; 32]), seed_for(&[8; 32], &[1; 32]));
        // Changing how this is derived would cost everyone their realms.
        assert_eq!(seed_for(&root, &[1; 32])[..4], [76, 156, 230, 170]);
    }

    #[test]
    fn foreign_file_names_are_found_again() {
        let dir = temp("foreign");
        for f in [
            "Alder (1).hearth",
            "Alder _1_.hearth",
            "Alder (1).hearth.bak1",
            "World _1.hearth",
        ] {
            fs::write(dir.join(f), "").unwrap();
        }
        assert_eq!(save_path(&dir, "Alder (1)"), dir.join("Alder (1).hearth"));
        delete_save(&dir, "Alder (1)").unwrap();
        let mut left: Vec<_> = list_saves(&dir).into_iter().map(|s| s.0).collect();
        left.sort();
        assert_eq!(left, ["Alder _1_", "World _1"]);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2, "its backup is gone too");
        // Different names, same file: a new game must not be started there.
        assert!(save_path(&dir, "World #1").exists() && !save_path(&dir, "World 1").exists());
        assert_eq!(save_path(&dir, "../x"), dir.join("___x.hearth"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn names_are_safe() {
        assert_eq!(sanitise("  My Realm 2 "), "My Realm 2");
        assert_eq!(sanitise("../../etc/passwd"), "______etc_passwd");
        assert_eq!(sanitise("C:\\x.y"), "C__x_y");
        assert_eq!(sanitise(" "), "World");
        assert_eq!(sanitise("con"), "con_");
        assert_eq!(sanitise("lpt¹"), "lpt¹_");
        assert_eq!(sanitise("Ærø"), "Ærø");
        assert_eq!(sanitise(&"x".repeat(99)).len(), MAX_SAVE_NAME);
        // Listing and deleting must agree on the name.
        for n in ["a/b", "nul", " x ", "é."] {
            assert_eq!(sanitise(&sanitise(n)), sanitise(n));
        }
    }

    #[test]
    fn lists_and_deletes_saves() {
        let dir = temp("saves");
        assert!(list_saves(&dir.join("missing")).is_empty());
        for f in ["One.hearth", "notes.txt", "One.hearth.bak1", "One.hearth.lilypad.key"] {
            fs::write(dir.join(f), "").unwrap();
        }
        let saves = list_saves(&dir);
        assert_eq!(saves.len(), 1);
        assert_eq!(saves[0].0, "One");
        assert!(saves[0].1 > 0);
        delete_save(&dir, "One").unwrap();
        assert!(delete_save(&dir, "One").is_err());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }
}
