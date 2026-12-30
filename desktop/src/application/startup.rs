use storage::{StorageClient, StorageError, StorageOptions, default_data_dir};

/// Phase 0 shows only fake chats. They get their own file so they can never mix
/// with real messages later.
pub async fn start_storage() -> Result<StorageClient, StorageError> {
    StorageClient::start(StorageOptions {
        database: default_data_dir()?.join("fake.db"),
        with_fake_data: true,
    })
    .await
}
