//! The look shared by Pressa, Stiva and RenameBot: colours, text sizes and the controls the component library does not
//! draw the way these windows want. This file is the same in the three repositories; what tells the apps apart, the
//! accent colour and the mark in the title bar, is in `brand.rs`.
#![allow(dead_code)]

use crate::brand;
use crate::icons::Glyph;
#[allow(unused_imports)]
pub use gpui_kit::base::A11yDisabledExt;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Theme, ThemeMode, TitleBar,
    button::{Button, ButtonCustomVariant, ButtonRounded, ButtonVariants as _},
    h_flex,
    menu::{DropdownMenu as _, PopupMenuItem},
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, App, Bounds, BoxShadow, ClickEvent, ClipboardEntry,
    Decorations, DefiniteLength, Div, ElementId, Empty, ExternalPaths, Hsla, MouseButton,
    PathBuilder, Pixels, Point, Rems, Role, SharedString, Stateful, TextRun, Window, WindowBounds,
    WindowControlArea, WindowDecorations, WindowOptions, canvas, div, font, point, px, relative,
    rems, rgb, size,
};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

pub const BG: u32 = 0x1a1c1e;
pub const PANEL: u32 = 0x222527;
pub const CARD: u32 = 0x2a2d30;
pub const FIELD: u32 = 0x34383b;
/// The edge of a field, a checkbox or a slider: three to one against the card it sits on, so the control can be seen.
pub const EDGE: u32 = 0x767b80;
pub const LINE: u32 = 0x3b4044;
pub const TEXT: u32 = 0xe8eaec;
pub const MUTED: u32 = 0x9ba1a7;
pub const TITLE: u32 = 0x0f1011;
pub const ON_ACCENT: u32 = 0xffffff;
pub const DANGER: u32 = 0xff6e6e;
pub const DANGER_DIM: u32 = 0x412528;
pub const DANGER_DIM_HOVER: u32 = 0x522e31;
/// A finished job.
pub const SUCCESS: u32 = 0x4ec38b;
/// Something to look at that is not an error.
pub const WARN: u32 = 0xe3a63c;
pub const HOVER: u32 = 0x42474c;
pub const PRESSED: u32 = 0x4c5258;

/// The five sizes of text: the fine print, the secondary line, the text of the window, a title in a card or a
/// question, and the heading of a page.
pub const T_SMALL: f32 = 12.0;
pub const T_CAPTION: f32 = 13.0;
pub const T_BODY: f32 = 14.5;
pub const T_TITLE: f32 = 17.0;
pub const T_HEADING: f32 = 20.0;

/// The size of text the library calls one rem.
const REM: f32 = 16.0;

