use storage::{StorageClient, StorageError, StorageOptions, default_data_dir};
use whats_core::Session;

/// What the window shows, chosen on the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    WhatsApp,
    /// The Phase 0 test data. Never connects to WhatsApp.
    FakeChats,
}

impl Mode {
    pub fn from_arguments(mut arguments: impl Iterator<Item = String>) -> Self {
        if arguments.any(|argument| argument == "--fake-chats" || argument == "--benchmark") {
            Self::FakeChats
        } else {
            Self::WhatsApp
        }
    }
}

/// Fake chats get their own file so they can never mix with real messages.
pub async fn start_fake_storage() -> Result<StorageClient, StorageError> {
    StorageClient::start(StorageOptions {
        database: default_data_dir()?.join("fake.db"),
        with_fake_data: true,
    })
    .await
}

/// The session file holds the device keys, so it is separate from all messages.
pub fn start_session() -> Result<Session, String> {
    let dir = default_data_dir().map_err(|error| error.to_string())?;
    Session::start(dir.join("session.db")).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatsapp_is_the_default_and_the_benchmark_stays_offline() {
        let mode = |arguments: &[&str]| {
            Mode::from_arguments(arguments.iter().map(|argument| (*argument).to_owned()))
        };
        assert_eq!(mode(&["desktop"]), Mode::WhatsApp);
        assert_eq!(mode(&["desktop", "--fake-chats"]), Mode::FakeChats);
        assert_eq!(mode(&["desktop", "--benchmark"]), Mode::FakeChats);
    }
}
