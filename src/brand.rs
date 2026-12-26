//! What makes the window RenameBot's: a petrol blue accent and the clapperboard in the title bar.

use crate::skin::polygon;
use gpui_kit::{Bounds, Pixels, Window, fill, point, px};

/// Progress bar and outlines.
pub const ACCENT: u32 = 0x2f93ad;
/// Fill of the main buttons and of the icon tile.
pub const ACCENT_FILL: u32 = 0x1e6f86;
/// The same fill under the pointer.
pub const ACCENT_FILL_HOVER: u32 = 0x247c94;
/// The accent as text or outline on a dark background: lighter, so it stays readable.
pub const ACCENT_TEXT: u32 = 0x86cde0;
pub const ACCENT_DIM: u32 = 0x18323a;
/// A selected choice under the pointer: a step lighter than the dim accent.
pub const ACCENT_DIM_HOVER: u32 = 0x1f414b;

/// The icon of the program in small, with the measures of the full icon (on 512): the board and its raised clapper.
pub fn mark(b: Bounds<Pixels>, window: &mut Window) {
    window.paint_quad(fill(b, crate::skin::col(ACCENT_FILL)).corner_radii(px(4.0)));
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
        0xffffff,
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
        0xffffff,
    );
    polygon(
        window,
        &[
            pt(138.0, 0.0),
            pt(198.0, 0.0),
            pt(234.0, 72.0),
            pt(174.0, 72.0),
        ],
        ACCENT_FILL,
    );
}