pub fn col(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// A length that follows the zoom of the window. `u(12.0)` is 12 pixels at 100%.
pub fn u(pixels: f32) -> Rems {
    rems(pixels / REM)
}

/// Dresses the library in the colours of the app, dark whatever the system says, at `zoom` (1.0 is 100%). Called once
/// after `gpui_kit::init` and again whenever the zoom changes.
pub fn apply(zoom: f32, cx: &mut App) {
    if !cx.theme().is_dark() {
        Theme::change(ThemeMode::Dark, None, cx);
    }
    Theme::update(cx, |t| {
        t.font_size = px(REM * zoom);
        t.mono_font_size = px(12.5 * zoom);
        t.radius = px(9.0);
        t.radius_lg = px(14.0);
        t.shadow = false;

        t.background = col(BG);
        t.foreground = col(TEXT);
        t.border = col(LINE);
        t.window_border = col(LINE);
        t.input = col(EDGE);
        t.ring = col(brand::ACCENT_TEXT);
        t.caret = col(TEXT);
        t.selection = col(brand::ACCENT).opacity(0.45);
        t.muted = col(FIELD);
        t.muted_foreground = col(MUTED);
        t.accent = col(HOVER);
        t.accent_foreground = col(TEXT);
        t.popover = col(PANEL);
        t.popover_foreground = col(TEXT);
        t.link = col(brand::ACCENT_TEXT);
        t.link_hover = col(TEXT);
        t.link_active = col(TEXT);
        t.primary = col(brand::ACCENT_FILL);
        t.primary_hover = col(brand::ACCENT_FILL_HOVER);
        t.primary_active = col(brand::ACCENT_FILL);
        t.primary_foreground = col(ON_ACCENT);
        t.button_primary = col(brand::ACCENT_FILL);
        t.button_primary_hover = col(brand::ACCENT_FILL_HOVER);
        t.button_primary_active = col(brand::ACCENT_FILL);
        t.button_primary_foreground = col(ON_ACCENT);
        t.secondary = col(FIELD);
        t.secondary_hover = col(HOVER);
        t.secondary_active = col(PRESSED);
        t.secondary_foreground = col(TEXT);
        t.button_secondary = col(FIELD);
        t.button_secondary_hover = col(HOVER);
        t.button_secondary_active = col(PRESSED);
        t.button_secondary_foreground = col(TEXT);
        t.button = col(FIELD);
        t.button_hover = col(HOVER);
        t.button_active = col(PRESSED);
        t.button_foreground = col(TEXT);
        // The close button of the title bar takes these three: the red Windows gives it.
        t.danger = col(0xe81123);
        t.danger_active = col(0xb80d1c);
        t.danger_foreground = col(ON_ACCENT);
        t.button_danger = col(DANGER_DIM);
        t.button_danger_hover = col(DANGER_DIM_HOVER);
        t.button_danger_active = col(DANGER_DIM);
        t.button_danger_foreground = col(DANGER);
        t.success = col(SUCCESS);
        t.warning = col(WARN);
        t.progress_bar = col(brand::ACCENT);
        t.slider_bar = col(brand::ACCENT);
        t.slider_thumb = col(TEXT);
        t.switch = col(FIELD);
        t.scrollbar = col(BG).opacity(0.0);
        t.scrollbar_thumb = col(PRESSED);
        t.scrollbar_thumb_hover = col(EDGE);
        t.list_active = col(brand::ACCENT_DIM);
        t.list_active_border = col(brand::ACCENT);
        t.list_hover = col(HOVER);
        t.title_bar = col(TITLE);
        t.title_bar_border = col(TITLE);
        t.overlay = col(0x000000).opacity(0.5);
    });
}

/// On Linux, the font fontconfig gives for "sans-serif", as the rest of the desktop shows it: the library would look
/// for one few systems have and fall back on a list of its own. Windows and macOS already get theirs. Called once,
/// after the first `apply`.
pub fn use_system_font(cx: &mut App) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let asked = std::process::Command::new("fc-match")
        .args(["-f", "%{family[0]}", "sans-serif:weight=80"])
        .output();
    let Some(family) = asked
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
    else {
        return;
    };
    if cx.text_system().all_font_names().contains(&family) {
        Theme::update(cx, |t| t.font_family = family.into());
    }
}

/// The height of a line that the interface font itself asks for, which is what egui used; without this GPUI spreads
/// lines to 1.6 times the size of the text. For `.line_height(..)` on the root of the window.
pub fn line_height(cx: &App) -> DefiniteLength {
    let fonts = cx.text_system();
    let id = fonts.resolve_font(&font(cx.theme().font_family.clone()));
    let tall = f32::from(fonts.ascent(id, px(100.0))).abs()
        + f32::from(fonts.descent(id, px(100.0))).abs();
    relative((tall / 100.0).clamp(1.1, 1.6))
}

/// On Linux the shadow around a window that draws its own frame is part of its surface: 20 pixels on every side, so this
/// is what the size GPUI knows has more than the window as it is seen. An app that saves its size has to take it off.
pub const SHADOW: f32 = if cfg!(target_os = "linux") { 40.0 } else { 0.0 };

