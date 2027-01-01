//! What makes the window RenameBot's: the clapperboard in the title bar.

pub use crate::skin::{
    ACCENT, ACCENT_DIM, ACCENT_DIM_HOVER, ACCENT_FILL, ACCENT_FILL_HOVER, ACCENT_TEXT,
};
use crate::skin::{Ink, ON_ACCENT, polygon};
use gpui_kit::{Bounds, Pixels, Window, fill, point, px};
use renamebot::look::Accent;

/// The tile of the icon, whatever accent the user has chosen.
const TILE: Ink = Ink::Hex(Accent::Teal.shades().fill);

/// The icon of the program in small, with the measures of the full icon (on 512): the board and its raised clapper.
pub fn mark(b: Bounds<Pixels>, window: &mut Window) {
    window.paint_quad(fill(b, crate::skin::col(TILE)).corner_radii(px(4.0)));
    let (c, k) = (b.center(), b.size.width / 480.0);
    let at = |x: f32, y: f32| c + point(k * (x - 256.0), k * (y - 256.0));
    polygon(
        window,
        &[
            at(88.0, 256.0),
            at(424.0, 256.0),
            at(424.0, 432.0),
            at(88.0, 432.0),
        ],
        ON_ACCENT,
    );
    let (sin, cos) = 16f32.to_radians().sin_cos();
    let pt = |along: f32, up: f32| {
        at(
            88.0 + along * cos - up * sin,
            236.0 - along * sin - up * cos,
        )
    };
    polygon(
        window,
        &[pt(0.0, 0.0), pt(336.0, 0.0), pt(336.0, 72.0), pt(0.0, 72.0)],
        ON_ACCENT,
    );
    polygon(
        window,
        &[
            pt(138.0, 0.0),
            pt(198.0, 0.0),
            pt(234.0, 72.0),
            pt(174.0, 72.0),
        ],
        TILE,
    );
}
