/// One row of the chat list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatSummary {
    pub id: i64,
    pub name: String,
    /// Text of the newest message. `None` when the chat is empty.
    pub last_message: Option<String>,
}
