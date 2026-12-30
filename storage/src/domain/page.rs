use super::message::Message;

/// A position in a chat.
///
/// Many messages can share one timestamp, so the row ID breaks ties. Without it,
/// a page boundary inside such a group would skip or repeat messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cursor {
    pub timestamp_ms: i64,
    pub id: i64,
}

impl From<&Message> for Cursor {
    fn from(message: &Message) -> Self {
        Self {
            timestamp_ms: message.timestamp_ms,
            id: message.id,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageRequest {
    Newest,
    OlderThan(Cursor),
    NewerThan(Cursor),
}

/// A slice of a chat, always ordered oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    pub messages: Vec<Message>,
    /// Whether there are more messages in the direction that was requested.
    pub has_more: bool,
}
