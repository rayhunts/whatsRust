use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, SharedString, Window, div};
use storage::{ChatSummary, FAKE_ACCOUNT, StorageClient, StorageError};

use super::connection_view::ConnectionView;
use super::workspace::Workspace;
use crate::application::startup::{self, Mode};
use crate::state::connection::Connection;

/// The whole window: the link to WhatsApp, or the fake chats.
pub struct Root {
    stage: Stage,
}

enum Stage {
    Starting,
    Failed(SharedString),
    Connection(Entity<ConnectionView>),
    FakeChats(Entity<Workspace>),
}

impl Root {
    pub fn new(mode: Mode, cx: &mut Context<Self>) -> Self {
        let stage = match mode {
            Mode::WhatsApp => match startup::start_session() {
                Ok(session) => {
                    let connection = cx.new(|cx| Connection::new(session, cx));
                    Stage::Connection(cx.new(|cx| ConnectionView::new(connection, cx)))
                }
                Err(error) => could_not_start(&error),
            },
            Mode::FakeChats => {
                Self::load_fake_chats(cx);
                Stage::Starting
            }
        };
        Self { stage }
    }

    fn load_fake_chats(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = load().await;
            let _ = this.update(cx, |this, cx| {
                this.stage = match result {
                    Ok((storage, chats)) => {
                        Stage::FakeChats(cx.new(|cx| Workspace::new(storage, chats, cx)))
                    }
                    Err(error) => could_not_start(&error.to_string()),
                };
                cx.notify();
            });
        })
        .detach();
    }

    #[cfg(feature = "benchmark")]
    pub fn workspace(&self) -> Option<Entity<Workspace>> {
        match &self.stage {
            Stage::FakeChats(workspace) => Some(workspace.clone()),
            _ => None,
        }
    }
}

fn could_not_start(error: &str) -> Stage {
    Stage::Failed(format!("Could not start: {error}").into())
}

async fn load() -> Result<(StorageClient, Vec<ChatSummary>), StorageError> {
    let storage = startup::start_fake_storage().await?;
    let chats = storage.list_chats(FAKE_ACCOUNT).await?;
    Ok((storage, chats))
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .size_full()
            .flex()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground);
        let notice = match &self.stage {
            Stage::Connection(view) => return root.child(view.clone()),
            Stage::FakeChats(workspace) => return root.child(workspace.clone()),
            Stage::Starting => "Preparing messages…".into(),
            Stage::Failed(error) => error.clone(),
        };
        root.items_center().justify_center().p_8().child(notice)
    }
}
