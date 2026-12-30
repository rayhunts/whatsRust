//! The real connection, made with whatsapp-rust.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use whatsapp_rust::StoreRelease;
use whatsapp_rust::prelude::{Bot, BotHandle, DeregistrationOutcome, SqliteStore};
use whatsapp_rust::types::events::{Event, EventHandler, EventInterest};
use whatsapp_rust::wacore::store::DevicePropsOverride;

use super::events;
use crate::application::link::{Link, Linker, LogOutResult};
use crate::application::reporter::Reporter;

/// The name shown under "Linked devices" on the phone.
const DEVICE_NAME: &str = "whatsRust";
const RELEASE_TIMEOUT: Duration = Duration::from_secs(5);

pub struct WhatsApp {
    database: PathBuf,
}

impl WhatsApp {
    pub fn new(database: PathBuf) -> Self {
        Self { database }
    }
}

impl Linker for WhatsApp {
    type Link = WhatsAppLink;

    async fn connect(&self, reporter: Arc<Reporter>) -> Result<WhatsAppLink, String> {
        // The library does not restrict who can read the file, so we do it first.
        storage::prepare_private_file(&self.database).map_err(|error| error.to_string())?;
        let path = self
            .database
            .to_str()
            .ok_or("The data folder has a name this app cannot use.")?;
        let store = SqliteStore::open(path)
            .await
            .map_err(|error| format!("Could not open the saved session: {error}"))?;
        let bot = Bot::builder()
            .with_backend(store)
            .with_device_props(DevicePropsOverride::new().with_os(DEVICE_NAME))
            // Phase 3 adds history. Until then there is nowhere to store it.
            .skip_history_sync()
            .with_event_handler(EventForwarder { reporter })
            .build()
            .await
            .map_err(|error| format!("Could not prepare the connection: {error}"))?;
        let released = bot.client().store_release();
        Ok(WhatsAppLink {
            handle: bot.spawn(),
            has_stopped: false,
            released,
        })
    }
}

/// The library calls this directly while it works, so it must return quickly.
struct EventForwarder {
    reporter: Arc<Reporter>,
}

impl EventHandler for EventForwarder {
    fn handle_event(&self, event: Arc<Event>) {
        if let Some(change) = events::translate(&event, self.reporter.was_connected()) {
            self.reporter.report(change);
        }
    }

    fn interest(&self) -> EventInterest {
        events::interest()
    }
}

pub struct WhatsAppLink {
    handle: BotHandle,
    has_stopped: bool,
    released: StoreRelease,
}

impl Link for WhatsAppLink {
    async fn stopped(&mut self) {
        if !self.has_stopped {
            (&mut self.handle).await;
            self.has_stopped = true;
        }
    }

    async fn log_out(self) -> LogOutResult {
        let report = self.handle.client().logout().await;
        LogOutResult {
            confirmed: matches!(report.deregistration, DeregistrationOutcome::Confirmed),
            released: self.close().await,
        }
    }

    async fn close(self) -> bool {
        // Flushes what the library still has in memory. Safe to call twice.
        let _ = self.handle.client().shutdown().await;
        drop(self.handle);
        tokio::time::timeout(RELEASE_TIMEOUT, self.released.wait())
            .await
            .is_ok()
    }
}
