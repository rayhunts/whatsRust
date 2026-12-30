use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, div, px};

use crate::state::message_window::MessageRow;

pub fn message_row(row: &MessageRow, cx: &App) -> Div {
    let theme = cx.theme();
    let (background, foreground) = if row.is_outgoing {
        (theme.primary, theme.primary_foreground)
    } else {
        (theme.secondary, theme.secondary_foreground)
    };
    let bubble = div()
        .max_w(px(560.))
        .min_w_0()
        .px_3()
        .py_2()
        .rounded_lg()
        .bg(background)
        .text_color(foreground)
        .when(!row.is_outgoing, |bubble| {
            bubble.child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(row.sender.clone()),
            )
        })
        .child(row.text.clone())
        .child(
            div()
                .flex()
                .justify_end()
                .text_xs()
                .opacity(0.7)
                .child(row.time.clone()),
        );
    div()
        .w_full()
        .px_4()
        .py_1()
        .flex()
        .when(row.is_outgoing, |line| line.justify_end())
        .child(bubble)
}