fn on_wayland() -> bool {
    ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|v| !v.is_empty()))
}

/// How the window opens: no frame of the system, since `title_bar` draws it, except for the three buttons on macOS.
/// `start` and `min` are the measures of the window as it is seen.
pub fn window_options(
    app_id: &str,
    title: &str,
    start: [f32; 2],
    min: [f32; 2],
    cx: &App,
) -> WindowOptions {
    // An X11 window counts the shadow in its size. A Wayland compositor hears the size before the library adds the
    // shadow, and gives it back as the size of the window as it is seen (measured on sway).
    let shadow = if on_wayland() { 0.0 } else { SHADOW };
    let (start, min) = (
        start.map(|side| side + shadow),
        min.map(|side| side + shadow),
    );
    let bounds = Bounds::centered(None, size(px(start[0]), px(start[1])), cx);
    let mut options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(min[0]), px(min[1]))),
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some(app_id.to_owned()),
        ..TitleBar::window_options()
    };
    if let Some(bar) = &mut options.titlebar {
        bar.title = Some(title.to_owned().into());
    }
    options
}

/// The words of the window's buttons, for a screen reader, in the language of the window.
#[derive(Clone)]
pub struct TitleLabels {
    pub minimize: SharedString,
    pub maximize: SharedString,
    pub restore: SharedString,
    pub close: SharedString,
}

/// The name of the program with its mark, and the window's three buttons, always the three of them whatever the desktop
/// shows on its own windows. macOS keeps the system's, and so does an X11 desktop that draws the frame itself.
/// On Linux closing from here does not go through `on_window_should_close`, so `on_close` has to ask what that one asks.
pub fn title_bar(
    name: impl Into<SharedString>,
    labels: TitleLabels,
    window: &Window,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
) -> TitleBar {
    let name: SharedString = name.into();
    let ours = cfg!(windows)
        || (cfg!(target_os = "linux")
            && matches!(window.window_decorations(), Decorations::Client { .. }));
    let maximized = window.is_maximized();
    TitleBar::new()
        .window_controls(false)
        .bg(col(TITLE))
        .border_color(col(TITLE))
        .text_color(col(MUTED))
        .h(u(34.0))
        .child(
            h_flex()
                .gap(u(7.0))
                .pl(u(5.0))
                .child(
                    canvas(
                        |_, _, _| (),
                        |bounds, _, window, _| brand::mark(bounds, window),
                    )
                    .size(u(16.0)),
                )
                .child(
                    div()
                        .text_size(u(T_CAPTION))
                        .text_color(col(MUTED))
                        .child(name),
                ),
        )
        .when(ours, |bar| {
            let (size_icon, size_label) = if maximized {
                (Caption::Restore, labels.restore)
            } else {
                (Caption::Maximize, labels.maximize)
            };
            bar.child(
                h_flex()
                    .h_full()
                    .child(caption_button(
                        "minimize",
                        Caption::Minimize,
                        labels.minimize,
                        |window, _| window.minimize_window(),
                    ))
                    .child(caption_button(
                        "maximize",
                        size_icon,
                        size_label,
                        |window, _| window.zoom_window(),
                    ))
                    .child(caption_button(
                        "close",
                        Caption::Close,
                        labels.close,
                        on_close,
                    )),
            )
        })
}

