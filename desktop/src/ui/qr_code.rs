use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Div, black, canvas, div, fill, point, px, size, white};

use crate::state::qr_modules::QrModules;

/// Whole pixels keep the edges sharp for the phone's camera.
const SQUARE: f32 = 4.;
/// Scanners need an empty border four squares wide.
const BORDER: usize = 4;

/// Always black on white. Many scanners cannot read a dark-theme code.
pub fn qr_code(modules: Rc<QrModules>) -> Div {
    let side = px((modules.width + 2 * BORDER) as f32 * SQUARE);
    let paint = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            for (row, column, length) in modules.dark_strips() {
                let corner = point(
                    px((column + BORDER) as f32 * SQUARE),
                    px((row + BORDER) as f32 * SQUARE),
                );
                let strip = Bounds::new(
                    bounds.origin + corner,
                    size(px(length as f32 * SQUARE), px(SQUARE)),
                );
                window.paint_quad(fill(strip, black()));
            }
        },
    );
    div()
        .size(side)
        .flex_none()
        .bg(white())
        .child(paint.size_full())
}
