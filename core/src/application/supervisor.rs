//! Runs one connection after another, and decides what happens when one ends.

use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::{mpsc, watch};

use super::link::{Link, Linker};
use super::reporter::Reporter;
use crate::domain::connection::ConnectionState;
use crate::infrastructure::events::Ending;
use crate::infrastructure::session_file;

const UNLINKED: &str = "This device is no longer linked.";
const LOGGED_OUT: &str = "You are logged out.";
const LOGGED_OUT_OFFLINE: &str = "You are logged out here, but WhatsApp could not confirm it. \
     On your phone, open Linked devices and remove this device too.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Connect again after an ending. Ignored while a connection is running.
    Retry,
    LogOut,
    Quit,
}

pub struct Supervisor<L> {
    pub linker: L,
    pub database: PathBuf,
    pub states: watch::Sender<ConnectionState>,
    pub commands: mpsc::Receiver<Command>,
}

impl<L: Linker> Supervisor<L> {
    pub async fn run(mut self) {
        loop {
            self.states.send_replace(ConnectionState::Connecting);
            let Some(state) = self.run_connection().await else {
                return;
            };
            self.states.send_replace(state);
            if !self.wait_for_retry().await {
                return;
            }
        }
    }

    /// Returns the state to show afterwards, or `None` to quit.
    async fn run_connection(&mut self) -> Option<ConnectionState> {
        let reporter = Arc::new(Reporter::new(self.states.clone()));
        let mut link = match self.linker.connect(reporter.clone()).await {
            Ok(link) => link,
            Err(reason) => return Some(ConnectionState::Blocked { reason }),
        };
        loop {
            tokio::select! {
                () = reporter.wait_for_ending() => break,
                () = link.stopped() => break,
                command = self.commands.recv() => match command {
                    Some(Command::Retry) => {}
                    Some(Command::LogOut) => {
                        let result = link.log_out().await;
                        let notice = if result.confirmed { LOGGED_OUT } else { LOGGED_OUT_OFFLINE };
                        return Some(self.delete_session(result.released, notice));
                    }
                    Some(Command::Quit) | None => {
                        link.close().await;
                        return None;
                    }
                },
            }
        }
        let released = link.close().await;
        Some(match reporter.ending() {
            Some(Ending::QrExpired) => ConnectionState::QrExpired,
            Some(Ending::Unlinked) => self.delete_session(released, UNLINKED),
            Some(Ending::Blocked(reason)) => ConnectionState::Blocked { reason },
            None => ConnectionState::Blocked {
                reason: "The connection stopped unexpectedly.".into(),
            },
        })
    }

    /// Waits until the user wants to connect again. Returns false to quit.
    async fn wait_for_retry(&mut self) -> bool {
        loop {
            match self.commands.recv().await {
                Some(Command::Retry) => return true,
                // Nothing is connected, so WhatsApp cannot be told.
                Some(Command::LogOut) => {
                    let state = self.delete_session(true, LOGGED_OUT_OFFLINE);
                    self.states.send_replace(state);
                }
                Some(Command::Quit) | None => return false,
            }
        }
    }

    fn delete_session(&self, released: bool, notice: &str) -> ConnectionState {
        if !released {
            return ConnectionState::Blocked {
                reason: "The saved session is still in use, so it was not deleted. \
                         Restart the app and log out again."
                    .into(),
            };
        }
        match session_file::delete(&self.database) {
            Ok(()) => ConnectionState::LoggedOut {
                notice: notice.into(),
            },
            Err(error) => ConnectionState::Blocked {
                reason: format!("Could not delete the saved session: {error}"),
            },
        }
    }
}

#[cfg(test)]
#[path = "supervisor_tests.rs"]
mod tests;
