//! I controlli della finestra con le misure di RenameBot: altezze, margini e forme sono quelle di sempre.
//! Colori e barra del titolo vengono da `skin.rs`, comune a Stiva e Pressa; qui sta ciò che RenameBot ha di suo.
//! Le icone sono disegnate con linee e forme, quindi non dipendono dai glifi del font; quelle accanto al testo dei
//! pulsanti vengono da `icons.rs`.

use crate::brand;
use crate::skin::{self, A11yDisabledExt as _, Face, HOVER, ON_ACCENT, line, mix};
pub use crate::skin::{
    BG, CARD, DANGER, FIELD, Ink, LINE, MUTED, PANEL, SUCCESS, TEXT, WARN, col, control, u,
};
use gpui_kit::base::{Popover, SelectableText};
use gpui_kit::component::input::{Copy, Cut, Input, InputState, Paste, Textarea, TextareaState};
use gpui_kit::component::scroll::{ScrollableElement as _, ScrollbarMode};
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, Theme, h_flex, tooltip::Tooltip, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    Action, Anchor, AnyElement, AnyView, App, Bounds, Canvas, ClickEvent, DispatchPhase, Div,
    ElementId, Entity, FocusHandle, Global, HighlightStyle, Hitbox, HitboxBehavior, KeyDownEvent,
    MouseMoveEvent, Pixels, Point, Role, ScrollHandle, SharedString, Stateful, TestSupportExt as _,
    TextRun, Toggled, Window, anchored, canvas, div, fill, font, linear_color_stop,
    linear_gradient, point, px, size,
};
use renamebot::i18n::{Lang, tr};
use renamebot::look::{Accent, Mode};
use std::borrow::Cow;
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

/// Contorno leggero di caselle, campi e menu a tendina: si vedono anche sul fondo delle card.
const EDGE: Ink = Ink::Pair(0x4a4f54, 0xa9aeb3);
/// Il fondo di un campo in cui si scrive: bianco nell'aspetto chiaro, dove il grigio lo farebbe sembrare spento.
const WRITE: Ink = Ink::Pair(0x34383b, 0xffffff);
/// Un testo in evidenza: più netto, non più spesso.
pub const STRONG: Ink = Ink::Pair(0xffffff, 0x000000);

/// Quanto è alta una riga di testo rispetto al suo corpo: dipende dal font del sistema (vedi `fonts`).
const ROW_RATIO: f32 = if cfg!(windows) {
    1.33
} else if cfg!(target_os = "macos") {
    1.193
} else {
    1.149
};

/// Il font a larghezza fissa di maschere e formati, incluso nel programma, il suo corpo e quanto è larga una lettera.
const MONO: &str = "Hack";
const MONO_SIZE: f32 = 13.5;
const MONO_ADVANCE: f32 = MONO_SIZE * 1233.0 / 2048.0;

/// Su Windows e sul Mac il testo è quello del sistema; su Linux, dove il font cambia da un desktop all'altro, è
/// quello incluso, così la finestra ha le stesse misure dappertutto.
pub fn fonts(cx: &mut App) {
    let hack: Cow<'static, [u8]> = include_bytes!("../assets/fonts/Hack-Regular.ttf").into();
    #[cfg(not(target_os = "linux"))]
    let files = vec![hack];
    #[cfg(target_os = "linux")]
    let files = vec![
        hack,
        include_bytes!("../assets/fonts/Ubuntu-Light.ttf").into(),
    ];
    if cx.text_system().add_fonts(files).is_ok() {
        Theme::update(cx, |t| {
            t.mono_font_family = MONO.into();
            if cfg!(target_os = "linux") {
                t.font_family = "Ubuntu".into();
            }
        });
    }
}

/// I colori comuni, più i pochi che RenameBot ha diversi. `zoom` 1.0 è il 100%.
pub fn apply(mode: Mode, accent: Accent, zoom: f32, cx: &mut App) {
    skin::apply(mode, accent, zoom, cx);
    Theme::update(cx, |t| {
        t.input = col(EDGE);
        t.selection = col(brand::ACCENT_DIM);
        t.caret = col(brand::ACCENT_TEXT);
        // Il campo che ha il fuoco cambia solo il colore del contorno.
        t.focus_ring = false;
    });
    // Le barre di scorrimento compaiono solo con il puntatore sopra l'elenco.
    Theme::set_scrollbar_mode(ScrollbarMode::Hover, cx);
}

/// L'altezza di una riga di testo di corpo `size`, in pixel interi.
pub fn row_height(size: f32) -> f32 {
    (size * ROW_RATIO).round()
}

/// Quanto è largo un testo, a zoom 100%: serve dove una misura dipende dalle parole.
pub fn text_width(text: &str, size: f32, window: &Window, cx: &App) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: font(cx.theme().font_family.clone()),
        color: col(TEXT),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(text.to_owned().into(), px(size), &[run], None);
    f32::from(line.width())
}

/// Lo stesso per un testo a larghezza fissa.
pub fn code_width(text: &str) -> f32 {
    text.chars().count() as f32 * MONO_ADVANCE
}

/// Un testo in una riga alta come vuole il suo corpo.
pub fn text(s: impl Into<SharedString>, size: f32, color: Ink) -> Div {
    let s: SharedString = s.into();
    sized(size, color).child(s)
}

