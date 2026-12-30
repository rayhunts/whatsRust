use rusqlite::{Connection, Row, params};

use crate::domain::message::{Message, NewMessage};
use crate::domain::page::{Cursor, Page, PageRequest};
use crate::error::StorageError;

const OLDER_SQL: &str = "
    SELECT id, sender, text, timestamp_ms, is_outgoing FROM messages
    WHERE chat_id = ?1 AND (timestamp_ms, id) < (?2, ?3)
    ORDER BY timestamp_ms DESC, id DESC LIMIT ?4";

const NEWER_SQL: &str = "
    SELECT id, sender, text, timestamp_ms, is_outgoing FROM messages
    WHERE chat_id = ?1 AND (timestamp_ms, id) > (?2, ?3)
    ORDER BY timestamp_ms ASC, id ASC LIMIT ?4";

/// Later than any real message, so "newest" is just "older than this".
const END_OF_TIME: Cursor = Cursor {
    timestamp_ms: i64::MAX,
    id: i64::MAX,
};

/// Stores a message. Returns false if it was already there, which is normal:
/// WhatsApp can deliver the same message more than once.
pub fn insert_message(connection: &Connection, message: &NewMessage) -> Result<bool, StorageError> {
    // Only a repeated message is ignored. Any other problem is still an error.
    let mut statement = connection.prepare_cached(
        "INSERT INTO messages (chat_id, sender, message_id, text, timestamp_ms, is_outgoing)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (chat_id, sender, message_id) DO NOTHING",
    )?;
    let inserted = statement.execute(params![
        message.chat_id,
        message.sender,
        message.message_id,
        message.text,
        message.timestamp_ms,
        message.is_outgoing,
    ])?;
    Ok(inserted == 1)
}

/// Reads up to `limit` messages next to the requested position.
pub fn load_page(
    connection: &Connection,
    chat_id: i64,
    request: PageRequest,
    limit: usize,
) -> Result<Page, StorageError> {
    let (sql, cursor) = match request {
        PageRequest::Newest => (OLDER_SQL, END_OF_TIME),
        PageRequest::OlderThan(cursor) => (OLDER_SQL, cursor),
        PageRequest::NewerThan(cursor) => (NEWER_SQL, cursor),
    };
    // Asking for one extra row tells us whether another page exists.
    let row_limit = i64::try_from(limit + 1).unwrap_or(i64::MAX);
    let mut messages = connection
        .prepare_cached(sql)?
        .query_map(
            params![chat_id, cursor.timestamp_ms, cursor.id, row_limit],
            read_message,
        )?
        .collect::<Result<Vec<_>, _>>()?;

    let has_more = messages.len() > limit;
    messages.truncate(limit);
    if sql == OLDER_SQL {
        messages.reverse();
    }
    Ok(Page { messages, has_more })
}

fn read_message(row: &Row) -> rusqlite::Result<Message> {
    Ok(Message {
        id: row.get(0)?,
        sender: row.get(1)?,
        text: row.get(2)?,
        timestamp_ms: row.get(3)?,
        is_outgoing: row.get(4)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::{chat_queries, connection};

    struct Fixture {
        connection: Connection,
        _dir: tempfile::TempDir,
    }

    fn fixture() -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        let connection = connection::open(&dir.path().join("app.db")).unwrap();
        Fixture {
            connection,
            _dir: dir,
        }
    }

    fn message(chat_id: i64, sender: &str, message_id: &str, timestamp_ms: i64) -> NewMessage {
        NewMessage {
            chat_id,
            sender: sender.into(),
            message_id: message_id.into(),
            text: format!("text of {message_id}"),
            timestamp_ms,
            is_outgoing: false,
        }
    }

    #[test]
    fn t07_the_same_event_twice_stores_one_message() {
        let db = fixture().connection;
        let chat = chat_queries::add_chat(&db, "me", "ana", "Ana").unwrap();
        assert!(insert_message(&db, &message(chat, "ana", "A1", 10)).unwrap());
        assert!(!insert_message(&db, &message(chat, "ana", "A1", 10)).unwrap());
        let page = load_page(&db, chat, PageRequest::Newest, 10).unwrap();
        assert_eq!(page.messages.len(), 1);
    }

    #[test]
    fn same_message_id_is_kept_for_other_senders_and_accounts() {
        let db = fixture().connection;
        let first = chat_queries::add_chat(&db, "account-1", "group", "Group").unwrap();
        let second = chat_queries::add_chat(&db, "account-2", "group", "Group").unwrap();
        assert_ne!(first, second);
        assert!(insert_message(&db, &message(first, "ana", "A1", 10)).unwrap());
        assert!(insert_message(&db, &message(first, "ben", "A1", 10)).unwrap());
        assert!(insert_message(&db, &message(second, "ana", "A1", 10)).unwrap());
    }

    #[test]
    fn a_message_for_an_unknown_chat_is_an_error() {
        let db = fixture().connection;
        assert!(insert_message(&db, &message(99, "ana", "A1", 10)).is_err());
    }

    /// Walks a whole chat in both directions with pages that split groups of
    /// equal timestamps.
    #[test]
    fn pages_neither_skip_nor_repeat_when_timestamps_are_equal() {
        let db = fixture().connection;
        let chat = chat_queries::add_chat(&db, "me", "ana", "Ana").unwrap();
        for index in 0..20 {
            let new = message(chat, "ana", &format!("A{index}"), index / 7);
            insert_message(&db, &new).unwrap();
        }
        let everything = load_page(&db, chat, PageRequest::Newest, 100).unwrap();
        assert!(!everything.has_more);
        assert_eq!(everything.messages.len(), 20);

        let mut backwards = load_page(&db, chat, PageRequest::Newest, 3).unwrap();
        while backwards.has_more {
            let oldest = Cursor::from(&backwards.messages[0]);
            let mut page = load_page(&db, chat, PageRequest::OlderThan(oldest), 3).unwrap();
            page.messages.append(&mut backwards.messages);
            backwards = page;
        }
        assert_eq!(backwards.messages, everything.messages);

        let mut forwards = vec![everything.messages[0].clone()];
        loop {
            let newest = Cursor::from(forwards.last().unwrap());
            let page = load_page(&db, chat, PageRequest::NewerThan(newest), 3).unwrap();
            forwards.extend(page.messages);
            if !page.has_more {
                break;
            }
        }
        assert_eq!(forwards, everything.messages);
    }

    #[test]
    fn paging_uses_the_index_and_never_sorts() {
        let db = fixture().connection;
        for sql in [OLDER_SQL, NEWER_SQL] {
            let plan: Vec<String> = db
                .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                .unwrap()
                .query_map(params![1, 0, 0, 10], |row| row.get(3))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            let plan = plan.join("\n");
            assert!(
                plan.contains(
                    "SEARCH messages USING INDEX messages_by_time (chat_id=? AND timestamp_ms"
                ),
                "{plan}"
            );
            assert!(!plan.contains("TEMP B-TREE"), "{plan}");
        }
    }
}
