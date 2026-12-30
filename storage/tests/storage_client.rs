//! Tests through the same client the UI uses.

use std::path::Path;

use pollster::block_on;
use storage::{FAKE_ACCOUNT, PageRequest, StorageClient, StorageError, StorageOptions};

fn start(dir: &Path, with_fake_data: bool) -> Result<StorageClient, StorageError> {
    block_on(StorageClient::start(StorageOptions {
        database: dir.join("app.db"),
        with_fake_data,
    }))
}

#[test]
fn fake_data_is_created_once_and_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let load = || {
        let client = start(dir.path(), true).unwrap();
        let chats = block_on(client.list_chats(FAKE_ACCOUNT)).unwrap();
        let big = chats.iter().find(|chat| chat.name == "Big group").unwrap();
        let page = block_on(client.load_page(big.id, PageRequest::Newest, 100)).unwrap();
        (chats, page)
    };
    let first = load();
    let (chats, page) = &first;
    assert_eq!(chats.len(), 31);
    assert!(page.has_more);
    let newest = page.messages.last().unwrap();
    assert!(newest.text.ends_with("#99999"), "{}", newest.text);

    assert_eq!(load(), first);
}

#[test]
fn a_database_that_cannot_open_is_reported() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("app.db"), "not a database, just text").unwrap();
    assert!(matches!(
        start(dir.path(), false),
        Err(StorageError::Sqlite(_))
    ));
}