fn sized(size: f32, color: Ink) -> Div {
    div()
        .text_size(u(size))
        .line_height(u(row_height(size)))
        .text_color(col(color))
}

pub fn muted(s: impl Into<SharedString>) -> Div {
    text(s, 13.0, MUTED)
}

/// Un pezzo di formato, a larghezza fissa.
pub fn code(s: impl Into<SharedString>) -> Div {
    text(s, MONO_SIZE, brand::ACCENT_TEXT)
        .font_family(MONO)
        .whitespace_nowrap()
}

/// Titolo di una card.
pub fn heading(s: impl Into<SharedString>) -> Div {
    text(s, 15.5, TEXT)
}

/// Un testo che si può selezionare col mouse e copiare: nomi di file e messaggi. `marks` ne colora delle parti.
pub fn copyable(
    id: impl Into<ElementId>,
    s: impl Into<SharedString>,
    size: f32,
    color: Ink,
    marks: Vec<(Range<usize>, Ink)>,
) -> Div {
    let marks = marks
        .into_iter()
        .map(|(r, c)| (r, HighlightStyle::from(col(c))));
    sized(size, color).child(
        SelectableText::new(id, s)
            .highlights(marks)
            .in_paint_order(),
    )
}

/// Spazio verticale di `h` pixel.
pub fn space(h: f32) -> Div {
    div().flex_shrink_0().h(u(h))
}

/// Una riga di controlli, alta almeno quanto un campo.
pub fn row(gap: f32) -> Div {
    h_flex().w_full().min_h(u(30.0)).gap(u(gap)).items_center()
}

/// Una linea sottile da un lato all'altro, con un po' d'aria sopra e sotto.
pub fn separator() -> Div {
    div()
        .flex_shrink_0()
        .w_full()
        .h(u(6.0))
        .flex()
        .items_center()
        .child(div().w_full().h(px(1.0)).bg(col(LINE)))
}

/// Il riquadro del suggerimento, che va a capo oltre 500 pixel.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |window, cx| {
        Tooltip::new(text.clone())
            .p(u(6.0))
            .max_w(u(512.0))
            .rounded(px(10.0))
            .text_size(u(14.5))
            .line_height(u(row_height(14.5)))
            .build(window, cx)
    }
}

/// Chiude un controllo da premere: il gesto e il suggerimento se è attivo, spento per i lettori di schermo se non lo è.
/// L'elenco in cui sta scorre fino a lui quando il fuoco ci arriva con la tastiera. `test_support` fa effetto solo nei
/// test, che trovano il controllo per nome.
pub fn press(
    el: Stateful<Div>,
    enabled: bool,
    hint: Option<SharedString>,
    on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let el = if enabled {
        el.on_click(on_press)
            .when_some(hint, |el, hint| el.tooltip(tip(hint)))
    } else {
        el
    };
    el.test_support().a11y_disabled(!enabled).into_any_element()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// L'unica azione del momento.
    Primary,
    Soft,
    /// Senza sfondo finché il puntatore non ci passa sopra.
    Ghost,
    /// Una scelta attiva.
    Selected,
}

/// Pulsante arrotondato. `size` è la dimensione del testo, così l'azione principale può essere più grande.
pub fn pill(
    id: impl Into<ElementId>,
    face: impl Into<Face>,
    kind: Kind,
    size: f32,
    enabled: bool,
) -> Stateful<Div> {
    let face: Face = face.into();
    let (ink, bg, hover) = match kind {
        Kind::Primary => (
            ON_ACCENT,
            col(brand::ACCENT_FILL),
            col(brand::ACCENT_FILL_HOVER),
        ),
        Kind::Soft => (TEXT, col(FIELD), col(HOVER)),
        Kind::Ghost => (MUTED, col(FIELD).opacity(0.0), col(FIELD)),
        Kind::Selected => (
            brand::ACCENT_TEXT,
            col(brand::ACCENT_DIM),
            col(brand::ACCENT_DIM_HOVER),
        ),
    };
    let edge = if kind == Kind::Selected {
        col(brand::ACCENT)
    } else {
        col(FIELD).opacity(0.0)
    };
    control(id, Role::Button, face.text.clone(), enabled)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .h(u(row_height(size) + size))
        .px(u(size * 0.95 - 1.0))
        .rounded_full()
        .border_1()
        .border_color(edge)
        .bg(bg)
        .text_size(u(size))
        .line_height(u(row_height(size)))
        .text_color(col(ink))
        .whitespace_nowrap()
        .when(enabled, |s| {
            s.hover(move |s| {
                let s = s.bg(hover);
                if kind == Kind::Ghost {
                    s.text_color(col(TEXT))
                } else {
                    s
                }
            })
            .active(move |s| s.bg(hover.opacity(0.85)))
        })
        // Un pulsante spento quasi si confonde col fondo: si vede che c'è, non che si può premere.
        .when(!enabled, |s| s.opacity(0.235))
        .child(face.draw(size))
}

/// Pulsante per il testo di dimensione normale.
pub fn button(
    id: impl Into<ElementId>,
    face: impl Into<Face>,
    kind: Kind,
    enabled: bool,
) -> Stateful<Div> {
    pill(id, face, kind, 14.0, enabled)
}

