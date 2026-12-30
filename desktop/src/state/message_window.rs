use std::collections::VecDeque;

use gpui_kit::SharedString;
use storage::{Cursor, Message, Page};

/// The most messages kept in memory for the open chat.
pub const MAX_LOADED: usize = 1_000;

/// A message prepared for drawing. `SharedString` is cheap to clone, which
/// matters because visible rows are rebuilt for every frame.
pub struct MessageRow {
    pub cursor: Cursor,
    pub sender: SharedString,
    pub text: SharedString,
    pub time: SharedString,
    pub is_outgoing: bool,
}

impl From<Message> for MessageRow {
    fn from(message: Message) -> Self {
        Self {
            cursor: Cursor::from(&message),
            time: format_time(message.timestamp_ms).into(),
            sender: message.sender.into(),
            text: message.text.into(),
            is_outgoing: message.is_outgoing,
        }
    }
}

/// How many rows a change added at one end and removed at the other.
#[derive(Debug, PartialEq, Eq)]
pub struct Change {
    pub added: usize,
    pub removed: usize,
}

/// The part of a chat that is in memory: a window that slides over the full
/// history. Adding rows at one end drops rows from the other when it is full.
#[derive(Default)]
pub struct MessageWindow {
    rows: VecDeque<MessageRow>,
    pub has_older: bool,
    pub has_newer: bool,
}

impl MessageWindow {
    pub fn from_newest(page: Page) -> Self {
        Self {
            rows: page.messages.into_iter().map(MessageRow::from).collect(),
            has_older: page.has_more,
            has_newer: false,
        }
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn row(&self, index: usize) -> Option<&MessageRow> {
        self.rows.get(index)
    }

    pub fn oldest(&self) -> Option<Cursor> {
        self.rows.front().map(|row| row.cursor)
    }

    pub fn newest(&self) -> Option<Cursor> {
        self.rows.back().map(|row| row.cursor)
    }

    pub fn add_older(&mut self, page: Page) -> Change {
        let added = page.messages.len();
        for message in page.messages.into_iter().rev() {
            self.rows.push_front(message.into());
        }
        self.has_older = page.has_more;

        let removed = self.rows.len().saturating_sub(MAX_LOADED);
        self.rows.truncate(MAX_LOADED);
        self.has_newer |= removed > 0;
        Change { added, removed }
    }

    pub fn add_newer(&mut self, page: Page) -> Change {
        let added = page.messages.len();
        self.rows
            .extend(page.messages.into_iter().map(MessageRow::from));
        self.has_newer = page.has_more;

        let removed = self.rows.len().saturating_sub(MAX_LOADED);
        self.rows.drain(..removed);
        self.has_older |= removed > 0;
        Change { added, removed }
    }
}

/// Hours and minutes in UTC. Local time arrives with real messages in Phase 2.
fn format_time(timestamp_ms: i64) -> String {
    let minutes = timestamp_ms.div_euclid(60_000).rem_euclid(24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(ids: std::ops::Range<i64>, has_more: bool) -> Page {
        let messages = ids
            .map(|id| Message {
                id,
                sender: "Ana".into(),
                text: format!("message {id}"),
                timestamp_ms: id,
                is_outgoing: false,
            })
            .collect();
        Page { messages, has_more }
    }

    fn ids(window: &MessageWindow) -> Vec<i64> {
        window.rows.iter().map(|row| row.cursor.id).collect()
    }

    #[test]
    fn older_and_newer_pages_stay_in_order() {
        let mut window = MessageWindow::from_newest(page(10..20, true));
        let change = window.add_older(page(0..10, false));
        assert_eq!(
            change,
            Change {
                added: 10,
                removed: 0
            }
        );
        window.add_newer(page(20..25, false));
        assert_eq!(ids(&window), (0..25).collect::<Vec<_>>());
        assert!(!window.has_older && !window.has_newer);
    }

    #[test]
    fn a_full_window_slides_and_remembers_what_it_dropped() {
        let max = MAX_LOADED as i64;
        let mut window = MessageWindow::from_newest(page(100..100 + max, true));

        let change = window.add_older(page(0..100, false));
        assert_eq!(
            change,
            Change {
                added: 100,
                removed: 100
            }
        );
        assert_eq!(ids(&window), (0..max).collect::<Vec<_>>());
        assert!(window.has_newer && !window.has_older);

        let change = window.add_newer(page(max..max + 100, false));
        assert_eq!(
            change,
            Change {
                added: 100,
                removed: 100
            }
        );
        assert_eq!(ids(&window), (100..100 + max).collect::<Vec<_>>());
        assert!(window.has_older && !window.has_newer);
    }

    #[test]
    fn time_is_shown_as_hours_and_minutes() {
        assert_eq!(format_time(0), "00:00");
        assert_eq!(format_time((23 * 60 + 59) * 60_000 + 59_999), "23:59");
    }
}
