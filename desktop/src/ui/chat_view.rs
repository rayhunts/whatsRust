use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Empty, Entity, Window, div, list};

use super::message_row::message_row;
use crate::state::open_chat::OpenChat;

/// The messages of the open chat.
pub struct ChatView {
    open_chat: Entity<OpenChat>,
}

impl ChatView {
    pub fn new(open_chat: Entity<OpenChat>, cx: &mut Context<Self>) -> Self {
        cx.observe(&open_chat, |_, _, cx| cx.notify()).detach();
        Self { open_chat }
    }
}

impl Render for ChatView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chat = self.open_chat.read(cx);
        let pane = div().size_full().flex().flex_col();
        if chat.chat_id().is_none() {
            return pane
                .items_center()
                .justify_center()
                .text_color(cx.theme().muted_foreground)
                .child("Choose a chat");
        }

        // Only rows on or near the screen are built, and each may have its own height.
        let open_chat = self.open_chat.clone();
        let messages = list(chat.list().clone(), move |index, _, cx| {
            match open_chat.read(cx).messages().row(index) {
                Some(row) => message_row(row, cx).into_any_element(),
                None => Empty.into_any_element(),
            }
        });
        pane.when_some(chat.error().cloned(), |pane, error| {
            pane.child(
                div()
                    .p_3()
                    .bg(cx.theme().danger)
                    .text_color(cx.theme().danger_foreground)
                    .child(error),
            )
        })
        .child(messages.flex_1().w_full())
    }
}