/// Quanto è largo un pulsante con quel testo, e l'icona se c'è.
pub fn pill_width(face: impl Into<Face>, size: f32, window: &Window, cx: &App) -> f32 {
    let face: Face = face.into();
    text_width(&face.text, size, window, cx) + face.glyph_width(size) + size * 0.95 * 2.0
}

/// Una scheda: testo senza capsula, sottolineato d'accento quando è quella aperta, così non si confonde con i
/// pulsanti. Per i lettori di schermo è una scheda, selezionata o no.
pub fn tab(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    control(id, Role::Tab, label.clone(), true)
        .aria_selected(selected)
        .relative()
        .flex_shrink_0()
        .px(u(10.0))
        .py(u(8.0))
        .rounded(px(8.0))
        .text_size(u(15.0))
        .line_height(u(row_height(15.0)))
        .text_color(col(if selected { TEXT } else { MUTED }))
        .when(!selected, |s| s.hover(|s| s.text_color(col(TEXT))))
        .child(label)
        .when(selected, |s| {
            s.child(
                div()
                    .absolute()
                    .left(u(10.0))
                    .right(u(10.0))
                    .bottom(u(0.5))
                    .h(u(2.5))
                    .rounded_full()
                    .bg(col(brand::ACCENT)),
            )
        })
}

/// Scelte che si escludono a vicenda (Sposta o Copia) in un solo controllo: una capsula con dentro, accesa,
/// quella scelta. Ogni parte si legge come opzione.
pub fn segmented(
    id: &'static str,
    options: &[&'static str],
    selected: usize,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let size = 14.0;
    let on_pick = Rc::new(on_pick);
    h_flex()
        .flex_shrink_0()
        .h(u(row_height(size) + size))
        .rounded_full()
        .bg(col(FIELD))
        .border_1()
        .border_color(col(LINE))
        .children(options.iter().enumerate().map(|(i, label)| {
            let on = i == selected;
            let pick = on_pick.clone();
            // La parte accesa sta due pixel dentro la capsula; uno lo prende il contorno.
            let part = control((id, i), Role::RadioButton, *label, true)
                .aria_selected(on)
                .h(u(row_height(size) + size - 4.0))
                .mx(u(1.0))
                .px(u(size * 0.95 - 3.0))
                .flex()
                .items_center()
                .rounded_full()
                .border_1()
                .border_color(if on {
                    col(brand::ACCENT)
                } else {
                    col(FIELD).opacity(0.0)
                })
                .text_size(u(size))
                .line_height(u(row_height(size)))
                .text_color(col(if on { brand::ACCENT_TEXT } else { TEXT }))
                .when(on, |s| s.bg(col(brand::ACCENT_DIM)))
                .when(!on, |s| s.hover(|s| s.bg(col(HOVER))))
                .child(*label);
            press(part, true, None, move |_, window, cx| {
                if !on {
                    pick(i, window, cx);
                }
            })
        }))
}

/// Una casella da spuntare con la sua scritta, o senza se `label` è vuota.
pub fn checkbox(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    label: impl Into<SharedString>,
    ink: Ink,
    checked: bool,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let tick = canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            if checked {
                let k = b.size.width / 14.0;
                let at = |x: f32, y: f32| b.origin + point(k * x, k * y);
                line(
                    window,
                    &[at(3.0, 7.0), at(7.0, 11.0), at(11.0, 3.0)],
                    1.0,
                    TEXT,
                );
            }
        },
    );
    control(id, Role::CheckBox, name, true)
        .aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        })
        .group("checkbox")
        .flex()
        .flex_shrink_0()
        .items_center()
        .min_h(u(30.0))
        .gap(u(4.0))
        .rounded(px(4.0))
        .child(
            div()
                .relative()
                .flex_shrink_0()
                .size(u(14.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(col(EDGE))
                .bg(col(FIELD))
                .group_hover("checkbox", |s| s.bg(col(HOVER)).border_color(col(MUTED)))
                .child(tick.absolute().top(px(-1.0)).left(px(-1.0)).size(u(14.0))),
        )
        .when(!label.is_empty(), |s| s.child(text(label, 14.5, ink)))
}

/// Un riquadro arrotondato per un blocco della finestra; `edge` è il suo contorno.
pub fn card(edge: Ink) -> Div {
    v_flex()
        .w_full()
        .p(u(14.0))
        .rounded(px(12.0))
        .bg(col(CARD))
        .border_1()
        .border_color(col(edge))
}

/// Il riquadro che sta sopra la finestra: opzioni, correzione dei dati, conferma.
pub fn floating(width: f32) -> Div {
    v_flex()
        .w(u(width + 38.0))
        .p(u(18.0))
        .rounded(px(14.0))
        .bg(col(CARD))
        .border_1()
        .border_color(col(LINE))
}

/// Il fondo di un'etichetta colorata: il suo colore diluito nel fondo della finestra.
fn wash(color: Ink) -> Ink {
    let (ground, part) = if skin::is_dark() {
        (BG, 0.18)
    } else {
        (CARD, 0.14)
    };
    Ink::Hex(mix(ground.hex(), color.hex(), part))
}

/// Una breve etichetta su una capsula colorata: lo stato di un file, un conteggio.
pub fn chip(label: impl Into<SharedString>, color: Ink) -> Div {
    text(label, 12.5, color)
        .flex_shrink_0()
        .px(u(9.0))
        .py(u(3.0))
        .rounded_full()
        .bg(col(wash(color)))
        .whitespace_nowrap()
}

/// Un'etichetta che si può premere per filtrare; `on` la mostra accesa.
pub fn chip_toggle(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    color: Ink,
    on: bool,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    // Accesa è piena, col testo del colore del fondo: si distingue dal passaggio del puntatore, che dà solo il contorno.
    let (bg, ink) = if on {
        (color, BG)
    } else {
        (wash(color), color)
    };
    control(id, Role::Button, label.clone(), true)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .flex_shrink_0()
        .px(u(8.0))
        .py(u(2.0))
        .rounded_full()
        .border_1()
        .border_color(col(bg))
        .bg(col(bg))
        .when(!on, |s| s.hover(move |s| s.border_color(col(color))))
        .text_size(u(12.5))
        .line_height(u(row_height(12.5)))
        .text_color(col(ink))
        .whitespace_nowrap()
        .child(label)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Pencil,
    Remove,
    ArrowRight,
    /// La freccia dei menu a tendina.
    Down,
    /// La freccia di una sezione chiusa.
    Right,
}

/// Tratto delle icone dell'app: a 1x regge accanto al testo da 14 px anche in grigio, 1,25 sparisce.
const ICON_STROKE: f32 = 1.5;

/// Un'icona larga `size`, spezzate su una griglia 16×16 con le estremità libere tonde.
pub fn icon(icon: Icon, size: f32, color: Ink) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| draw_icon(b, window, icon, color),
    )
    .flex_shrink_0()
    .size(u(size))
}

