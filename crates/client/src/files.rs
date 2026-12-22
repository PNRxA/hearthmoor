//! What the client keeps on disk: its identity and solo saves.

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const SAVE_EXT: &str = "hearth";
const MAX_SAVE_NAME: usize = 40;

/// The secret that proves to servers who we are, created on first use.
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
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&upper.as_str())
        || (upper.len() == 4 && (upper.starts_with("COM") || upper.starts_with("LPT")));
    match clean {
        "" => "World".into(),
        _ if device => format!("{clean}_"),
        _ => clean.into(),
    }
}

pub fn save_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{}.{SAVE_EXT}", sanitise(name)))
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
    let prefix = format!("{}.{SAVE_EXT}.", sanitise(name));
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
    fn names_are_safe() {
        assert_eq!(sanitise("  My Realm 2 "), "My Realm 2");
        assert_eq!(sanitise("../../etc/passwd"), "______etc_passwd");
        assert_eq!(sanitise("C:\\x.y"), "C__x_y");
        assert_eq!(sanitise(" "), "World");
        assert_eq!(sanitise("con"), "con_");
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
        for f in ["One.hearth", "notes.txt", "One.hearth.bak1"] {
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
