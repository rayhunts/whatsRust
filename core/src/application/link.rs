//! What the supervisor needs from a WhatsApp connection. The real one is in
//! `infrastructure::whatsapp`; tests use a fake one.

use std::sync::Arc;

use super::reporter::Reporter;

pub trait Linker: Send + 'static {
    type Link: Link;

    /// Starts connecting. Everything that happens next goes to `reporter`.
    fn connect(
        &self,
        reporter: Arc<Reporter>,
    ) -> impl Future<Output = Result<Self::Link, String>> + Send;
}

pub trait Link: Send {
    /// Returns when the connection has stopped for good.
    fn stopped(&mut self) -> impl Future<Output = ()> + Send;

    /// Asks WhatsApp to unlink this device, then closes.
    fn log_out(self) -> impl Future<Output = LogOutResult> + Send;

    /// Closes but stays linked. Returns whether the session file was let go.
    fn close(self) -> impl Future<Output = bool> + Send;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogOutResult {
    /// WhatsApp confirmed that the device is unlinked.
    pub confirmed: bool,
    /// The library let go of the session file, so it can be deleted.
    pub released: bool,
}