fn draw_icon(b: Bounds<Pixels>, window: &mut Window, icon: Icon, color: Ink) {
    let k = b.size.width / 16.0;
    let at = |&(x, y): &(f32, f32)| b.origin + point(k * x, k * y);
    // Matita a 45°, punta in basso a sinistra, con la ghiera vicino al cappuccio.
    const BODY: &[(f32, f32)] = &[
        (2.5, 13.5),
        (5.96, 12.72),
        (13.74, 4.94),
        (11.06, 2.26),
        (3.28, 10.04),
        (2.5, 13.5),
        (5.96, 12.72),
    ];
    type Lines = &'static [&'static [(f32, f32)]];
    let (open, closed): (Lines, Lines) = match icon {
        Icon::Pencil => (&[&[(9.36, 3.96), (12.04, 6.64)]], &[BODY]),
        Icon::Remove => (
            &[&[(4.0, 4.0), (12.0, 12.0)], &[(12.0, 4.0), (4.0, 12.0)]],
            &[],
        ),
        Icon::ArrowRight => (
            &[
                &[(3.0, 8.0), (13.0, 8.0)],
                &[(9.0, 4.0), (13.0, 8.0), (9.0, 12.0)],
            ],
            &[],
        ),
        Icon::Down => (&[&[(4.0, 6.0), (8.0, 10.0), (12.0, 6.0)]], &[]),
        Icon::Right => (&[&[(6.0, 4.0), (10.0, 8.0), (6.0, 12.0)]], &[]),
    };
    for pts in closed {
        line(
            window,
            &pts.iter().map(at).collect::<Vec<_>>(),
            ICON_STROKE,
            color,
        );
    }
    for pts in open {
        line(
            window,
            &pts.iter().map(at).collect::<Vec<_>>(),
            ICON_STROKE,
            color,
        );
        for end in [&pts[0], &pts[pts.len() - 1]] {
            dot(window, at(end), ICON_STROKE / 2.0, color);
        }
    }
}

fn dot(window: &mut Window, c: Point<Pixels>, r: f32, color: Ink) {
    let b = Bounds::new(c - point(px(r), px(r)), size(px(r * 2.0), px(r * 2.0)));
    window.paint_quad(fill(b, col(color)).corner_radii(px(r)));
}

/// Pulsante tondo con un'icona; `on` la colora d'accento (per esempio: dati corretti a mano).
/// `label` dice cosa fa: lo legge il lettore di schermo e compare come suggerimento.
pub fn icon_button(
    id: impl Into<ElementId>,
    which: Icon,
    on: bool,
    size: f32,
    label: impl Into<SharedString>,
    on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let over = |shown: bool, color: Ink| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .when(!shown, |s| s.invisible())
            .group_hover(
                "icon",
                move |s| if shown { s.invisible() } else { s.visible() },
            )
            .child(icon(which, 16.0, color))
    };
    let el = control(id, Role::Button, label.clone(), true)
        .group("icon")
        .relative()
        .flex_shrink_0()
        .size(u(size))
        .rounded_full()
        .map(|s| {
            if on {
                s.bg(col(brand::ACCENT_DIM)).child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(which, 16.0, brand::ACCENT_TEXT)),
                )
            } else {
                s.hover(|s| s.bg(col(FIELD)))
                    .child(over(true, MUTED))
                    .child(over(false, TEXT))
            }
        });
    press(el, true, Some(label), on_press)
}

