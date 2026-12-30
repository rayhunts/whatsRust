use std::time::Duration;

use whatsapp_rust::types::events::{
    ClientOutdated, ConnectFailure, PairingQrCode, PairingQrCodesExhausted, StreamReplaced,
    TempBanReason, TemporaryBan,
};
use whatsapp_rust::wacore_binary::builder::NodeBuilder;

use super::*;

fn logged_out(reason: ConnectFailureReason, conflict: Option<&str>) -> Event {
    let stanza = conflict.map(|kind| {
        NodeBuilder::new("stream:error")
            .children([NodeBuilder::new("conflict").attr("type", kind).build()])
            .build()
    });
    Event::LoggedOut(Box::new(
        LoggedOut::builder()
            .on_connect(false)
            .reason(reason)
            .maybe_raw(stanza)
            .build(),
    ))
}

fn connect_failure(reason: ConnectFailureReason) -> Event {
    Event::ConnectFailure(ConnectFailure::builder().reason(reason).build())
}

#[test]
fn a_qr_code_is_shown_and_running_out_ends_the_connection() {
    let qr = PairingQrCode::builder()
        .code("text".into())
        .timeout(Duration::from_secs(60))
        .build();
    assert_eq!(
        translate(&Event::PairingQrCode(qr), false),
        Some(Change::State(ConnectionState::ScanQr(QrCode::new(
            "text".into()
        ))))
    );
    let exhausted = PairingQrCodesExhausted::builder()
        .disconnected(true)
        .build();
    assert_eq!(
        translate(&Event::PairingQrCodesExhausted(exhausted), false),
        Some(Change::Ended(Ending::QrExpired))
    );
}

#[test]
fn only_a_removed_device_counts_as_unlinked() {
    use ConnectFailureReason::{AccountLocked, LoggedOut, UnknownLogout};
    for event in [
        logged_out(LoggedOut, None),
        logged_out(LoggedOut, Some("device_removed")),
    ] {
        assert_eq!(
            translate(&event, true),
            Some(Change::Ended(Ending::Unlinked))
        );
    }
    for event in [
        logged_out(AccountLocked, None),
        logged_out(UnknownLogout, None),
        logged_out(LoggedOut, Some("something_new")),
    ] {
        assert!(matches!(
            translate(&event, true),
            Some(Change::Ended(Ending::Blocked(_)))
        ));
    }
}

#[test]
fn bans_refusals_and_other_apps_keep_the_session() {
    let ban = TemporaryBan::builder()
        .code(TempBanReason::SentToTooManyPeople)
        .expire(Duration::from_secs(7_200))
        .build();
    for event in [
        Event::TemporaryBan(Box::new(ban)),
        Event::StreamReplaced(StreamReplaced::builder().build()),
        Event::ClientOutdated(ClientOutdated::builder().build()),
        connect_failure(ConnectFailureReason::Generic),
    ] {
        assert!(matches!(
            translate(&event, true),
            Some(Change::Ended(Ending::Blocked(_)))
        ));
    }
}

#[test]
fn a_busy_server_is_not_an_ending() {
    let event = connect_failure(ConnectFailureReason::ServiceUnavailable);
    assert_eq!(translate(&event, true), None);
}

#[test]
fn ban_times_are_readable() {
    assert_eq!(describe_minutes(1), "1 minute");
    assert_eq!(describe_minutes(45), "45 minutes");
    assert_eq!(describe_minutes(1_440), "24 hours");
}
