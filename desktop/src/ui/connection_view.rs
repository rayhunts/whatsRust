use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, SharedString, Window, div, px};
use whats_core::ConnectionState;

use super::qr_code::qr_code;
use crate::state::connection::Connection;

/// Everything about being linked: scanning, reconnecting and logging out.
pub struct ConnectionView {
    connection: Entity<Connection>,
    /// "Log out" was clicked and waits for a second, confirming click.
    is_confirming: bool,
}

impl ConnectionView {
    pub fn new(connection: Entity<Connection>, cx: &mut Context<Self>) -> Self {
        cx.observe(&connection, |this, _, cx| {
            this.is_confirming = false;
            cx.notify();
        })
        .detach();
        Self {
            connection,
            is_confirming: false,
        }
    }

    fn retry_button(&self, label: &'static str, cx: &mut Context<Self>) -> Button {
        Button::new("retry")
            .primary()
            .label(label)
            .on_click(cx.listener(|this, _, _, cx| this.connection.read(cx).retry()))
    }

    fn log_out_controls(&self, cx: &mut Context<Self>) -> Div {
        let controls = div().flex().items_center().gap_2();
        if !self.is_confirming {
            return controls.child(
                Button::new("log-out")
                    .label("Log out")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.is_confirming = true;
                        cx.notify();
                    })),
            );
        }
        controls
            .child("Log out and unlink this device?")
            .child(
                Button::new("cancel-log-out")
                    .label("Cancel")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.is_confirming = false;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("confirm-log-out")
                    .danger()
                    .label("Log out")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.is_confirming = false;
                        this.connection.read(cx).log_out();
                        cx.notify();
                    })),
            )
    }

    fn render_linked(&self, is_reconnecting: bool, cx: &mut Context<Self>) -> Div {
        let theme = cx.theme();
        let (muted, muted_text, border) = (theme.muted, theme.muted_foreground, theme.border);
        div()
            .size_full()
            .flex()
            .flex_col()
            .when(is_reconnecting, |screen| {
                screen.child(
                    div()
                        .px_4()
                        .py_1()
                        .text_sm()
                        .bg(muted)
                        .child("Reconnecting…"),
                )
            })
            .child(
                div()
                    .px_4()
                    .py_2()
                    .flex()
                    .justify_end()
                    .border_b_1()
                    .border_color(border)
                    .child(self.log_out_controls(cx)),
            )
            .child(
                centered()
                    .text_color(muted_text)
                    .child("This device is linked. Your chats will appear here in Phase 2."),
            )
    }
}

impl Render for ConnectionView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.connection.read(cx).state().clone();
        match state {
            ConnectionState::Connecting => centered().child("Connecting to WhatsApp…"),
            ConnectionState::ScanQr(_) => {
                let screen = centered().child(title("Link this device")).child(
                    "On your phone, open WhatsApp, then Linked devices, then Link a device.",
                );
                match self.connection.read(cx).qr() {
                    Some(modules) => screen.child(qr_code(modules)),
                    None => screen.child("Could not draw the code. Waiting for the next one."),
                }
            }
            ConnectionState::QrExpired => centered()
                .child(title("The code has expired"))
                .child(self.retry_button("Get a new code", cx)),
            ConnectionState::Connected => self.render_linked(false, cx),
            ConnectionState::Reconnecting => self.render_linked(true, cx),
            ConnectionState::LoggedOut { notice } => centered()
                .child(title("Logged out"))
                .child(paragraph(notice))
                .child(self.retry_button("Link this device", cx)),
            ConnectionState::Blocked { reason } => centered()
                .child(title("Not connected"))
                .child(paragraph(reason))
                .child(self.retry_button("Try again", cx))
                .child(self.log_out_controls(cx)),
        }
    }
}

fn centered() -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_4()
        .p_8()
}

fn title(text: &'static str) -> Div {
    div().text_xl().child(text)
}

fn paragraph(text: String) -> Div {
    div()
        .max_w(px(460.))
        .text_center()
        .child(SharedString::from(text))
}
