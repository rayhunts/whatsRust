//! Translates whatsapp-rust events into our own types. This is the only place
//! that decides what a library event means for the user.

use whatsapp_rust::types::events::{
    ConnectFailureReason, Event, EventInterest, EventKind, LoggedOut,
};

use crate::domain::connection::{ConnectionState, QrCode};

/// Why a connection ended for good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ending {
    /// Every QR code ran out before one was scanned.
    QrExpired,
    /// The phone or WhatsApp removed this device, so its keys are useless.
    Unlinked,
    /// Stopped for another reason. The session may still be good, so keep it.
    Blocked(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    State(ConnectionState),
    Ended(Ending),
}

/// The events `translate` understands. The library skips all others for us.
pub fn interest() -> EventInterest {
    EventInterest::of(&[
        EventKind::Connected,
        EventKind::Disconnected,
        EventKind::PairSuccess,
        EventKind::PairError,
        EventKind::PairingQrCode,
        EventKind::PairingQrCodesExhausted,
        EventKind::LoggedOut,
        EventKind::StreamReplaced,
        EventKind::TemporaryBan,
        EventKind::ConnectFailure,
        EventKind::ClientOutdated,
    ])
}

pub fn translate(event: &Event, was_connected: bool) -> Option<Change> {
    let change = match event {
        Event::PairingQrCode(qr) => {
            Change::State(ConnectionState::ScanQr(QrCode::new(qr.code.clone())))
        }
        Event::PairingQrCodesExhausted(_) => Change::Ended(Ending::QrExpired),
        Event::PairSuccess(_) => Change::State(ConnectionState::Connecting),
        Event::PairError(_) => blocked("WhatsApp could not finish linking this device."),
        Event::Connected(_) => Change::State(ConnectionState::Connected),
        // The server also closes the connection once as a normal part of linking.
        Event::Disconnected(_) if was_connected => Change::State(ConnectionState::Reconnecting),
        Event::Disconnected(_) => Change::State(ConnectionState::Connecting),
        Event::LoggedOut(logged_out) => Change::Ended(translate_logout(logged_out)),
        Event::StreamReplaced(_) => blocked("This session was opened in another app."),
        Event::TemporaryBan(ban) => blocked(&format!(
            "WhatsApp has temporarily banned this account for {}.",
            describe_minutes(ban.expire.as_secs().div_ceil(60))
        )),
        Event::ClientOutdated(_) => blocked("WhatsApp no longer accepts this version of the app."),
        // The library keeps retrying these by itself.
        Event::ConnectFailure(failure) if failure.reason.should_reconnect() => return None,
        Event::ConnectFailure(failure) => blocked(&format!(
            "WhatsApp refused the connection ({:?}).",
            failure.reason
        )),
        _ => return None,
    };
    Some(change)
}

/// The library reports several different things as "logged out". Only a removed
/// device makes the keys useless, so only that may delete them.
fn translate_logout(logged_out: &LoggedOut) -> Ending {
    if logged_out.reason == ConnectFailureReason::AccountLocked {
        return Ending::Blocked("WhatsApp has locked this account. Check your phone.".into());
    }
    let unknown_conflict = logged_out
        .raw
        .as_ref()
        .and_then(|stanza| stanza.get_optional_child("conflict"))
        .is_some_and(|conflict| {
            conflict.attrs().optional_string("type").as_deref() != Some("device_removed")
        });
    if unknown_conflict || logged_out.reason != ConnectFailureReason::LoggedOut {
        return Ending::Blocked("WhatsApp ended this session for an unknown reason.".into());
    }
    Ending::Unlinked
}

fn blocked(reason: &str) -> Change {
    Change::Ended(Ending::Blocked(reason.into()))
}

fn describe_minutes(minutes: u64) -> String {
    match minutes {
        0..=1 => "1 minute".into(),
        2..=119 => format!("{minutes} minutes"),
        _ => format!("{} hours", minutes.div_ceil(60)),
    }
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