/// Una "x" tonda per chiudere o togliere qualcosa. `label` è ciò che fa.
pub fn close(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    icon_button(id, Icon::Remove, false, 26.0, label, on_press)
}

/// Bobina in contorno, per l'elenco vuoto; si accende quando ci passa sopra un file trascinato.
pub fn empty_icon(hot: bool) -> impl IntoElement {
    let ink = if hot { brand::ACCENT_TEXT } else { LINE };
    let ring = move |r: f32, w: f32| {
        div()
            .absolute()
            .size(u(r * 2.0 + w))
            .rounded_full()
            .border(px(w))
            .border_color(col(ink))
    };
    let at = move |x: f32, y: f32, r: f32, w: f32| {
        ring(r, w)
            .left(u(42.0 + x - r - w / 2.0))
            .top(u(42.0 + y - r - w / 2.0))
    };
    div()
        .relative()
        .size(u(84.0))
        .child(at(0.0, 0.0, 34.0, 2.5))
        .children((0..6).map(move |k| {
            let a = std::f32::consts::TAU * k as f32 / 6.0 - std::f32::consts::FRAC_PI_2;
            at(a.cos() * 20.0, a.sin() * 20.0, 7.5, 2.0)
        }))
        .child(
            div()
                .absolute()
                .left(u(38.5))
                .top(u(38.5))
                .size(u(7.0))
                .rounded_full()
                .bg(col(ink)),
        )
}

/// La testata di una sezione pieghevole: la freccia punta a destra da chiusa e in basso da aperta.
pub fn section(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    size: f32,
    ink: Ink,
    open: bool,
    on_press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let arrow = if open { Icon::Down } else { Icon::Right };
    let el = control(id, Role::Button, label.clone(), true)
        .aria_expanded(open)
        .w_full()
        .h(u(30.0))
        .flex()
        .items_center()
        .rounded(px(8.0))
        .text_size(u(size))
        .line_height(u(row_height(size)))
        .text_color(col(ink))
        .hover(|s| s.text_color(col(STRONG)))
        .child(
            div()
                .w(u(18.0))
                .flex_shrink_0()
                .flex()
                .justify_center()
                .child(icon(arrow, 14.0, TEXT)),
        )
        .child(div().flex_1().min_w_0().truncate().child(label));
    press(el, true, None, on_press)
}

/// Il contenuto di una sezione aperta: rientrato, con una linea a sinistra che ne segna l'altezza.
pub fn section_body() -> Div {
    v_flex().relative().w_full().pl(u(18.0)).gap(u(6.0)).child(
        div()
            .absolute()
            .left(u(9.0))
            .top_0()
            .bottom(u(2.0))
            .w(px(1.0))
            .bg(col(LINE)),
    )
}

/// Il menu del tasto destro di un campo, quando è aperto: dove, e se il campo è nascosto.
#[derive(Default)]
struct FieldMenu(Option<(Point<Pixels>, bool)>);

impl Global for FieldMenu {}

/// È aperto il menu del tasto destro di un campo.
pub fn field_menu_open(cx: &App) -> bool {
    cx.try_global::<FieldMenu>().is_some_and(|m| m.0.is_some())
}

/// Taglia, copia e incolla nella lingua dell'interfaccia, se qualcuno ha premuto il tasto destro su un campo. In un
/// campo nascosto (chiavi e password) resta solo Incolla: il segreto non si copia. Va messo sopra tutto il resto: il
/// clic fuori dal menu chiude solo lui.
pub fn field_menu(l: Lang, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let (at, hidden) = cx.try_global::<FieldMenu>()?.0?;
    let mut items: Vec<(&'static str, &'static str, Box<dyn Action>)> = Vec::new();
    if !hidden {
        items.push(("edit_cut", "X", Box::new(Cut)));
        items.push(("edit_copy", "C", Box::new(Copy)));
    }
    items.push(("edit_paste", "V", Box::new(Paste)));
    let count = items.len();
    let rows = window
        .use_keyed_state(("field-menu-rows", count), cx, |_, cx| {
            focus_rows(count, cx)
        })
        .read(cx)
        .clone();
    let command = if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl+"
    };
    let menu = Popover::new("field-menu")
        .open(true)
        .track_focus(&rows[0])
        .on_open_change(|open, window, cx| {
            if !*open {
                cx.set_global(FieldMenu(None));
                window.refresh();
            }
        })
        .trigger_with(|_, _, _| div().into_any_element())
        .content(move |_, _, cx| {
            let popover = cx.entity().downgrade();
            let list: Vec<AnyElement> = items
                .into_iter()
                .zip(&rows)
                .map(|((label, key, action), row)| {
                    let popover = popover.clone();
                    let el = div()
                        .id(label)
                        .track_focus(row)
                        .role(Role::MenuItem)
                        .aria_label(tr(l, label))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(u(8.0))
                        .h(u(30.0))
                        .px(u(2.0))
                        .rounded(px(9.0))
                        .hover(|s| s.bg(col(HOVER)))
                        .focus_visible(|s| s.bg(col(HOVER)))
                        .child(text(tr(l, label), 14.5, TEXT))
                        .child(text(format!("{command}{key}"), 14.5, MUTED));
                    // Il campo riprende il fuoco prima del comando, che agisce su chi ce l'ha.
                    press(el, true, None, move |_, window, cx| {
                        popover.update(cx, |p, cx| p.dismiss(window, cx)).ok();
                        window.dispatch_action(action.boxed_clone(), cx);
                    })
                })
                .collect();
            popup_box().child(
                v_flex()
                    .id("commands")
                    .role(Role::Menu)
                    .on_key_down(walk(rows, |_| ()))
                    .gap(u(6.0))
                    .children(list),
            )
        });
    Some(
        div()
            .absolute()
            .inset_0()
            .occlude()
            .child(anchored().position(at).child(menu))
            .into_any_element(),
    )
}

