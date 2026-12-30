use rusqlite::{Connection, params};

use crate::domain::chat::ChatSummary;
use crate::error::StorageError;

/// Adds a chat and returns its local ID. Adding it again returns the same ID.
pub fn add_chat(
    connection: &Connection,
    account_id: &str,
    address: &str,
    name: &str,
) -> Result<i64, StorageError> {
    let id = connection.query_row(
        "INSERT INTO chats (account_id, address, name) VALUES (?1, ?2, ?3)
         ON CONFLICT (account_id, address) DO UPDATE SET name = excluded.name
         RETURNING id",
        params![account_id, address, name],
        |row| row.get(0),
    )?;
    Ok(id)
}

/// All chats of one account, most recently active first.
pub fn list_chats(
    connection: &Connection,
    account_id: &str,
) -> Result<Vec<ChatSummary>, StorageError> {
    // The inner query reads a single index entry per chat, however long it is.
    let mut statement = connection.prepare_cached(
        "SELECT chats.id, chats.name, newest.text
         FROM chats
         LEFT JOIN messages AS newest ON newest.id = (
             SELECT id FROM messages
             WHERE chat_id = chats.id
             ORDER BY timestamp_ms DESC, id DESC
             LIMIT 1
         )
         WHERE chats.account_id = ?1
         ORDER BY newest.timestamp_ms DESC, chats.id",
    )?;
    let chats = statement
        .query_map([account_id], |row| {
            Ok(ChatSummary {
                id: row.get(0)?,
                name: row.get(1)?,
                last_message: row.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(chats)
}
