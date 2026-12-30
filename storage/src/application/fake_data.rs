//! Repeatable fake chats for Phase 0. The same messages are produced every time,
//! so benchmark runs can be compared.

use rusqlite::Connection;

use crate::domain::message::NewMessage;
use crate::error::StorageError;
use crate::infrastructure::{chat_queries, message_queries};

pub const FAKE_ACCOUNT: &str = "fake-account";

const BIG_CHAT_MESSAGES: usize = 100_000;
const SMALL_CHATS: usize = 30;
const SMALL_CHAT_MESSAGES: usize = 200;
/// 1 January 2025, 00:00 UTC.
const FIRST_TIMESTAMP_MS: i64 = 1_735_689_600_000;

const SENDERS: [&str; 5] = ["Ana", "Ben", "Citra", "Dewi", "Omar"];

const TEXTS: [&str; 10] = [
    "ok",
    "See you at 7?",
    "👍🏽🎉",
    "I'll send the files when I get home. The connection here is terrible.",
    "Shopping list:\n- rice\n- eggs\n- chilli\n- coffee",
    "هل وصلت إلى البيت؟ أخبرني عندما تصل من فضلك.",
    "明日の会議は十時からです。",
    "Long story short: the train stopped twice, we waited forty minutes for a bus that \
     never came, and in the end we walked the last three kilometres in the rain. Everyone \
     is fine, a little wet, and very ready for dinner. How was your day?",
    "Here is a link: https://example.com/a/rather/long/path?with=a&few=parameters",
    "👨‍👩‍👧‍👦 family photo tomorrow, wear something blue 💙",
];

/// Fills an empty database. Everything is one transaction, so stopping halfway
/// leaves the database empty rather than half full.
pub fn fill_if_empty(connection: &mut Connection) -> Result<(), StorageError> {
    if !chat_queries::list_chats(connection, FAKE_ACCOUNT)?.is_empty() {
        return Ok(());
    }
    let transaction = connection.transaction()?;
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    add_fake_chat(&transaction, &mut random, "Big group", BIG_CHAT_MESSAGES)?;
    for number in 1..=SMALL_CHATS {
        let name = format!("Small chat {number}");
        add_fake_chat(&transaction, &mut random, &name, SMALL_CHAT_MESSAGES)?;
    }
    transaction.commit()?;
    Ok(())
}

fn add_fake_chat(
    connection: &Connection,
    random: &mut Random,
    name: &str,
    count: usize,
) -> Result<(), StorageError> {
    let chat_id = chat_queries::add_chat(connection, FAKE_ACCOUNT, name, name)?;
    let mut timestamp_ms = FIRST_TIMESTAMP_MS;
    for number in 0..count {
        // Sometimes zero, so some neighbours share a timestamp.
        timestamp_ms += random.below(4) as i64 * 60_000;
        let is_outgoing = random.below(3) == 0;
        let sender = if is_outgoing {
            "Me"
        } else {
            SENDERS[random.below(SENDERS.len())]
        };
        let text = TEXTS[random.below(TEXTS.len())];
        message_queries::insert_message(
            connection,
            &NewMessage {
                chat_id,
                sender: sender.into(),
                message_id: format!("FAKE{number:08}"),
                // The number keeps every text different, so nothing is
                // unrealistically cheap to draw because it was cached.
                text: format!("{text} #{number}"),
                timestamp_ms,
                is_outgoing,
            },
        )?;
    }
    Ok(())
}

/// A tiny xorshift generator. It is not for security, only for repeatable variety.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 32) % limit as u64) as usize
    }
}
