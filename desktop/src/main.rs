//! The desktop app: opens the window and hands over to `ui`.
//!
//! - `application`: starts the WhatsApp connection or the fake chats.
//! - `state`: what is loaded and selected. Holds no visual code.
//! - `ui`: draws the state and turns clicks and scrolling into changes to it.

mod application;
#[cfg(feature = "benchmark")]
mod benchmark;
mod state;
mod ui;

use gpui_kit::{
    App, AppContext as _, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions, WindowBounds,
    WindowOptions, actions, px, size,
};

use application::startup::Mode;
use ui::root::Root;

actions!(whats_rust, [Quit]);

const QUIT_KEYS: &str = if cfg!(target_os = "macos") {
    "cmd-q"
} else {
    "ctrl-q"
};

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.bind_keys([KeyBinding::new(QUIT_KEYS, Quit, None)]);
            cx.set_menus(vec![Menu {
                name: "whatsRust".into(),
                items: vec![MenuItem::action("Quit whatsRust", Quit)],
                disabled: false,
            }]);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            open_main_window(cx);
            cx.activate(true);
        });
}

fn open_main_window(cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1100.), px(760.)),
            cx,
        ))),
        window_min_size: Some(size(px(640.), px(400.))),
        titlebar: Some(TitlebarOptions {
            title: Some("whatsRust".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let opening = gpui_kit::open_window(options, cx, |window, cx| {
        let mode = Mode::from_arguments(std::env::args());
        let root = cx.new(|cx| Root::new(mode, cx));
        #[cfg(feature = "benchmark")]
        if std::env::args().any(|argument| argument == "--benchmark") {
            benchmark::start(root.clone(), window, cx);
        }
        #[cfg(not(feature = "benchmark"))]
        let _ = window;
        root
    });
    cx.spawn(async move |cx| {
        if let Err(error) = opening.await {
            eprintln!("Could not open the window: {error}");
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GPUI panics at startup on a shortcut it cannot read.
    #[test]
    fn quit_shortcut_is_valid() {
        KeyBinding::new(QUIT_KEYS, Quit, None);
    }
}
