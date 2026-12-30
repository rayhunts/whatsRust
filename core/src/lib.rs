//! The link to WhatsApp, built on whatsapp-rust. Nothing here knows about the UI.
//!
//! - `domain`: the connection states the UI can show.
//! - `infrastructure`: turns library events into our own types, and looks after
//!   the session file.
//! - `application`: runs the connection and carries out commands.

mod application;
mod domain;
mod infrastructure;

pub use application::session::{Session, SessionError};
#[cfg(feature = "test-support")]
pub use application::{session::FakePeer, supervisor::Command};
pub use domain::connection::{ConnectionState, QrCode};
