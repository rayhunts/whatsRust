use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, SharedString, Window, div};
use storage::{ChatSummary, FAKE_ACCOUNT, StorageClient, StorageError};

use super::workspace::Workspace;
use crate::application::startup;

/// The whole window. It shows a short notice until storage is ready.
pub struct Root {
    stage: Stage,
}

enum Stage {
    Starting,
    Failed(SharedString),
    Ready(Entity<Workspace>),
}

impl Root {
    pub fn new(cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            let result = load().await;
            let _ = this.update(cx, |this, cx| {
                this.stage = match result {
                    Ok((storage, chats)) => {
                        Stage::Ready(cx.new(|cx| Workspace::new(storage, chats, cx)))
                    }
                    Err(error) => Stage::Failed(format!("Could not start: {error}").into()),
                };
                cx.notify();
            });
        })
        .detach();
        Self {
            stage: Stage::Starting,
        }
    }

    #[cfg(feature = "benchmark")]
    pub fn workspace(&self) -> Option<Entity<Workspace>> {
        match &self.stage {
            Stage::Ready(workspace) => Some(workspace.clone()),
            Stage::Starting | Stage::Failed(_) => None,
        }
    }
}

async fn load() -> Result<(StorageClient, Vec<ChatSummary>), StorageError> {
    let storage = startup::start_storage().await?;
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
            Stage::Ready(workspace) => return root.child(workspace.clone()),
            Stage::Starting => "Preparing messages…".into(),
            Stage::Failed(error) => error.clone(),
        };
        root.items_center().justify_center().p_8().child(notice)
    }
}
