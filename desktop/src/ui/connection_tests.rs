//! Shows each connection screen in a headless window and clicks its buttons.

use gpui_kit::base::Root as KitRoot;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AnyWindowHandle, AppContext as _, TestAppContext, px, size};
use whats_core::{Command, ConnectionState, FakePeer, QrCode, Session};

use super::connection_view::ConnectionView;
use crate::state::connection::Connection;

struct Fixture {
    cx: TestAppContext,
    window: AnyWindowHandle,
    peer: FakePeer,
}

impl Fixture {
    fn new(cx: &mut TestAppContext) -> Self {
        cx.update(gpui_kit::init);
        let (session, peer) = Session::fake();
        let window = cx.open_window(size(px(1000.), px(700.)), |window, cx| {
            let connection = cx.new(|cx| Connection::new(session, cx));
            let view = cx.new(|cx| ConnectionView::new(connection, cx));
            KitRoot::new(view, window, cx)
        });
        Self {
            cx: cx.clone(),
            window: window.into(),
            peer,
        }
    }

    fn show(&mut self, state: ConnectionState) {
        self.peer.states.send_replace(state);
        self.cx.run_until_parked();
        self.cx
            .update_window(self.window, |_, window, cx| window.render_frame(cx))
            .unwrap();
    }

    fn click(&mut self, button: &'static str) {
        self.cx
            .update_window(self.window, |_, window, cx| window.click(button, cx))
            .unwrap();
        self.cx.run_until_parked();
    }

    fn has(&mut self, button: &'static str) -> bool {
        self.cx
            .update_window(self.window, |_, window, cx| {
                window.render_frame(cx);
                window.try_find(button).is_some()
            })
            .unwrap()
    }
}

#[gpui_kit::test]
fn t02_an_expired_code_can_be_replaced(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx);
    test.show(ConnectionState::ScanQr(QrCode::new("code".into())));
    assert!(!test.has("retry"));
    test.show(ConnectionState::QrExpired);
    test.click("retry");
    assert_eq!(test.peer.commands.try_recv(), Ok(Command::Retry));
}

#[gpui_kit::test]
fn t04_being_unlinked_offers_linking_again(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx);
    test.show(ConnectionState::Connected);
    test.show(ConnectionState::LoggedOut {
        notice: "notice".into(),
    });
    test.click("retry");
    assert_eq!(test.peer.commands.try_recv(), Ok(Command::Retry));
}

#[gpui_kit::test]
fn logging_out_needs_a_second_click(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx);
    test.show(ConnectionState::Connected);
    test.click("log-out");
    assert!(test.peer.commands.try_recv().is_err());
    test.click("cancel-log-out");
    assert!(test.peer.commands.try_recv().is_err());
    test.click("log-out");
    test.click("confirm-log-out");
    assert_eq!(test.peer.commands.try_recv(), Ok(Command::LogOut));
}

#[gpui_kit::test]
fn every_problem_has_a_way_out(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx);
    test.show(ConnectionState::Blocked {
        reason: "reason".into(),
    });
    assert!(test.has("retry") && test.has("log-out"));
}