/// Il fuoco delle voci di un menu.
fn focus_rows(count: usize, cx: &mut App) -> Vec<FocusHandle> {
    (0..count)
        .map(|_| cx.focus_handle().tab_stop(true))
        .collect()
}

/// Le frecce, Inizio e Fine passano da una voce all'altra di un menu; `on_move` riceve quella su cui si arriva.
fn walk(
    rows: Vec<FocusHandle>,
    on_move: impl Fn(usize) + 'static,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |e, window, cx| {
        let now = rows.iter().position(|r| r.is_focused(window));
        let last = rows.len().saturating_sub(1);
        let next = match (e.keystroke.key.as_str(), now) {
            ("down", Some(n)) => (n + 1).min(last),
            ("up", Some(n)) => n.saturating_sub(1),
            ("home", _) | ("down", None) => 0,
            ("end", _) | ("up", None) => last,
            _ => return,
        };
        if let Some(row) = rows.get(next) {
            row.focus(window, cx);
            on_move(next);
        }
        cx.stop_propagation();
    }
}

/// Il riquadro di un menu aperto.
fn popup_box() -> Div {
    div()
        .p(u(6.0))
        .rounded(px(10.0))
        .bg(col(PANEL))
        .border_1()
        .border_color(col(LINE))
        .shadow_lg()
}

/// Un campo di testo di una riga. `name` è la sua etichetta, per i lettori di schermo; `hidden` se è un segreto.
pub fn field(state: &Entity<InputState>, name: impl Into<SharedString>, hidden: bool) -> Input {
    let input = Input::new(state)
        .aria_label(name)
        .context_menu(move |menu, window, cx| {
            open_field_menu(hidden, window, cx);
            menu
        })
        .px(u(11.0))
        .py(px(0.0))
        .rounded(px(9.0))
        .bg(col(WRITE))
        .text_size(u(14.5))
        .line_height(u(row_height(14.5)))
        .flex_shrink_0();
    Styled::h(input, u(30.0))
}

/// Al posto del menu della libreria, che su ogni sistema è diverso, si apre `field_menu`.
fn open_field_menu(hidden: bool, window: &mut Window, cx: &mut App) {
    cx.set_global(FieldMenu(Some((window.mouse_position(), hidden))));
    window.refresh();
}

/// Lo stesso campo con i caratteri a larghezza fissa, per le maschere.
pub fn mono_field(field: Input) -> Input {
    field
        .font_family(MONO)
        .text_size(u(MONO_SIZE))
        .line_height(u(16.0))
}

/// Un campo di più righe a larghezza fissa, per i formati: largo `width`, alto quanto serve ma almeno due righe.
pub fn mono_area(
    state: &Entity<TextareaState>,
    name: impl Into<SharedString>,
    width: f32,
    cx: &App,
) -> Textarea {
    let letters = ((width - 24.0) / MONO_ADVANCE) as usize;
    let rows = wrapped_rows(&state.read(cx).value(), letters).max(2);
    Textarea::new(state)
        .small()
        .aria_label(name)
        .context_menu(|menu, window, cx| {
            open_field_menu(false, window, cx);
            menu
        })
        .h(u(rows as f32 * 16.0 + 12.0))
        .w(u(width))
        .px(u(3.0))
        .py(u(3.0))
        .rounded(px(9.0))
        .bg(col(WRITE))
        .font_family(MONO)
        .text_size(u(13.5))
        .line_height(u(16.0))
}

/// Quante righe occupa un testo che va a capo agli spazi, con `width` lettere per riga; una parola più lunga di una riga
/// si spezza.
fn wrapped_rows(text: &str, width: usize) -> usize {
    text.split('\n')
        .map(|line| {
            let (mut rows, mut start, mut space) = (1, 0, None);
            for (i, c) in line.chars().enumerate() {
                if i - start >= width.max(1) {
                    start = space.take().unwrap_or(i - 1) + 1;
                    rows += 1;
                }
                if c == ' ' {
                    space = Some(i);
                }
            }
            rows
        })
        .sum()
}

