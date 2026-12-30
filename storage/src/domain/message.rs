/// A stored message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Local row number. Together with `timestamp_ms` it gives a strict order.
    pub id: i64,
    pub sender: String,
    pub text: String,
    /// Milliseconds since 1970, in UTC.
    pub timestamp_ms: i64,
    pub is_outgoing: bool,
}

/// A message on its way into the database.
#[derive(Clone, Debug)]
pub struct NewMessage {
    /// The chat's local ID. Each chat belongs to exactly one account, so this
    /// also identifies the account.
    pub chat_id: i64,
    pub sender: String,
    /// The ID WhatsApp gave the message. Unique only per chat and sender.
    pub message_id: String,
    pub text: String,
    pub timestamp_ms: i64,
    pub is_outgoing: bool,
}
