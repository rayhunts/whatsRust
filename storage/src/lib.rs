//! The app's own database: chats and messages.
//!
//! The WhatsApp session (device keys) lives in a separate database that the
//! whatsapp-rust library owns. Nothing here reads or writes it.
//!
//! - `domain`: plain types. Knows nothing about SQLite.
//! - `infrastructure`: SQLite connection, migrations and queries.
//! - `application`: the storage thread, and the client the UI uses to talk to it.

mod application;
mod domain;
mod error;
mod infrastructure;

pub use application::fake_data::FAKE_ACCOUNT;
pub use application::storage_thread::{StorageClient, StorageOptions};
pub use domain::chat::ChatSummary;
pub use domain::message::{Message, NewMessage};
pub use domain::page::{Cursor, Page, PageRequest};
pub use error::StorageError;
pub use infrastructure::data_dir::{default_data_dir, prepare_private_file};