/// Ciò che dice che un elenco continua oltre il bordo: un velo in alto e in basso e, con il puntatore sopra, il filo
/// della barra di scorrimento. Va steso sopra l'elenco; `bg` è il colore su cui sta. Si disegna dopo di lui, quando si
/// sa fin dove è scorso.
pub fn edges(scroll: &ScrollHandle, bg: Ink) -> Canvas<Hitbox> {
    let scroll = scroll.clone();
    canvas(
        |b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal),
        move |b, hitbox, window, _| {
            let unit = window.rem_size() / 16.0;
            let (high, rest) = (b.size.height, scroll.max_offset().y);
            let up = -scroll.offset().y;
            let veil = unit * 20.0;
            for (hidden, angle, y) in [(up, 180.0, b.top()), (rest - up, 0.0, b.bottom() - veil)] {
                let strength = (hidden / veil).clamp(0.0, 1.0) * 0.5;
                if strength > 0.0 {
                    let place = Bounds::new(point(b.left(), y), size(b.size.width, veil));
                    let shade = linear_gradient(
                        angle,
                        linear_color_stop(col(bg).opacity(strength), 0.0),
                        linear_color_stop(col(bg).opacity(0.0), 1.0),
                    );
                    window.paint_quad(fill(place, shade));
                }
            }
            let hovered = hitbox.is_hovered(window);
            if hovered && rest > px(0.0) {
                let (wide, whole) = (unit * 2.0, high + rest);
                let thread = |top: Pixels, height: Pixels| {
                    Bounds::new(point(b.right() - wide, b.top() + top), size(wide, height))
                };
                window.paint_quad(fill(thread(px(0.0), high), col(LINE).opacity(0.25)));
                window.paint_quad(fill(
                    thread(high * (up / whole), high * (high / whole)),
                    col(TEXT).opacity(0.6),
                ));
            }
            let view = window.current_view();
            window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && hitbox.is_hovered(window) != hovered {
                    cx.notify(view);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}

/// Una voce di un menu a tendina.
pub enum Entry {
    /// Una scelta: testo, se è quella in uso, e il testo intero quando qui è accorciato.
    Choice {
        label: SharedString,
        selected: bool,
        hint: Option<SharedString>,
    },
    Separator,
    Caption(SharedString),
}

impl Entry {
    pub fn choice(label: impl Into<SharedString>, selected: bool) -> Self {
        Entry::Choice {
            label: label.into(),
            selected,
            hint: None,
        }
    }

    fn height(&self) -> f32 {
        match self {
            Entry::Choice { .. } => 30.0,
            Entry::Separator => 6.0,
            Entry::Caption(_) => row_height(12.0),
        }
    }
}

/// Il fuoco e lo scorrimento delle voci di un menu a tendina, che durano finché il menu è in vista.
struct ComboState {
    rows: Vec<FocusHandle>,
    scroll: ScrollHandle,
    trigger: Rc<Cell<Bounds<Pixels>>>,
}

/// Un menu a tendina: il campo mostra `current`, l'elenco si apre sotto (o sopra, se sotto non ci sta) largo almeno
/// quanto il campo. `name` è la sua etichetta; `on_pick` riceve l'indice della voce fra le sole scelte.
/// Con le frecce si passa da una voce all'altra, Invio sceglie, Esc chiude.
#[allow(clippy::too_many_arguments)]
pub fn combo(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    current: impl Into<SharedString>,
    entries: Vec<Entry>,
    zoom: f32,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Popover {
    const LIST: f32 = 200.0;
    let id: ElementId = id.into();
    let (name, current): (SharedString, SharedString) = (name.into(), current.into());
    // Dove sta ogni scelta nell'elenco, che ha anche linee e titoletti.
    let places: Vec<usize> = (0..entries.len())
        .filter(|&i| matches!(entries[i], Entry::Choice { .. }))
        .collect();
    let choices = places.len();
    let selected = entries
        .iter()
        .filter_map(|e| match e {
            Entry::Choice { selected, .. } => Some(*selected),
            _ => None,
        })
        .position(|s| s);
    let state = window.use_keyed_state(
        ElementId::NamedInteger(format!("{id}-rows").into(), choices as u64),
        cx,
        |_, cx| ComboState {
            rows: focus_rows(choices, cx),
            scroll: ScrollHandle::new(),
            trigger: Rc::default(),
        },
    );
    let (rows, scroll, trigger) = {
        let s = state.read(cx);
        (s.rows.clone(), s.scroll.clone(), s.trigger.clone())
    };
    let gaps = entries.len().saturating_sub(1) as f32 * 6.0;
    let height = (entries.iter().map(Entry::height).sum::<f32>() + gaps).min(LIST) + 14.0;
    let spot = trigger.get();
    let below = f32::from(window.viewport_size().height - spot.bottom()) / zoom;
    let above = f32::from(spot.top()) / zoom;
    let up = below < height + 8.0 && above > below;
    let min_width = spot.size.width;
    let on_pick = Rc::new(on_pick);

    let first = selected.unwrap_or(0);
    let place = places.get(first).copied();
    let popover = Popover::new(id)
        .anchor(if up {
            Anchor::BottomLeft
        } else {
            Anchor::TopLeft
        })
        .offset(px(1.0));
    let popover = match rows.get(first) {
        Some(handle) => popover.track_focus(handle),
        None => popover,
    };
    popover
        .on_open_change({
            let scroll = scroll.clone();
            move |open, _, _| {
                if *open && let Some(place) = place {
                    scroll.scroll_to_item(place);
                }
            }
        })
        .trigger_with(move |open, _, _| {
            control("field", Role::ComboBox, format!("{name}: {current}"), true)
                .aria_expanded(open)
                .relative()
                .w_full()
                .h(u(30.0))
                .px(u(11.0))
                .flex()
                .items_center()
                .gap(u(8.0))
                .rounded(px(9.0))
                .border_1()
                .border_color(col(if open { MUTED } else { EDGE }))
                .bg(col(FIELD))
                .when(!open, |s| {
                    s.hover(|s| s.bg(col(HOVER)).border_color(col(MUTED)))
                })
                .child(text(current, 14.5, TEXT).flex_1().min_w_0().truncate())
                .child(icon(Icon::Down, 14.0, TEXT))
                .child(
                    canvas(move |b, _, _| trigger.set(b), |_, _, _, _| {})
                        .absolute()
                        .top(px(-1.0))
                        .left(px(-1.0))
                        .right(px(-1.0))
                        .bottom(px(-1.0)),
                )
                .test_support()
                .a11y_disabled(false)
                .into_any_element()
        })
        .content(move |_, _, cx| {
            let popover = cx.entity().downgrade();
            let mut index = 0;
            let mut list: Vec<AnyElement> = Vec::new();
            for entry in entries {
                match entry {
                    Entry::Separator => list.push(separator().into_any_element()),
                    Entry::Caption(s) => {
                        list.push(text(s, 12.0, MUTED).flex_shrink_0().into_any_element());
                    }
                    Entry::Choice {
                        label,
                        selected,
                        hint,
                    } => {
                        let n = index;
                        index += 1;
                        let (pick, popover) = (on_pick.clone(), popover.clone());
                        let el = div()
                            .id(("choice", n))
                            .track_focus(&rows[n])
                            .role(Role::ListBoxOption)
                            .aria_label(label.clone())
                            .aria_selected(selected)
                            .cursor_pointer()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .h(u(30.0))
                            .px(u(11.0))
                            .rounded(px(9.0))
                            .border_1()
                            .border_color(if selected {
                                col(EDGE)
                            } else {
                                col(EDGE).opacity(0.0)
                            })
                            .when(selected, |s| s.bg(col(brand::ACCENT_DIM)))
                            .when(!selected, |s| {
                                s.hover(|s| s.bg(col(HOVER)).border_color(col(MUTED)))
                            })
                            .focus_visible(|s| s.border_color(col(brand::ACCENT_TEXT)))
                            .child(
                                text(
                                    label,
                                    14.5,
                                    if selected { brand::ACCENT_TEXT } else { TEXT },
                                )
                                .whitespace_nowrap(),
                            );
                        list.push(press(el, true, hint, move |_, window, cx| {
                            popover.update(cx, |p, cx| p.dismiss(window, cx)).ok();
                            pick(n, window, cx);
                        }));
                    }
                }
            }
            let keys = {
                let scroll = scroll.clone();
                walk(rows, move |n| scroll.scroll_to_item(places[n]))
            };
            popup_box().min_w(min_width).child(
                div()
                    .relative()
                    .child(
                        v_flex()
                            .id("choices")
                            .role(Role::ListBox)
                            .on_key_down(keys)
                            .gap(u(6.0))
                            .max_h(u(LIST))
                            .overflow_y_scroll()
                            .track_scroll(&scroll)
                            .children(list),
                    )
                    .child(edges(&scroll, PANEL))
                    .vertical_scrollbar(&scroll),
            )
        })
}

/// Accorcia al centro un testo troppo lungo, così restano l'inizio e la fine.
pub fn elide_middle(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max || max < 5 {
        return s.to_string();
    }
    let keep = max - 1;
    let head = keep / 2;
    let tail = keep - head;
    let start: String = chars[..head].iter().collect();
    let end: String = chars[chars.len() - tail..].iter().collect();
    format!("{start}…{end}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accorcia_al_centro() {
        assert_eq!(elide_middle("breve", 10), "breve");
        let s = elide_middle("TV Shows/Twin Peaks (1990)/Season 02/", 20);
        assert_eq!(s.chars().count(), 20);
        assert!(
            s.starts_with("TV Shows/") && s.ends_with("Season 02/"),
            "{s}"
        );
        assert_eq!(
            elide_middle("àèìòùàèìòù", 7),
            "àèì…ìòù",
            "conta i caratteri, non i byte"
        );
    }

    #[test]
    fn le_righe_di_un_formato() {
        let films = "Movies/{n}{y|prefix: (|suffix:)}/{n}{y|prefix: (|suffix:)}";
        assert_eq!(wrapped_rows(films, 35), 3, "va a capo solo agli spazi");
        assert_eq!(wrapped_rows(films, 47), 2);
        assert_eq!(wrapped_rows(films, 200), 1);
        assert_eq!(wrapped_rows("{n}\n{y}\n", 35), 3);
        assert_eq!(wrapped_rows("aaaaaaaaaa", 4), 3, "una parola lunga");
        assert_eq!(wrapped_rows("", 35), 1);
    }

    #[test]
    fn il_fondo_delle_etichette_e_scuro_ma_colorato() {
        assert_eq!(wash(SUCCESS), Ink::Hex(0x233a31));
    }
}
