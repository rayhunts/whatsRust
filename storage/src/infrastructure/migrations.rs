use rusqlite::Connection;

use crate::error::StorageError;

/// Each entry upgrades the database by one version. Only ever add to the end:
/// existing databases have already run the earlier ones.
const MIGRATIONS: &[&str] = &["
    CREATE TABLE chats (
        id         INTEGER PRIMARY KEY,
        account_id TEXT NOT NULL,
        address    TEXT NOT NULL,
        name       TEXT NOT NULL,
        UNIQUE (account_id, address)
    );

    CREATE TABLE messages (
        id           INTEGER PRIMARY KEY,
        chat_id      INTEGER NOT NULL REFERENCES chats (id) ON DELETE CASCADE,
        sender       TEXT NOT NULL,
        message_id   TEXT NOT NULL,
        text         TEXT NOT NULL,
        timestamp_ms INTEGER NOT NULL,
        is_outgoing  INTEGER NOT NULL,
        -- chat_id already identifies the account, so this covers
        -- account, chat, sender and message ID.
        UNIQUE (chat_id, sender, message_id)
    );

    -- Matches the order pages are read in, so SQLite never has to sort.
    CREATE INDEX messages_by_time ON messages (chat_id, timestamp_ms, id);
"];

const LATEST_VERSION: u32 = MIGRATIONS.len() as u32;

/// Brings the database up to date. SQLite's `user_version` holds the number of
/// migrations already applied, and each one commits together with its number.
pub fn apply(connection: &mut Connection) -> Result<(), StorageError> {
    let current: u32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if current > LATEST_VERSION {
        return Err(StorageError::NewerDatabase {
            found: current,
            supported: LATEST_VERSION,
        });
    }
    for (version, sql) in (1..=LATEST_VERSION).zip(MIGRATIONS) {
        if version > current {
            let transaction = connection.transaction()?;
            transaction.execute_batch(sql)?;
            transaction.pragma_update(None, "user_version", version)?;
            transaction.commit()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applying_twice_changes_nothing() {
        let mut connection = Connection::open_in_memory().unwrap();
        apply(&mut connection).unwrap();
        apply(&mut connection).unwrap();
        let version: u32 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, LATEST_VERSION);
    }

    #[test]
    fn a_database_from_a_newer_app_is_refused() {
        let mut connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "user_version", LATEST_VERSION + 1)
            .unwrap();
        assert!(matches!(
            apply(&mut connection),
            Err(StorageError::NewerDatabase { .. })
        ));
    }
}
