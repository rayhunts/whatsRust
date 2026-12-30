use std::io;
use std::path::{Path, PathBuf};

/// Deletes the session database, and with it the device keys.
///
/// The library must have let go of the database first. SQLite tidies up its
/// `-wal` and `-shm` files by name when it closes, which could otherwise remove
/// the files of a new session.
pub fn delete(database: &Path) -> io::Result<()> {
    // The main file goes last: until then, a failed deletion can be retried.
    for suffix in ["-wal", "-shm", ""] {
        match std::fs::remove_file(with_suffix(database, suffix)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deletes_only_the_session_files() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["session.db", "session.db-wal", "session.db-shm", "app.db"] {
            std::fs::write(dir.path().join(name), "x").unwrap();
        }
        delete(&dir.path().join("session.db")).unwrap();
        let left: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, ["app.db"]);
    }

    #[test]
    fn deleting_a_missing_session_is_fine() {
        let dir = tempfile::tempdir().unwrap();
        delete(&dir.path().join("session.db")).unwrap();
    }
}
