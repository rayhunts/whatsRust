use std::sync::atomic::{AtomicBool, Ordering};

use tokio::sync::watch;

use crate::domain::connection::ConnectionState;
use crate::infrastructure::events::{Change, Ending};

/// Receives the changes of one connection.
///
/// It keeps only the latest state and the first ending. There is no queue, so
/// nothing can pile up and the library never has to wait for us.
pub struct Reporter {
    states: watch::Sender<ConnectionState>,
    ending: watch::Sender<Option<Ending>>,
    was_connected: AtomicBool,
}

impl Reporter {
    pub fn new(states: watch::Sender<ConnectionState>) -> Self {
        Self {
            states,
            ending: watch::Sender::new(None),
            was_connected: AtomicBool::new(false),
        }
    }

    pub fn was_connected(&self) -> bool {
        self.was_connected.load(Ordering::Relaxed)
    }

    pub fn report(&self, change: Change) {
        match change {
            Change::Ended(ending) => {
                self.ending.send_if_modified(|current| {
                    let is_first = current.is_none();
                    if is_first {
                        *current = Some(ending);
                    }
                    is_first
                });
            }
            // After the ending, stray events must not bring back an old screen.
            Change::State(_) if self.ending.borrow().is_some() => {}
            Change::State(state) => {
                if state == ConnectionState::Connected {
                    self.was_connected.store(true, Ordering::Relaxed);
                }
                self.states.send_replace(state);
            }
        }
    }

    pub fn ending(&self) -> Option<Ending> {
        self.ending.borrow().clone()
    }

    pub async fn wait_for_ending(&self) {
        // This cannot fail: it only does when the sender is gone, and we hold it.
        let _ = self.ending.subscribe().wait_for(Option::is_some).await;
    }
}
