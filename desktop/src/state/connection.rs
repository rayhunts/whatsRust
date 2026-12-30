use std::rc::Rc;

use gpui_kit::Context;
use whats_core::{ConnectionState, Session};

use super::qr_modules::QrModules;

/// The link to WhatsApp as the screen sees it.
pub struct Connection {
    session: Session,
    state: ConnectionState,
    /// The current code, ready to draw. Present only while waiting for a scan.
    qr: Option<Rc<QrModules>>,
}

impl Connection {
    pub fn new(session: Session, cx: &mut Context<Self>) -> Self {
        let mut states = session.states();
        cx.spawn(async move |this, cx| {
            loop {
                let state = states.borrow_and_update().clone();
                if this.update(cx, |this, cx| this.show(state, cx)).is_err() {
                    return;
                }
                if states.changed().await.is_err() {
                    return;
                }
            }
        })
        .detach();
        // Close the connection before the app exits. GPUI allows a short time for it.
        cx.on_app_quit(|this, _| this.session.quit()).detach();
        Self {
            session,
            state: ConnectionState::Connecting,
            qr: None,
        }
    }

    pub fn state(&self) -> &ConnectionState {
        &self.state
    }

    pub fn qr(&self) -> Option<Rc<QrModules>> {
        self.qr.clone()
    }

    pub fn retry(&self) {
        self.session.retry();
    }

    pub fn log_out(&self) {
        self.session.log_out();
    }

    fn show(&mut self, state: ConnectionState, cx: &mut Context<Self>) {
        self.qr = match &state {
            ConnectionState::ScanQr(code) => QrModules::encode(code.text()).map(Rc::new),
            _ => None,
        };
        self.state = state;
        cx.notify();
    }
}