#[derive(Clone, Copy, PartialEq)]
enum Caption {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// One button of the title bar. Not a stop of the Tab key: the caption buttons of a window never are, the system has
/// keys for them. On Windows the system does the click, from the area declared here.
fn caption_button(
    id: &'static str,
    icon: Caption,
    label: SharedString,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let hover = if icon == Caption::Close {
        0xe81123
    } else {
        0x2a2c2f
    };
    let tip = label.clone();
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .w(u(46.0))
        .h_full()
        .text_color(col(MUTED))
        // Over the bar that drags the window: without this Windows would take a click here for a grab of the bar.
        .occlude()
        .hover(move |s| s.bg(col(hover)).text_color(col(ON_ACCENT)))
        .when(cfg!(windows), |s| {
            s.window_control_area(match icon {
                Caption::Minimize => WindowControlArea::Min,
                Caption::Maximize | Caption::Restore => WindowControlArea::Max,
                Caption::Close => WindowControlArea::Close,
            })
        })
        .when(!cfg!(windows), |s| {
            // Without this the press would also start moving the window.
            s.on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                act(window, cx);
            })
        })
        .child(
            canvas(
                |_, _, _| (),
                move |b, _, window, _| {
                    // Grey, and white under the pointer: the colour the button gives its text.
                    let ink = window.text_style().color;
                    let k = f32::from(window.rem_size()) / REM;
                    let c = b.center();
                    let at = |x: f32, y: f32| c + point(px(x * k), px(y * k));
                    let frame = |a: Point<Pixels>, b: Point<Pixels>| {
                        [a, point(b.x, a.y), b, point(a.x, b.y), a]
                    };
                    match icon {
                        Caption::Minimize => {
                            stroke(window, &[at(-5.0, 0.0), at(5.0, 0.0)], 1.3, ink)
                        }
                        Caption::Maximize => {
                            stroke(window, &frame(at(-5.0, -5.0), at(5.0, 5.0)), 1.3, ink)
                        }
                        Caption::Restore => {
                            stroke(window, &frame(at(-5.0, -3.0), at(3.0, 5.0)), 1.3, ink);
                            stroke(
                                window,
                                &[at(-2.0, -5.0), at(5.0, -5.0), at(5.0, 2.0)],
                                1.3,
                                ink,
                            );
                        }
                        Caption::Close => {
                            stroke(window, &[at(-5.0, -5.0), at(5.0, 5.0)], 1.6, ink);
                            stroke(window, &[at(-5.0, 5.0), at(5.0, -5.0)], 1.6, ink);
                        }
                    }
                },
            )
            .size_full(),
        )
}

/// The outline that shows which control the keyboard has reached. A shadow, so it takes no room and moves nothing.
fn ring() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.0), px(0.0), col(brand::ACCENT_TEXT)).spread_radius(px(2.0))]
}

/// What every hand-made control starts from: a name and a role for a screen reader, a stop of the Tab key, and the
/// ring while the keyboard is on it. Enter and Space click it, as the mouse does.
/// Inside something that scrolls, end the element with `.a11y_disabled(!enabled)`: it is what brings it into view when Tab
/// reaches it, and tells a screen reader when it is off.
pub fn control(
    id: impl Into<ElementId>,
    role: Role,
    name: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let el = div().id(id).role(role).aria_label(name);
    if enabled {
        el.focusable()
            .tab_stop(true)
            .cursor_pointer()
            .focus_visible(|s| s.shadow(ring()))
    } else {
        el.opacity(0.5)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// The one action of the moment.
    Primary,
    Soft,
    /// No background until hovered.
    Ghost,
    /// An action that throws work away: red, so it is not taken for the safe answer.
    Danger,
}

/// What a button shows: its words, with the icon of what it does before them when there is one. `"Cancel"` and
/// `(Glyph::Trash, "Delete")` both make one.
#[derive(Clone)]
pub struct Face {
    glyph: Option<Glyph>,
    pub text: SharedString,
}

impl From<&'static str> for Face {
    fn from(text: &'static str) -> Self {
        Face {
            glyph: None,
            text: text.into(),
        }
    }
}

impl<T: Into<SharedString>> From<(Glyph, T)> for Face {
    fn from((glyph, text): (Glyph, T)) -> Self {
        Face {
            glyph: Some(glyph),
            text: text.into(),
        }
    }
}

impl Face {
    /// A little taller than the letters, so the strokes stay as strong as theirs.
    fn glyph_size(text_size: f32) -> f32 {
        (text_size * 1.15).round()
    }

