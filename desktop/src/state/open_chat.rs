use std::ops::Range;

use gpui_kit::{Context, ListAlignment, ListState, SharedString, Task, px};
use storage::{Page, PageRequest, StorageClient, StorageError};

use super::message_window::MessageWindow;

const PAGE_SIZE: usize = 100;
/// Load the next page when this few rows remain, so it arrives before it is needed.
const LOAD_AHEAD_ROWS: usize = 40;
/// How far outside the visible area rows are measured. A single scroll step can
/// only move over measured rows, so this must exceed a fast flick.
const OVERDRAW: f32 = 800.;

/// The chat on screen, and the loading of its pages.
pub struct OpenChat {
    storage: StorageClient,
    chat_id: Option<i64>,
    messages: MessageWindow,
    /// GPUI's record of row heights and scroll position. It must always have
    /// exactly as many rows as `messages`.
    list: ListState,
    /// The page being loaded. Dropping it cancels the load.
    loading: Option<Task<()>>,
    error: Option<SharedString>,
}

impl OpenChat {
    pub fn new(storage: StorageClient, cx: &mut Context<Self>) -> Self {
        // With `Top`, GPUI keeps an exact scroll position everywhere, even at the
        // end. `Bottom` would stick to the end and jump when newer rows arrive.
        let list = ListState::new(0, ListAlignment::Top, px(OVERDRAW));
        let this = cx.weak_entity();
        // GPUI is still using the list while this runs, so it must not touch
        // `list`. Starting a load only changes our own fields.
        list.set_scroll_handler(move |event, _, cx| {
            let _ = this.update(cx, |this, cx| {
                this.load_near(event.visible_range.clone(), cx);
            });
        });
        Self {
            storage,
            chat_id: None,
            messages: MessageWindow::default(),
            list,
            loading: None,
            error: None,
        }
    }

    pub fn chat_id(&self) -> Option<i64> {
        self.chat_id
    }

    pub fn messages(&self) -> &MessageWindow {
        &self.messages
    }

    pub fn list(&self) -> &ListState {
        &self.list
    }

    pub fn error(&self) -> Option<&SharedString> {
        self.error.as_ref()
    }

    #[cfg(test)]
    pub fn is_loading(&self) -> bool {
        self.loading.is_some()
    }

    /// Shows the newest messages of a chat.
    pub fn open(&mut self, chat_id: i64, cx: &mut Context<Self>) {
        self.chat_id = Some(chat_id);
        self.messages = MessageWindow::default();
        self.list.reset(0);
        self.load(chat_id, PageRequest::Newest, cx);
        cx.notify();
    }

    fn load_near(&mut self, visible: Range<usize>, cx: &mut Context<Self>) {
        let Some(chat_id) = self.chat_id else { return };
        if self.loading.is_some() {
            return;
        }
        let near_start = visible.start < LOAD_AHEAD_ROWS;
        let near_end = visible.end + LOAD_AHEAD_ROWS > self.messages.len();
        if near_start
            && self.messages.has_older
            && let Some(oldest) = self.messages.oldest()
        {
            self.load(chat_id, PageRequest::OlderThan(oldest), cx);
        } else if near_end
            && self.messages.has_newer
            && let Some(newest) = self.messages.newest()
        {
            self.load(chat_id, PageRequest::NewerThan(newest), cx);
        }
    }

    fn load(&mut self, chat_id: i64, request: PageRequest, cx: &mut Context<Self>) {
        let storage = self.storage.clone();
        self.loading = Some(cx.spawn(async move |this, cx| {
            let result = storage.load_page(chat_id, request, PAGE_SIZE).await;
            let _ = this.update(cx, |this, cx| {
                this.loading = None;
                this.show(request, result);
                cx.notify();
            });
        }));
    }

    fn show(&mut self, request: PageRequest, result: Result<Page, StorageError>) {
        let page = match result {
            Ok(page) => page,
            Err(error) => {
                self.error = Some(format!("Could not load messages: {error}").into());
                return;
            }
        };
        self.error = None;
        match request {
            PageRequest::Newest => {
                self.messages = MessageWindow::from_newest(page);
                self.list.reset(self.messages.len());
                self.list.scroll_to_end();
            }
            // Both splices keep the row at the top of the screen where it is.
            PageRequest::OlderThan(_) => {
                let change = self.messages.add_older(page);
                self.list.splice(0..0, change.added);
                let len = self.messages.len();
                self.list.splice(len..len + change.removed, 0);
            }
            PageRequest::NewerThan(_) => {
                let old_len = self.messages.len();
                let change = self.messages.add_newer(page);
                self.list.splice(old_len..old_len, change.added);
                self.list.splice(0..change.removed, 0);
            }
        }
    }
}
