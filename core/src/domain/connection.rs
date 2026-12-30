use std::fmt;

/// Where the link to WhatsApp stands. The UI shows exactly one of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    /// Connecting, or finishing the link after a scan.
    Connecting,
    /// Waiting for the phone to scan this code. A newer one may replace it.
    ScanQr(QrCode),
    /// Every code WhatsApp gave us has run out.
    QrExpired,
    Connected,
    /// The connection dropped. The library is trying again by itself.
    Reconnecting,
    /// The link is gone and its keys are deleted. Linking again needs a new scan.
    LoggedOut {
        notice: String,
    },
    /// Something stopped the connection, but the saved session is kept.
    Blocked {
        reason: String,
    },
}

/// The text inside a QR code. It contains a secret that lets a phone link this
/// device, so `Debug` hides it to keep it out of logs.
#[derive(Clone, PartialEq, Eq)]
pub struct QrCode(String);

impl QrCode {
    pub fn new(text: String) -> Self {
        Self(text)
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for QrCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("QrCode(hidden)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_never_contains_the_code() {
        let state = ConnectionState::ScanQr(QrCode::new("secret-text".into()));
        assert!(!format!("{state:?}").contains("secret-text"));
    }
}