    fn glyph_gap(text_size: f32) -> f32 {
        (text_size * 0.45).round()
    }

    /// The width the icon adds to that of the words.
    pub fn glyph_width(&self, text_size: f32) -> f32 {
        self.glyph.map_or(0.0, |_| {
            Self::glyph_size(text_size) + Self::glyph_gap(text_size)
        })
    }

    /// The icon takes the colour of the words, and no height of its own: a button is as tall with it as without.
    pub fn draw(self, text_size: f32) -> Div {
        let glyph = self.glyph.map(|g| {
            Icon::new(g)
                .size(u(Self::glyph_size(text_size)))
                .my(u(-2.0))
        });
        h_flex()
            .gap(u(Self::glyph_gap(text_size)))
            .text_size(u(text_size))
            .children(glyph)
            .child(self.text)
    }
}

/// A rounded button. `text_size` lets the main action be bigger. The caller adds `.on_click`, `.tooltip`, `.disabled`.
pub fn pill(
    id: impl Into<ElementId>,
    face: impl Into<Face>,
    kind: Kind,
    text_size: f32,
    cx: &App,
) -> Button {
    let face: Face = face.into();
    let button = Button::new(id)
        .accessibility_label(face.text.clone())
        .rounded(ButtonRounded::Size(px(999.0)))
        .h(u(text_size * 2.2))
        .px(u(text_size * 0.95))
        .child(face.draw(text_size));
    match kind {
        Kind::Primary => button.primary(),
        Kind::Soft => button.secondary(),
        Kind::Danger => button.danger(),
        Kind::Ghost => button.custom(
            ButtonCustomVariant::new(cx)
                .foreground(col(MUTED))
                .hover_foreground(col(TEXT))
                .hover(col(FIELD))
                .active(col(HOVER)),
        ),
    }
}

/// A button for the usual size of text.
pub fn button(id: impl Into<ElementId>, face: impl Into<Face>, kind: Kind, cx: &App) -> Button {
    pill(id, face, kind, T_BODY, cx)
}

/// A plain line of the window's text in the given size and colour.
pub fn text(s: impl Into<SharedString>, text_size: f32, color: u32) -> Div {
    let s: SharedString = s.into();
    div()
        .text_size(u(text_size))
        .text_color(col(color))
        .child(s)
}

pub fn muted(s: impl Into<SharedString>) -> Div {
    text(s, T_CAPTION, MUTED)
}

/// The title of a group of settings.
pub fn section(s: impl Into<SharedString>) -> Div {
    text(s, T_BODY, TEXT)
}

/// A rounded box for one block of the window; `outline` draws its edge.
pub fn card(outline: Option<u32>) -> Div {
    let edge = outline.map_or(col(CARD), col);
    v_flex()
        .w_full()
        .p(u(12.0))
        .rounded(px(12.0))
        .bg(col(CARD))
        .border_1()
        .border_color(edge)
}

/// A round "x" to close or remove something. `label` is what a screen reader says and what the tooltip shows.
pub fn close(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let tip = label.clone();
    control(id, Role::Button, label, true)
        .flex_shrink_0()
        .size(u(28.0))
        .rounded_full()
        .hover(|s| s.bg(col(FIELD)))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .on_click(on_click)
        .child(
            canvas(
                |_, _, _| (),
                |b, _, window, _| {
                    let (c, d) = (b.center(), b.size.width * 0.16);
                    line(window, &[c + point(-d, -d), c + point(d, d)], 1.6, MUTED);
                    line(window, &[c + point(-d, d), c + point(d, -d)], 1.6, MUTED);
                },
            )
            .size_full(),
        )
}

