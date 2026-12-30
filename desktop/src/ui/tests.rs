//! Drives the real chat list and message list in a headless window.

use std::time::{Duration, Instant};

use gpui_kit::base::Root as KitRoot;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Entity, Pixels, ScrollDelta, TestAppContext, point, px, size,
};
use storage::{FAKE_ACCOUNT, StorageClient, StorageOptions};

use super::workspace::Workspace;
use crate::state::message_window::MAX_LOADED;
use crate::state::open_chat::OpenChat;

struct Fixture {
    cx: TestAppContext,
    window: AnyWindowHandle,
    chat: Entity<OpenChat>,
    _dir: tempfile::TempDir,
}

impl Fixture {
    async fn new(cx: &mut TestAppContext) -> Self {
        // The storage thread is a real thread, so the test has to wait for it.
        cx.executor().allow_parking();
        cx.update(gpui_kit::init);
        let dir = tempfile::tempdir().unwrap();
        let storage = StorageClient::start(StorageOptions {
            database: dir.path().join("fake.db"),
            with_fake_data: true,
        })
        .await
        .unwrap();
        let chats = storage.list_chats(FAKE_ACCOUNT).await.unwrap();

        let mut chat = None;
        let window = cx.open_window(size(px(1000.), px(700.)), |window, cx| {
            let workspace = cx.new(|cx| Workspace::new(storage, chats, cx));
            chat = Some(workspace.read(cx).open_chat.clone());
            KitRoot::new(workspace, window, cx)
        });
        Self {
            cx: cx.clone(),
            window: window.into(),
            chat: chat.unwrap(),
            _dir: dir,
        }
    }

    fn draw(&mut self) {
        self.cx
            .update_window(self.window, |_, window, cx| window.render_frame(cx))
            .unwrap();
    }

    fn click_chat(&mut self, id: i64) {
        self.cx
            .update_window(self.window, |_, window, cx| {
                window.click(("chat", id as u64), cx);
            })
            .unwrap();
    }

    /// Sends a real scroll event over the messages. Positive scrolls to older ones.
    fn scroll(&mut self, distance: f32) {
        self.cx
            .update_window(self.window, |_, window, cx| {
                let position = self.chat.read(cx).list().viewport_bounds().center();
                let event = gpui_kit::ScrollEvent {
                    position,
                    delta: ScrollDelta::Pixels(point(px(0.), px(distance))),
                    ..Default::default()
                };
                window.dispatch_event(gpui_kit::InputEvent::to_platform_input(event), cx);
            })
            .unwrap();
    }

    fn wait_until_loaded(&mut self) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            self.cx.run_until_parked();
            if !self.chat.read_with(&self.cx, |chat, _| chat.is_loading()) {
                return;
            }
            assert!(Instant::now() < deadline, "loading took too long");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The row at the top of the screen, and where it is drawn.
    fn top_row(&self) -> (i64, Pixels) {
        self.chat.read_with(&self.cx, |chat, _| {
            let index = chat.list().logical_scroll_top().item_ix;
            let id = chat.messages().row(index).unwrap().cursor.id;
            (id, chat.list().bounds_for_item(index).unwrap().top())
        })
    }

    fn oldest_id(&self) -> i64 {
        self.chat
            .read_with(&self.cx, |chat, _| chat.messages().oldest().unwrap().id)
    }

    fn newest_id(&self) -> i64 {
        self.chat
            .read_with(&self.cx, |chat, _| chat.messages().newest().unwrap().id)
    }

    /// Scrolls until a page has loaded, and checks that its arrival did not move
    /// what the reader was looking at.
    fn scroll_until_a_page_arrives(&mut self, distance: f32) {
        for _ in 0..500 {
            self.scroll(distance);
            self.draw();
            if self.chat.read_with(&self.cx, |chat, _| chat.is_loading()) {
                let before = self.top_row();
                self.wait_until_loaded();
                self.draw();
                assert_eq!(self.top_row(), before, "the page moved the text");
                return;
            }
        }
        panic!("scrolling never loaded a page");
    }
}

#[gpui_kit::test]
async fn t12_pages_load_in_both_directions_without_jumps(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx).await;
    test.draw();
    test.click_chat(1);
    test.wait_until_loaded();
    test.draw();

    let newest = test.newest_id();
    assert_eq!(newest, 100_000, "a chat opens on its newest message");
    let last_row_is_visible = test.chat.read_with(&test.cx, |chat, _| {
        chat.list()
            .item_is_below_viewport(chat.messages().len() - 1)
            == Some(false)
    });
    assert!(last_row_is_visible);

    // Far enough back that the newest messages are dropped from memory.
    let pages = MAX_LOADED / 100 + 2;
    for _ in 0..pages {
        let oldest = test.oldest_id();
        test.scroll_until_a_page_arrives(400.);
        assert_eq!(test.oldest_id(), oldest - 100);
    }
    assert!(test.newest_id() < newest);
    let loaded = test
        .chat
        .read_with(&test.cx, |chat, _| chat.messages().len());
    assert_eq!(loaded, MAX_LOADED);

    while test.newest_id() < newest {
        test.scroll_until_a_page_arrives(-400.);
    }
}

#[gpui_kit::test]
async fn opening_another_chat_shows_only_that_chat(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx).await;
    test.draw();
    // Switch before the first chat has finished loading.
    test.click_chat(1);
    test.click_chat(11);
    test.wait_until_loaded();
    test.draw();
    // Chat 1 has 100,000 messages and the ten after it have 200 each.
    assert_eq!(test.newest_id(), 102_000);
}
