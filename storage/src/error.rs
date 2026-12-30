use std::path::PathBuf;

/// Everything that can go wrong in storage, worded so the UI can show it.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("the database reported an error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("could not prepare {path}: {source}")]
    DataDir {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("could not find your home folder, so there is nowhere to store messages")]
    NoHomeDir,

    #[error("the database is version {found}, but this app only understands up to {supported}")]
    NewerDatabase { found: u32, supported: u32 },

    #[error("could not start the storage thread: {0}")]
    ThreadStart(std::io::Error),

    #[error("the storage thread has stopped")]
    Stopped,
}