/// A segmented control: one track split in equal parts, the chosen one filled. Each part is a radio button for a
/// screen reader and a stop of the Tab key.
pub fn segmented(
    id: &'static str,
    labels: &[&str],
    selected: usize,
    enabled: bool,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let on_pick = Rc::new(on_pick);
    let parts = labels.iter().enumerate().map(|(n, label)| {
        let on = n == selected;
        let pick = on_pick.clone();
        control((id, n), Role::RadioButton, label.to_string(), enabled)
            .aria_selected(on)
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.0))
            .border_1()
            .border_color(if on {
                col(brand::ACCENT)
            } else {
                col(FIELD).opacity(0.0)
            })
            .text_size(u(T_BODY))
            .text_color(col(if on { brand::ACCENT_TEXT } else { TEXT }))
            .when(on, |s| s.bg(col(brand::ACCENT_DIM)))
            .when(enabled && !on, |s| {
                s.hover(|s| s.bg(col(HOVER)))
                    .on_click(move |_, window, cx| pick(n, window, cx))
            })
            .child(label.to_string())
    });
    h_flex()
        .w_full()
        .h(u(32.0))
        .p(px(2.0))
        .rounded(px(9.0))
        .bg(col(FIELD))
        .items_stretch()
        .children(parts)
}

/// A choice shown as a card: its name and one line on what it makes. `mark` is a short word at the right of the name.
pub fn choice_card(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    selected: bool,
    enabled: bool,
    mark: Option<SharedString>,
) -> Stateful<Div> {
    let (name, detail): (SharedString, SharedString) = (name.into(), detail.into());
    let mut spoken = format!("{name}, {detail}");
    if let Some(m) = &mark {
        spoken.push_str(&format!(", {m}"));
    }
    control(id, Role::RadioButton, spoken, enabled)
        .aria_selected(selected)
        .min_w_0()
        .px(u(12.0))
        .py(u(8.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(col(if selected { brand::ACCENT } else { FIELD }))
        .bg(col(if selected { brand::ACCENT_DIM } else { FIELD }))
        .when(enabled, |s| {
            s.hover(move |s| {
                s.bg(col(if selected {
                    brand::ACCENT_DIM_HOVER
                } else {
                    HOVER
                }))
            })
        })
        .child(
            h_flex()
                .gap(u(8.0))
                .child(
                    text(
                        name,
                        T_BODY,
                        if selected { brand::ACCENT_TEXT } else { TEXT },
                    )
                    .flex_1()
                    .min_w_0()
                    .truncate(),
                )
                .children(mark.map(|m| text(m, T_SMALL, WARN).flex_shrink_0())),
        )
        .child(text(detail, T_SMALL, MUTED).truncate())
}

/// A full-width row that opens and closes part of the window: a triangle, the name and, while it is closed, a grey
/// line saying what is inside.
pub fn disclosure(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    open: bool,
    enabled: bool,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    control(id, Role::Button, label.clone(), enabled)
        .aria_expanded(open)
        .w_full()
        .h(u(34.0))
        .px(u(10.0))
        .flex()
        .items_center()
        .gap(u(10.0))
        .rounded(px(8.0))
        .when(enabled, |s| s.hover(|s| s.bg(col(FIELD))))
        .child(chevron(open))
        .child(text(label, T_BODY, TEXT).flex_shrink_0())
        .when(!open, |s| {
            s.child(muted(detail).flex_1().min_w_0().truncate())
        })
}

/// The small triangle of something that opens: pointing right when closed, down when open.
pub fn chevron(open: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (c, k) = (b.center(), b.size.width / 12.0);
            let at = |x: f32, y: f32| c + point(k * x, k * y);
            if open {
                polygon(window, &[at(-4.5, -2.5), at(4.5, -2.5), at(0.0, 3.0)], TEXT);
            } else {
                polygon(
                    window,
                    &[at(-2.5, -4.5), at(3.0, 0.0), at(-2.5, 4.5)],
                    MUTED,
                );
            }
        },
    )
    .flex_shrink_0()
    .size(u(12.0))
}

