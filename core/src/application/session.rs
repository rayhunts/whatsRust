use std::io;
use std::path::PathBuf;

use tokio::sync::{mpsc, oneshot, watch};

use super::supervisor::{Command, Supervisor};
use crate::domain::connection::ConnectionState;
use crate::infrastructure::whatsapp::WhatsApp;

/// Commands come from button clicks, so a few places are plenty.
const MAX_WAITING_COMMANDS: usize = 8;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("could not start the connection thread: {0}")]
    ThreadStart(#[from] io::Error),
}

/// The UI's handle on the WhatsApp connection, which runs on its own threads.
/// No method blocks. Dropping the handle closes the connection.
pub struct Session {
    commands: mpsc::Sender<Command>,
    states: watch::Receiver<ConnectionState>,
    finished: Option<oneshot::Receiver<()>>,
}

/// The other end of a `Session` that has no WhatsApp behind it.
#[cfg(feature = "test-support")]
pub struct FakePeer {
    pub commands: mpsc::Receiver<Command>,
    pub states: watch::Sender<ConnectionState>,
}

impl Session {
    #[cfg(feature = "test-support")]
    pub fn fake() -> (Self, FakePeer) {
        let (commands, command_receiver) = mpsc::channel(MAX_WAITING_COMMANDS);
        let (state_sender, states) = watch::channel(ConnectionState::Connecting);
        let session = Self {
            commands,
            states,
            finished: None,
        };
        let peer = FakePeer {
            commands: command_receiver,
            states: state_sender,
        };
        (session, peer)
    }

    /// Starts connecting with the session saved in `database`, or asks for a
    /// QR scan if there is none.
    pub fn start(database: PathBuf) -> Result<Self, SessionError> {
        // The library needs Tokio, but mostly waits for the network.
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("whatsapp")
            .enable_all()
            .build()?;
        let (commands, command_receiver) = mpsc::channel(MAX_WAITING_COMMANDS);
        let (state_sender, states) = watch::channel(ConnectionState::Connecting);
        let (finish, finished) = oneshot::channel();
        let supervisor = Supervisor {
            linker: WhatsApp::new(database.clone()),
            database,
            states: state_sender,
            commands: command_receiver,
        };
        std::thread::Builder::new()
            .name("whatsapp-main".into())
            .spawn(move || {
                runtime.block_on(supervisor.run());
                let _ = finish.send(());
            })?;
        Ok(Self {
            commands,
            states,
            finished: Some(finished),
        })
    }

    /// Follows the connection. A receiver always sees the latest state, but may
    /// skip ones in between.
    pub fn states(&self) -> watch::Receiver<ConnectionState> {
        self.states.clone()
    }

    pub fn retry(&self) {
        self.send(Command::Retry);
    }

    pub fn log_out(&self) {
        self.send(Command::LogOut);
    }

    /// Closes the connection and stays linked. The future ends once it is closed.
    pub fn quit(&mut self) -> impl Future<Output = ()> + use<> {
        self.send(Command::Quit);
        let finished = self.finished.take();
        async move {
            if let Some(finished) = finished {
                let _ = finished.await;
            }
        }
    }

    /// Sending fails only if eight clicks are already waiting or the connection
    /// thread is gone. The state on screen stays correct in both cases.
    fn send(&self, command: Command) {
        let _ = self.commands.try_send(command);
    }
}
