use std::path::Path;

use rusqlite::Connection;

use super::{data_dir, migrations};
use crate::error::StorageError;

/// Opens the database, creating it and applying migrations when needed.
pub fn open(path: &Path) -> Result<Connection, StorageError> {
    data_dir::prepare_private_file(path)?;
    let mut connection = Connection::open(path)?;
    // WAL lets a reader and a writer work at the same time.
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "foreign_keys", true)?;
    migrations::apply(&mut connection)?;
    Ok(connection)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_uses_wal() {
        let dir = tempfile::tempdir().unwrap();
        let connection = open(&dir.path().join("app.db")).unwrap();
        let mode: String = connection
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
    }

    #[cfg(unix)]
    #[test]
    fn only_the_owner_can_read_the_files() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("data");
        let _connection = open(&dir.join("app.db")).unwrap();

        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&dir), 0o700);
        for file in ["app.db", "app.db-wal", "app.db-shm"] {
            assert_eq!(mode(&dir.join(file)), 0o600, "{file}");
        }
    }
}