/// A tab: plain text with a line under the one that is showing. A tab chooses what the window shows; a button does
/// something. `count` puts a number beside the name.
pub fn tab(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    count: usize,
    text_size: f32,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let spoken = if count > 0 {
        format!("{label} ({count})")
    } else {
        label.to_string()
    };
    control(id, Role::Tab, spoken, true)
        .aria_selected(selected)
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(u(8.0))
        .h(u(text_size * 2.4))
        .px(u(10.0))
        .border_b_2()
        .border_color(if selected {
            col(brand::ACCENT)
        } else {
            col(EDGE).opacity(0.0)
        })
        .text_size(u(text_size))
        .text_color(col(if selected { TEXT } else { MUTED }))
        .when(!selected, |s| {
            s.hover(|s| s.text_color(col(TEXT)).border_color(col(EDGE)))
        })
        .child(label)
        .when(count > 0, |s| {
            s.child(
                div()
                    .px(u(6.0))
                    .min_w(u(22.0))
                    .h(u(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(col(brand::ACCENT_FILL))
                    .text_size(u(T_CAPTION))
                    .text_color(col(ON_ACCENT))
                    .child(count.to_string()),
            )
        })
}

/// A row of tabs with a thin rule under it, across the whole width.
pub fn tab_strip() -> Div {
    h_flex()
        .w_full()
        .gap(u(4.0))
        .border_b_1()
        .border_color(col(LINE))
}

/// Thin progress bar. Without a fraction a short segment slides back and forth, or the whole track lights up when the
/// system asks for less motion.
pub fn bar(id: impl Into<ElementId>, fraction: Option<f32>, color: u32, cx: &App) -> Div {
    let track = div()
        .relative()
        .w_full()
        .h(u(6.0))
        .rounded_full()
        .overflow_hidden()
        .bg(col(LINE));
    match fraction {
        Some(f) => track.child(
            div()
                .h_full()
                .rounded_full()
                .w(relative(f.clamp(0.0, 1.0)))
                .bg(col(color)),
        ),
        None if cx.reduce_motion() => track.child(div().size_full().bg(col(color).opacity(0.45))),
        None => track.child(
            div()
                .absolute()
                .top_0()
                .h_full()
                .w(relative(0.2))
                .rounded_full()
                .bg(col(color))
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(1250)).repeat(),
                    |el, t| {
                        el.left(relative(
                            0.8 * if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 },
                        ))
                    },
                ),
        ),
    }
}

/// A short word on a coloured capsule: the state of a file, a count.
pub fn chip(label: impl Into<SharedString>, color: u32) -> Div {
    text(label, 12.5, color)
        .flex_shrink_0()
        .px(u(9.0))
        .py(u(2.0))
        .rounded_full()
        .bg(col(color).opacity(0.18))
}

/// A field that opens a list to choose from. `options` are the labels, `selected` the one in use.
pub fn combo(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    options: Vec<SharedString>,
    selected: usize,
    enabled: bool,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_pick = Rc::new(on_pick);
    let current = options.get(selected).cloned().unwrap_or_default();
    Button::new(id)
        .accessibility_label(format!("{}: {current}", name.into()))
        .secondary()
        .w_full()
        .h(u(30.0))
        .border_1()
        .border_color(col(EDGE))
        .disabled(!enabled)
        .dropdown_caret(true)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(u(T_BODY))
                .child(current),
        )
        .dropdown_menu(move |menu, _, _| {
            options.iter().enumerate().fold(
                menu.max_h(px(360.0)).scrollable(true),
                |menu, (n, label)| {
                    let pick = on_pick.clone();
                    menu.item(
                        PopupMenuItem::new(label.clone())
                            .checked(n == selected)
                            .on_click(move |_, window, cx| pick(n, window, cx)),
                    )
                },
            )
        })
        .into_any_element()
}

