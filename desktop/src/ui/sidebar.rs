use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, SharedString, TestSupportExt as _, Window, div, px, uniform_list};
use storage::ChatSummary;

use crate::state::open_chat::OpenChat;

struct ChatRow {
    id: i64,
    name: SharedString,
    preview: SharedString,
}

impl From<ChatSummary> for ChatRow {
    fn from(chat: ChatSummary) -> Self {
        Self {
            id: chat.id,
            name: chat.name.into(),
            // The preview is one line, so line breaks become spaces.
            preview: chat
                .last_message
                .unwrap_or_default()
                .replace('\n', " ")
                .into(),
        }
    }
}

pub struct Sidebar {
    chats: Vec<ChatRow>,
    open_chat: Entity<OpenChat>,
}

impl Sidebar {
    pub fn new(
        chats: Vec<ChatSummary>,
        open_chat: Entity<OpenChat>,
        cx: &mut Context<Self>,
    ) -> Self {
        // Redraw when another chat opens, to move the highlight.
        cx.observe(&open_chat, |_, _, cx| cx.notify()).detach();
        Self {
            chats: chats.into_iter().map(ChatRow::from).collect(),
            open_chat,
        }
    }

    fn render_chat(&self, chat: &ChatRow, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let id = chat.id;
        let is_open = self.open_chat.read(cx).chat_id() == Some(id);
        let theme = cx.theme();
        let hover = theme.sidebar_accent;
        div()
            .id(("chat", id as u64))
            .test_support()
            .h(px(60.))
            .w_full()
            .px_4()
            .flex()
            .flex_col()
            .justify_center()
            .cursor_pointer()
            .when(is_open, |row| row.bg(theme.sidebar_accent))
            .hover(move |row| row.bg(hover))
            .child(div().truncate().child(chat.name.clone()))
            .child(
                div()
                    .truncate()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(chat.preview.clone()),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_chat.update(cx, |chat, cx| chat.open(id, cx));
            }))
    }
}

impl Render for Sidebar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Every row has the same height, so GPUI can skip straight to the visible ones.
        uniform_list(
            "chats",
            self.chats.len(),
            cx.processor(|this, visible: std::ops::Range<usize>, _, cx| {
                this.chats[visible]
                    .iter()
                    .map(|chat| this.render_chat(chat, cx))
                    .collect::<Vec<_>>()
            }),
        )
        .size_full()
    }
}
