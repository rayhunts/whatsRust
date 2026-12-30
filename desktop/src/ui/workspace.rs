use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Window, div, px};
use storage::{ChatSummary, StorageClient};

use super::chat_view::ChatView;
use super::sidebar::Sidebar;
use crate::state::open_chat::OpenChat;

/// The chat list on the left and the open chat on the right.
pub struct Workspace {
    sidebar: Entity<Sidebar>,
    chat_view: Entity<ChatView>,
    #[cfg(any(test, feature = "benchmark"))]
    pub open_chat: Entity<OpenChat>,
}

impl Workspace {
    pub fn new(storage: StorageClient, chats: Vec<ChatSummary>, cx: &mut Context<Self>) -> Self {
        let open_chat = cx.new(|cx| OpenChat::new(storage, cx));
        Self {
            sidebar: cx.new(|cx| Sidebar::new(chats, open_chat.clone(), cx)),
            chat_view: cx.new(|cx| ChatView::new(open_chat.clone(), cx)),
            #[cfg(any(test, feature = "benchmark"))]
            open_chat,
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .child(
                div()
                    .w(px(280.))
                    .h_full()
                    .flex_none()
                    .border_r_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().sidebar)
                    .child(self.sidebar.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.chat_view.clone()),
            )
    }
}