/// For a text that `.truncate()` may cut: `whole`, drawn at `text_size`, shows under the pointer when it did not fit.
pub fn whole_on_hover(
    el: Div,
    id: impl Into<ElementId>,
    whole: impl Into<SharedString>,
    text_size: f32,
) -> Stateful<Div> {
    let whole: SharedString = whole.into();
    let room = Rc::new(Cell::new(px(0.0)));
    let seen = room.clone();
    el.relative()
        .id(id)
        .child(
            canvas(move |b, _, _| seen.set(b.size.width), |_, _, _, _| {})
                .absolute()
                .inset_0(),
        )
        .tooltip(move |window, cx| {
            let line = SharedString::from(whole.replace(['\n', '\r'], " "));
            let run = TextRun {
                len: line.len(),
                font: font(cx.theme().font_family.clone()),
                color: col(TEXT),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let size = u(text_size).to_pixels(window.rem_size());
            let needed = window
                .text_system()
                .shape_line(line, size, &[run], None)
                .width();
            if needed <= room.get() + px(0.5) {
                return cx.new(|_| Empty).into();
            }
            Tooltip::new(whole.clone())
                .max_w(u(512.0))
                .text_size(u(T_BODY))
                .build(window, cx)
        })
}

const DROP_GROUP: &str = "drop-files";

/// Makes the whole of `el` take files dragged from the file manager, wherever they are let go. Works on Windows, macOS,
/// X11 and native Wayland. `drop_cover` shows it, in whatever part of `el` it is put.
pub fn drop_zone(
    el: Stateful<Div>,
    on_files: impl Fn(Vec<PathBuf>, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    el.relative()
        .group(DROP_GROUP)
        .on_drop(move |paths: &ExternalPaths, window, cx| {
            cx.stop_propagation();
            on_files(paths.paths().to_vec(), window, cx);
        })
}

/// Covers the element it is put in (which has to be `relative`) with `label` while files are over the `drop_zone`
/// around it. It goes in last, to be above everything else.
pub fn drop_cover(label: impl Into<SharedString>) -> Div {
    div()
        .invisible()
        .absolute()
        .inset(px(8.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(14.0))
        .border_2()
        .border_color(col(brand::ACCENT))
        .bg(col(brand::ACCENT_DIM).opacity(0.92))
        // GPUI looks at the style for the group only on an element that listens to something itself.
        .drag_over::<ExternalPaths>(|s, _, _, _| s)
        .group_drag_over::<ExternalPaths>(DROP_GROUP, |s| s.visible())
        .child(text(label, T_HEADING, TEXT))
}

/// `drop_zone` with the cover over the whole of `el`. Call it last.
pub fn drop_target(
    el: Stateful<Div>,
    label: impl Into<SharedString>,
    on_files: impl Fn(Vec<PathBuf>, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    drop_zone(el, on_files).child(drop_cover(label))
}

/// The files copied in a file manager. Text on the clipboard is left to the app, which knows how to read paths in it.
pub fn clipboard_files(cx: &App) -> Vec<PathBuf> {
    let Some(item) = cx.read_from_clipboard() else {
        return Vec::new();
    };
    item.entries()
        .iter()
        .filter_map(|e| {
            if let ClipboardEntry::ExternalPaths(p) = e {
                Some(p.paths().to_vec())
            } else {
                None
            }
        })
        .flatten()
        .collect()
}

/// A filled shape through `points`.
pub fn polygon(window: &mut Window, points: &[Point<Pixels>], color: u32) {
    let mut path = PathBuilder::fill();
    path.add_polygon(points, true);
    if let Ok(path) = path.build() {
        window.paint_path(path, col(color));
    }
}

/// A line `width` pixels thick through `points`.
pub fn line(window: &mut Window, points: &[Point<Pixels>], width: f32, color: u32) {
    stroke(window, points, width, col(color));
}

/// The same in a colour already worked out, such as the one of the text around it.
pub fn stroke(window: &mut Window, points: &[Point<Pixels>], width: f32, color: Hsla) {
    let mut path = PathBuilder::stroke(px(width));
    path.add_polygon(points, false);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
