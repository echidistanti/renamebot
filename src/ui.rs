//! Aspetto della finestra: colori, dimensioni del testo e i pochi controlli che egui non disegna come serve.
//! Palette e forme vengono da Camallo e Stiva, così i programmi si riconoscono come una famiglia.
//! Le icone sono disegnate con linee e forme, quindi non dipendono dai glifi del font.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Margin, Painter, PointerButton, Pos2, Rect,
    ResizeDirection, Response, RichText, Role, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui,
    ViewportCommand, WidgetInfo, pos2, vec2,
};

pub const BG: Color32 = Color32::from_rgb(0x1a, 0x1c, 0x1e);
pub const PANEL: Color32 = Color32::from_rgb(0x22, 0x25, 0x27);
pub const CARD: Color32 = Color32::from_rgb(0x2a, 0x2d, 0x30);
pub const FIELD: Color32 = Color32::from_rgb(0x34, 0x38, 0x3b);
pub const LINE: Color32 = Color32::from_rgb(0x3b, 0x40, 0x44);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xea, 0xec);
pub const MUTED: Color32 = Color32::from_rgb(0x9b, 0xa1, 0xa7);
pub const TITLE: Color32 = Color32::from_rgb(0x0f, 0x10, 0x11);
/// Accento, ottanio: ogni programma della famiglia ha il suo. Barra di avanzamento e contorni.
pub const ACCENT: Color32 = Color32::from_rgb(0x2f, 0x93, 0xad);
/// Riempimento dei pulsanti principali e della tessera dell'icona: il bianco sopra si legge a 5,7:1.
pub const ACCENT_FILL: Color32 = Color32::from_rgb(0x1e, 0x6f, 0x86);
/// Sotto il puntatore, un po' più chiaro: il bianco resta sopra 4,5:1.
pub const ACCENT_FILL_HOVER: Color32 = Color32::from_rgb(0x24, 0x7c, 0x94);
/// L'accento come testo su fondo scuro: più chiaro, così resta leggibile.
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0x86, 0xcd, 0xe0);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(0x18, 0x32, 0x3a);
pub const ON_ACCENT: Color32 = Color32::WHITE;
pub const DANGER: Color32 = Color32::from_rgb(0xff, 0x6e, 0x6e);
pub const SUCCESS: Color32 = Color32::from_rgb(0x4e, 0xc3, 0x8b);
/// Qualcosa da guardare che non è un errore: un file che esiste già, un nome doppio.
pub const WARN: Color32 = Color32::from_rgb(0xe3, 0xa6, 0x3c);

const HOVER: Color32 = Color32::from_rgb(0x42, 0x47, 0x4c);
const PRESSED: Color32 = Color32::from_rgb(0x4c, 0x52, 0x58);

/// Tema scuro con un solo colore d'accento, forme arrotondate e un po' più d'aria di quella di egui.
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        let v = &mut s.visuals;
        v.dark_mode = true;
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.window_stroke = Stroke::new(1.0, LINE);
        v.window_corner_radius = CornerRadius::same(14);
        v.menu_corner_radius = CornerRadius::same(10);
        v.extreme_bg_color = FIELD;
        v.faint_bg_color = CARD;
        v.hyperlink_color = ACCENT_TEXT;
        v.selection.bg_fill = ACCENT_DIM;
        v.selection.stroke = Stroke::new(1.0, ACCENT_TEXT);
        v.text_cursor.stroke = Stroke::new(2.0, ACCENT_TEXT);

        let r = CornerRadius::same(9);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = PANEL;
        w.noninteractive.weak_bg_fill = PANEL;
        w.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        w.noninteractive.corner_radius = r;
        w.inactive.bg_fill = FIELD;
        w.inactive.weak_bg_fill = FIELD;
        // Un contorno leggero, così caselle e campi si vedono anche sul fondo delle card.
        w.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x4a, 0x4f, 0x54));
        w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        w.inactive.corner_radius = r;
        w.hovered.bg_fill = HOVER;
        w.hovered.weak_bg_fill = HOVER;
        w.hovered.bg_stroke = Stroke::new(1.0, MUTED);
        w.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        w.hovered.corner_radius = r;
        w.active.bg_fill = PRESSED;
        w.active.weak_bg_fill = PRESSED;
        w.active.bg_stroke = Stroke::new(1.0, ACCENT_TEXT);
        w.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        w.active.corner_radius = r;
        w.open.bg_fill = FIELD;
        w.open.weak_bg_fill = FIELD;
        w.open.bg_stroke = Stroke::new(1.0, MUTED);
        w.open.fg_stroke = Stroke::new(1.0, TEXT);
        w.open.corner_radius = r;

        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.combo_width = 90.0;

        use egui::FontFamily::{Monospace, Proportional};
        s.text_styles = [
            (TextStyle::Heading, FontId::new(20.0, Proportional)),
            (TextStyle::Body, FontId::new(14.5, Proportional)),
            (TextStyle::Button, FontId::new(14.5, Proportional)),
            (TextStyle::Small, FontId::new(12.0, Proportional)),
            (TextStyle::Monospace, FontId::new(13.5, Monospace)),
        ]
        .into();
    });
}

/// Su Windows c'è Segoe UI e sul Mac San Francisco, che si leggono meglio del font incluso; quelli inclusi
/// restano di riserva.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(unused_variables))]
pub fn fonts(ctx: &egui::Context) {
    #[cfg(target_os = "macos")]
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        let mut defs = egui::FontDefinitions::default();
        defs.font_data.insert(
            "sf".into(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        defs.families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "sf".into());
        ctx.set_fonts(defs);
    }
    #[cfg(windows)]
    {
        use std::sync::Arc;
        let dir = std::env::var_os("WINDIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "C:\\Windows".into())
            .join("Fonts");
        let mut defs = egui::FontDefinitions::default();
        let mut found = false;
        if let Ok(bytes) = std::fs::read(dir.join("segoeui.ttf")) {
            defs.font_data.insert(
                "segoeui".into(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            defs.families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "segoeui".into());
            found = true;
        }
        if let Ok(bytes) = std::fs::read(dir.join("seguisym.ttf")) {
            defs.font_data.insert(
                "seguisym".into(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            defs.families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .push("seguisym".into());
            found = true;
        }
        if found {
            ctx.set_fonts(defs);
        }
    }
}

pub fn muted(t: impl Into<String>) -> RichText {
    RichText::new(t.into()).color(MUTED).size(13.0)
}

/// Il trascinamento dei file arriva alla finestra solo fuori da Wayland (limite della libreria delle finestre).
pub fn drop_works() -> bool {
    !cfg!(target_os = "linux") || std::env::var_os("WAYLAND_DISPLAY").is_none()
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

impl Kind {
    /// Testo, riempimento, riempimento sotto il puntatore, contorno.
    fn colors(self) -> (Color32, Color32, Color32, Stroke) {
        match self {
            Kind::Primary => (ON_ACCENT, ACCENT_FILL, ACCENT_FILL_HOVER, Stroke::NONE),
            Kind::Soft => (TEXT, FIELD, HOVER, Stroke::NONE),
            Kind::Ghost => (MUTED, Color32::TRANSPARENT, FIELD, Stroke::NONE),
            Kind::Selected => (
                ACCENT_TEXT,
                ACCENT_DIM,
                Color32::from_rgb(0x1f, 0x41, 0x4b),
                Stroke::new(1.0, ACCENT),
            ),
        }
    }
}

/// Pulsante arrotondato. `size` è la dimensione del testo, così l'azione principale può essere più grande.
pub fn pill(ui: &mut Ui, text: &str, kind: Kind, size: f32) -> Response {
    pill_as(ui, text, kind, size, None)
}

/// Una scheda: testo senza capsula, sottolineato d'accento quando è quella aperta, così non si confonde con i
/// pulsanti. Per i lettori di schermo è una scheda, selezionata o no.
pub fn tab(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let size = 15.0;
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(size), TEXT);
    let pad = vec2(10.0, 8.0);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::click());
    if ui.is_rect_visible(rect) {
        let hot = resp.hovered();
        let color = if selected || hot { TEXT } else { MUTED };
        let at = rect.center() - galley.size() / 2.0;
        let width = galley.size().x;
        ui.painter()
            .galley_with_override_text_color(at, galley, color);
        if selected {
            let line = Rect::from_min_size(pos2(at.x, rect.bottom() - 3.0), vec2(width, 2.5));
            ui.painter()
                .rect_filled(line, CornerRadius::same(2), ACCENT);
        }
        focus_ring(ui, &resp, rect);
        if hot && !selected {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    describe(&resp, ui.is_enabled(), text, Some((Role::Tab, selected)));
    keep_in_view(&resp);
    resp
}

/// Scelte che si escludono a vicenda (Sposta o Copia) in un solo controllo: una capsula con dentro, accesa,
/// quella scelta. Ogni parte si legge come opzione. Restituisce l'indice premuto, se diverso da `selected`.
pub fn segmented(ui: &mut Ui, options: &[&str], selected: usize) -> Option<usize> {
    let size = 14.0;
    let pad = vec2(size * 0.95, size * 0.5);
    let galleys: Vec<_> = options
        .iter()
        .map(|t| {
            ui.painter()
                .layout_no_wrap((*t).to_owned(), FontId::proportional(size), TEXT)
        })
        .collect();
    let height = galleys.iter().map(|g| g.size().y).fold(0.0, f32::max) + pad.y * 2.0;
    let total: f32 = galleys.iter().map(|g| g.size().x + pad.x * 2.0).sum();
    let (outer, base) = ui.allocate_exact_size(vec2(total, height), Sense::hover());
    let enabled = ui.is_enabled();
    let dim = |c: Color32| if enabled { c } else { c.gamma_multiply(0.5) };
    if ui.is_rect_visible(outer) {
        ui.painter().rect(
            outer,
            CornerRadius::same(255),
            FIELD,
            Stroke::new(1.0, LINE),
            StrokeKind::Inside,
        );
    }
    let mut picked = None;
    let mut x = outer.left();
    for (i, galley) in galleys.into_iter().enumerate() {
        let w = galley.size().x + pad.x * 2.0;
        let rect = Rect::from_min_size(pos2(x, outer.top()), vec2(w, height));
        x += w;
        let on = i == selected;
        let resp = ui.interact(rect, base.id.with(i), Sense::click());
        if ui.is_rect_visible(rect) {
            let knob = rect.shrink(2.0);
            if on {
                ui.painter().rect(
                    knob,
                    CornerRadius::same(255),
                    dim(ACCENT_DIM),
                    Stroke::new(1.0, dim(ACCENT)),
                    StrokeKind::Inside,
                );
            } else if resp.hovered() && enabled {
                ui.painter()
                    .rect_filled(knob, CornerRadius::same(255), HOVER);
            }
            let color = if on { ACCENT_TEXT } else { TEXT };
            ui.painter().galley_with_override_text_color(
                rect.center() - galley.size() / 2.0,
                galley,
                dim(color),
            );
            focus_ring(ui, &resp, rect);
        }
        describe(&resp, enabled, options[i], Some((Role::RadioButton, on)));
        keep_in_view(&resp);
        if resp.hovered() && enabled && !on {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() && !on {
            picked = Some(i);
        }
    }
    picked
}

/// Un controllo che prende il fuoco dalla tastiera fuori vista (per esempio la riga sotto l'ultima visibile
/// dell'anteprima) fa scorrere l'elenco fino a sé: senza, la Tab finirebbe su pulsanti che non si vedono.
fn keep_in_view(resp: &Response) {
    if resp.gained_focus() {
        resp.scroll_to_me(None);
    }
}

/// Anello attorno al controllo che ha il fuoco della tastiera. Il clic col mouse non dà il fuoco,
/// quindi l'anello compare solo a chi si muove con Tab.
fn focus_ring(ui: &Ui, resp: &Response, rect: Rect) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.5),
            CornerRadius::same(255),
            Stroke::new(2.0, ACCENT_TEXT),
            StrokeKind::Outside,
        );
    }
}

/// Il nome che il lettore di schermo legge; `selected` per schede e scelte esclusive.
/// Una scheda si dice "selezionata", una scelta o un filtro "attivo".
fn describe(resp: &Response, enabled: bool, label: &str, role: Option<(Role, bool)>) {
    match role {
        Some((Role::Tab, sel)) => {
            resp.widget_info(|| WidgetInfo::labeled(Role::Tab, enabled, label));
            resp.ctx
                .accesskit_node_builder(resp.id, |b| b.set_selected(sel));
        }
        Some((r, sel)) => resp.widget_info(|| WidgetInfo::selected(r, enabled, sel, label)),
        None => resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label)),
    }
}

fn pill_as(ui: &mut Ui, text: &str, kind: Kind, size: f32, role: Option<(Role, bool)>) -> Response {
    let (fg, fill, hover, stroke) = kind.colors();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(size), fg);
    let pad = vec2(size * 0.95, size * 0.5);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::click());
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let bg = if !enabled {
            fill.gamma_multiply(0.45)
        } else if resp.is_pointer_button_down_on() {
            hover.gamma_multiply(0.85)
        } else if resp.hovered() {
            hover
        } else {
            fill
        };
        let text_color = if kind == Kind::Ghost && resp.hovered() {
            TEXT
        } else {
            fg
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(255),
            bg,
            stroke,
            StrokeKind::Inside,
        );
        let at = rect.center() - galley.size() / 2.0;
        let text_color = if enabled {
            text_color
        } else {
            text_color.gamma_multiply(0.5)
        };
        ui.painter()
            .galley_with_override_text_color(at, galley, text_color);
        focus_ring(ui, &resp, rect);
    }
    describe(&resp, ui.is_enabled(), text, role);
    keep_in_view(&resp);
    if resp.hovered() && ui.is_enabled() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Pulsante per il testo di dimensione normale.
pub fn button(ui: &mut Ui, text: &str, kind: Kind) -> Response {
    pill(ui, text, kind, 14.0)
}

/// Un riquadro arrotondato per un blocco della finestra.
pub fn card<R>(ui: &mut Ui, outline: Stroke, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(outline)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Titolo di una card.
pub fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(15.5).strong().color(TEXT));
}

/// Una breve etichetta su una capsula colorata: lo stato di un file, un conteggio.
/// Disegnata a mano, così ha sempre la stessa altezza in qualunque riga.
pub fn chip(ui: &mut Ui, text: &str, color: Color32) -> Response {
    chip_impl(ui, text, color, None)
}

/// Un chip che si può premere per filtrare; `on` lo mostra attivo, con il contorno.
pub fn chip_toggle(ui: &mut Ui, text: &str, color: Color32, on: bool) -> Response {
    chip_impl(ui, text, color, Some(on))
}

fn chip_impl(ui: &mut Ui, text: &str, color: Color32, toggle: Option<bool>) -> Response {
    let mix = |a: u8, b: u8| (a as f32 * 0.82 + b as f32 * 0.18) as u8;
    let fill = Color32::from_rgb(
        mix(BG.r(), color.r()),
        mix(BG.g(), color.g()),
        mix(BG.b(), color.b()),
    );
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(12.5), color);
    let sense = if toggle.is_some() {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(18.0, 6.0), sense);
    if ui.is_rect_visible(rect) {
        let on = toggle == Some(true);
        let hot = toggle.is_some() && resp.hovered();
        // Acceso è pieno, col testo scuro: si distingue dal passaggio del puntatore, che dà solo il contorno.
        let (fill, ink) = if on { (color, BG) } else { (fill, color) };
        let stroke = if hot && !on {
            Stroke::new(1.0, color)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(255),
            fill,
            stroke,
            StrokeKind::Inside,
        );
        ui.painter().galley_with_override_text_color(
            rect.center() - galley.size() / 2.0,
            galley,
            ink,
        );
        focus_ring(ui, &resp, rect);
        if hot {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    if toggle.is_some() {
        keep_in_view(&resp);
    }
    match toggle {
        Some(on) => describe(&resp, ui.is_enabled(), text, Some((Role::Button, on))),
        None => resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text)),
    }
    resp
}

fn cross_lines(p: &Painter, c: Pos2, d: f32, stroke: Stroke) {
    p.line_segment([c + vec2(-d, -d), c + vec2(d, d)], stroke);
    p.line_segment([c + vec2(-d, d), c + vec2(d, -d)], stroke);
}

/// Il menu del tasto destro di un campo di testo, che egui non ha: taglia, copia e incolla, con i tasti
/// che fanno lo stesso. `labels` sono le tre voci nella lingua dell'interfaccia; in un campo nascosto
/// (chiavi e password) resta solo Incolla. Il campo riprende il fuoco prima del comando, perché gli
/// appunti agiscono sul campo che ce l'ha.
pub fn edit_menu(field: &Response, labels: [&str; 3], hidden: bool) {
    field.context_menu(|ui| {
        let [cut, copy, paste] = labels;
        for (label, key, cmd, show) in [
            (cut, egui::Key::X, ViewportCommand::RequestCut, !hidden),
            (copy, egui::Key::C, ViewportCommand::RequestCopy, !hidden),
            (paste, egui::Key::V, ViewportCommand::RequestPaste, true),
        ] {
            if !show {
                continue;
            }
            let keys = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key);
            let text = ui.ctx().format_shortcut(&keys);
            if ui
                .add(egui::Button::new(label).shortcut_text(text))
                .clicked()
            {
                field.request_focus();
                ui.ctx().send_viewport_cmd(cmd);
                ui.close();
            }
        }
    });
}

/// Una "x" tonda per chiudere o togliere qualcosa. `label` è ciò che fa, letto dal lettore di schermo
/// e mostrato come suggerimento.
pub fn close(ui: &mut Ui, label: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let hot = resp.hovered();
        if hot {
            ui.painter().circle_filled(rect.center(), 13.0, FIELD);
        }
        draw_icon(
            ui.painter(),
            rect.center(),
            Icon::Remove,
            if hot { TEXT } else { MUTED },
        );
        focus_ring(ui, &resp, rect);
        if hot {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    describe(&resp, ui.is_enabled(), label, None);
    keep_in_view(&resp);
    resp.on_hover_text(label)
}

/// Barra di avanzamento sottile. Senza frazione un segmento corto va avanti e indietro.
pub fn bar(ui: &mut Ui, fraction: Option<f32>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    let r = CornerRadius::same(3);
    ui.painter().rect_filled(rect, r, LINE);
    match fraction {
        Some(f) => {
            let w = rect.width() * f.clamp(0.0, 1.0);
            if w > 0.5 {
                ui.painter().rect_filled(
                    Rect::from_min_size(rect.min, vec2(w.max(6.0), rect.height())),
                    r,
                    ACCENT,
                );
            }
        }
        None => {
            let t = ui.input(|i| i.time) as f32;
            let phase = (t * 0.8).fract();
            let pos = if phase < 0.5 {
                phase * 2.0
            } else {
                (1.0 - phase) * 2.0
            };
            let w = rect.width() * 0.2;
            let x = rect.left() + (rect.width() - w) * pos;
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height())),
                r,
                ACCENT,
            );
            ui.ctx().request_repaint();
        }
    }
}

/// Il ciak dell'icona per una tessera larga `w` centrata in `c`, con le misure di assets/icon-small.svg
/// (coordinate su 512): lavagna, asta inclinata di 16° sulla cerniera a sinistra e una striscia vuota.
fn clapper(p: &Painter, c: Pos2, w: f32, ink: Color32, gap: Color32) {
    let u = w / 480.0;
    let at = |x: f32, y: f32| c + vec2(x - 256.0, y - 256.0) * u;
    let r = CornerRadius::same((28.0 * u).round() as u8);
    p.rect_filled(
        Rect::from_min_max(at(88.0, 256.0), at(424.0, 432.0)),
        r,
        ink,
    );
    let (s, k) = 16f32.to_radians().sin_cos();
    let hinge = at(88.0, 236.0);
    let pt = |along: f32, up: f32| hinge + vec2(along * k - up * s, -along * s - up * k) * u;
    let bar = vec![pt(0.0, 0.0), pt(336.0, 0.0), pt(336.0, 72.0), pt(0.0, 72.0)];
    p.add(Shape::convex_polygon(bar, ink, Stroke::NONE));
    let stripe = vec![
        pt(138.0, 0.0),
        pt(198.0, 0.0),
        pt(234.0, 72.0),
        pt(174.0, 72.0),
    ];
    p.add(Shape::convex_polygon(stripe, gap, Stroke::NONE));
}

/// Bobina in contorno, per l'elenco vuoto; si accende quando ci passa sopra un file trascinato.
pub fn empty_icon(ui: &mut Ui, hot: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(84.0, 84.0), Sense::hover());
    let ink = if hot { ACCENT_TEXT } else { LINE };
    let p = ui.painter();
    let c = rect.center();
    p.circle_stroke(c, 34.0, Stroke::new(2.5, ink));
    for k in 0..6 {
        let a = std::f32::consts::TAU * k as f32 / 6.0 - std::f32::consts::FRAC_PI_2;
        p.circle_stroke(
            c + vec2(a.cos(), a.sin()) * 20.0,
            7.5,
            Stroke::new(2.0, ink),
        );
    }
    p.circle_filled(c, 3.5, ink);
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Pencil,
    Remove,
    ArrowRight,
    /// Le quattro dei pulsanti della finestra restano come quelle di Windows.
    Close,
    Minimize,
    Maximize,
    Restore,
}

/// Tratto delle icone dell'app: a 1x regge accanto al testo da 14 px anche in grigio, 1,25 sparisce.
const ICON_STROKE: f32 = 1.5;

/// Spezzate su una griglia 16×16 centrata in `c` e scalate a `size` px, con le estremità libere tonde
/// come nei disegni di partenza (egui le farebbe squadrate).
fn glyph(
    p: &Painter,
    c: Pos2,
    size: f32,
    color: Color32,
    open: &[&[(f32, f32)]],
    closed: &[&[(f32, f32)]],
) {
    let k = size / 16.0;
    let at = |&(x, y): &(f32, f32)| c + vec2(x - 8.0, y - 8.0) * k;
    let stroke = Stroke::new(ICON_STROKE, color);
    for pts in closed {
        p.add(Shape::closed_line(pts.iter().map(at).collect(), stroke));
    }
    for pts in open {
        p.add(Shape::line(pts.iter().map(at).collect(), stroke));
        for end in [pts[0], pts[pts.len() - 1]] {
            p.circle_filled(at(&end), ICON_STROKE / 2.0, color);
        }
    }
}

/// La freccia dei menu a tendina, nello stile delle altre icone (al posto del triangolo di egui).
pub fn combo_chevron(ui: &Ui, rect: Rect, visuals: &egui::style::WidgetVisuals, _open: bool) {
    let size = ui.spacing().icon_width;
    let down: &[(f32, f32)] = &[(4.0, 6.0), (8.0, 10.0), (12.0, 6.0)];
    glyph(
        ui.painter(),
        rect.center(),
        size,
        visuals.fg_stroke.color,
        &[down],
        &[],
    );
}

/// La freccia delle sezioni pieghevoli: punta a destra da chiusa e ruota verso il basso mentre si apre.
pub fn collapsing_chevron(ui: &mut Ui, openness: f32, resp: &Response) {
    let color = ui.style().interact(resp).fg_stroke.color;
    let (s, co) = (openness * std::f32::consts::FRAC_PI_2).sin_cos();
    let turn = |x: f32, y: f32| {
        let (dx, dy) = (x - 8.0, y - 8.0);
        (8.0 + dx * co - dy * s, 8.0 + dx * s + dy * co)
    };
    let right = [turn(6.0, 4.0), turn(10.0, 8.0), turn(6.0, 12.0)];
    let size = ui.spacing().icon_width;
    glyph(
        ui.painter(),
        resp.rect.center(),
        size,
        color,
        &[&right[..]],
        &[],
    );
}

/// Un'icona larga circa 16 px attorno a `c`.
pub fn draw_icon(p: &Painter, c: Pos2, icon: Icon, color: Color32) {
    let st = |w: f32| Stroke::new(w, color);
    let at = |x: f32, y: f32| c + vec2(x, y);
    match icon {
        // Matita a 45°, punta in basso a sinistra, con la ghiera vicino al cappuccio.
        Icon::Pencil => {
            let body: &[(f32, f32)] = &[
                (2.5, 13.5),
                (5.96, 12.72),
                (13.74, 4.94),
                (11.06, 2.26),
                (3.28, 10.04),
            ];
            let ferrule: &[(f32, f32)] = &[(9.36, 3.96), (12.04, 6.64)];
            glyph(p, c, 16.0, color, &[ferrule], &[body]);
        }
        Icon::Remove => {
            let a: &[(f32, f32)] = &[(4.0, 4.0), (12.0, 12.0)];
            let b: &[(f32, f32)] = &[(12.0, 4.0), (4.0, 12.0)];
            glyph(p, c, 16.0, color, &[a, b], &[]);
        }
        Icon::ArrowRight => {
            let shaft: &[(f32, f32)] = &[(3.0, 8.0), (13.0, 8.0)];
            let head: &[(f32, f32)] = &[(9.0, 4.0), (13.0, 8.0), (9.0, 12.0)];
            glyph(p, c, 16.0, color, &[shaft, head], &[]);
        }
        Icon::Close => cross_lines(p, c, 5.0, st(1.6)),
        Icon::Minimize => {
            p.line_segment([at(-5.0, 0.0), at(5.0, 0.0)], st(1.3));
        }
        Icon::Maximize => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(10.0, 10.0)),
                CornerRadius::ZERO,
                st(1.3),
                StrokeKind::Middle,
            );
        }
        Icon::Restore => {
            p.rect_stroke(
                Rect::from_center_size(at(-1.0, 1.0), vec2(8.0, 8.0)),
                CornerRadius::ZERO,
                st(1.3),
                StrokeKind::Middle,
            );
            p.add(Shape::line(
                vec![at(-2.0, -5.0), at(5.0, -5.0), at(5.0, 2.0)],
                st(1.3),
            ));
        }
    }
}

/// Pulsante tondo con un'icona; `on` la colora d'accento (per esempio: dati corretti a mano).
/// `label` dice cosa fa: lo legge il lettore di schermo e compare come suggerimento.
pub fn icon_button(ui: &mut Ui, icon: Icon, on: bool, size: f32, label: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    if ui.is_rect_visible(rect) {
        let enabled = ui.is_enabled();
        let hot = resp.hovered() && enabled;
        if on {
            ui.painter()
                .circle_filled(rect.center(), size / 2.0, ACCENT_DIM);
        } else if hot {
            ui.painter().circle_filled(rect.center(), size / 2.0, FIELD);
        }
        let color = match (on, hot) {
            (true, _) => ACCENT_TEXT,
            (false, true) => TEXT,
            _ => MUTED,
        };
        draw_icon(
            ui.painter(),
            rect.center(),
            icon,
            if enabled {
                color
            } else {
                color.gamma_multiply(0.4)
            },
        );
        focus_ring(ui, &resp, rect);
    }
    describe(&resp, ui.is_enabled(), label, None);
    keep_in_view(&resp);
    if resp.hovered() && ui.is_enabled() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.on_hover_text(label)
}

/// Pulsante della barra del titolo. `danger` diventa rosso sotto il puntatore, come la chiusura di Windows.
fn window_button(ui: &mut Ui, icon: Icon, danger: bool, label: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(46.0, ui.available_height()), Sense::click());
    describe(&resp, true, label, None);
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(3.0),
            CornerRadius::same(4),
            Stroke::new(2.0, ACCENT_TEXT),
            StrokeKind::Inside,
        );
    }
    if resp.hovered() {
        let fill = if danger {
            Color32::from_rgb(0xe8, 0x11, 0x23)
        } else {
            Color32::from_rgb(0x2a, 0x2c, 0x2f)
        };
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
    }
    let color = if resp.hovered() {
        Color32::WHITE
    } else {
        MUTED
    };
    draw_icon(ui.painter(), rect.center(), icon, color);
    resp.on_hover_text(label)
}

pub const TITLE_HEIGHT: f32 = 34.0;

/// Le parole della barra del titolo, nella lingua dell'interfaccia.
pub struct TitleWords<'a> {
    pub minimize: &'a str,
    pub maximize: &'a str,
    pub restore: &'a str,
    pub close: &'a str,
}

/// La finestra non ha la cornice del sistema, quindi questa barra fa ciò che faceva la cornice:
/// nome, spostamento, riduzione, ingrandimento, chiusura, e il menu della finestra col tasto destro.
pub fn title_bar(ui: &mut Ui, name: &str, w: &TitleWords) {
    let ctx = ui.ctx().clone();
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let bar = ui.max_rect();
    // Aggiunta per prima, così i pulsanti sopra vincono il puntatore dove si sovrappongono.
    let drag = ui.interact(
        bar,
        ui.scope_id().with("title_drag"),
        Sense::click_and_drag(),
    );
    if drag.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }
    // Il menu che la cornice del sistema mostra col tasto destro.
    drag.context_menu(|ui| {
        if ui.button(w.minimize).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        let size = if maximized { w.restore } else { w.maximize };
        if ui.button(size).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }
        ui.separator();
        if ui.button(w.close).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    });
    let p = ui.painter();
    // L'icona del programma in piccolo: tessera ottanio con il ciak bianco.
    // Sul Mac i tre pulsanti del sistema stanno a sinistra: nome e icona si spostano oltre, quelli di Windows non ci sono.
    let past_buttons = if cfg!(target_os = "macos") { 64.0 } else { 0.0 };
    let mid = pos2(bar.left() + past_buttons + 25.0, bar.center().y);
    p.rect_filled(
        Rect::from_center_size(mid, vec2(16.0, 16.0)),
        CornerRadius::same(4),
        ACCENT_FILL,
    );
    clapper(p, mid, 16.0, ON_ACCENT, ACCENT_FILL);
    p.text(
        pos2(bar.left() + past_buttons + 40.0, bar.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(13.0),
        MUTED,
    );
    if cfg!(target_os = "macos") {
        return;
    }

    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if window_button(ui, Icon::Close, true, w.close).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        let (icon, tip) = if maximized {
            (Icon::Restore, w.restore)
        } else {
            (Icon::Maximize, w.maximize)
        };
        if window_button(ui, icon, false, tip).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }
        if window_button(ui, Icon::Minimize, false, w.minimize).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    });
}

/// Su quale bordo o angolo della finestra cade un punto, entro `m` pixel dal bordo.
pub fn edge_at(p: Pos2, r: Rect, m: f32) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    let (l, rt, t, b) = (
        p.x - r.left() < m,
        r.right() - p.x < m,
        p.y - r.top() < m,
        r.bottom() - p.y < m,
    );
    match (l, rt, t, b) {
        (true, _, true, _) => Some(NorthWest),
        (_, true, true, _) => Some(NorthEast),
        (true, _, _, true) => Some(SouthWest),
        (_, true, _, true) => Some(SouthEast),
        (true, ..) => Some(West),
        (_, true, ..) => Some(East),
        (_, _, true, _) => Some(North),
        (_, _, _, true) => Some(South),
        _ => None,
    }
}

fn resize_cursor(d: ResizeDirection) -> egui::CursorIcon {
    use ResizeDirection::*;
    use egui::CursorIcon as C;
    match d {
        North => C::ResizeNorth,
        South => C::ResizeSouth,
        East => C::ResizeEast,
        West => C::ResizeWest,
        NorthEast => C::ResizeNorthEast,
        NorthWest => C::ResizeNorthWest,
        SouthEast => C::ResizeSouthEast,
        SouthWest => C::ResizeSouthWest,
    }
}

/// Senza la cornice del sistema la finestra si ridimensiona dal bordo solo se lo fa questa funzione.
pub fn resize_edges(ctx: &egui::Context) {
    let (maximized, pos) = ctx.input(|i| {
        (
            i.viewport().maximized.unwrap_or(false),
            i.pointer.hover_pos(),
        )
    });
    let Some(pos) = pos.filter(|_| !maximized) else {
        return;
    };
    if let Some(dir) = edge_at(pos, ctx.content_rect(), 6.0) {
        ctx.set_cursor_icon(resize_cursor(dir));
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
        }
    }
}

/// Una linea sottile attorno alla finestra, visto che non c'è la cornice a mostrare dove finisce.
pub fn border(ctx: &egui::Context) {
    ctx.layer_painter(egui::LayerId::debug()).rect_stroke(
        ctx.content_rect(),
        CornerRadius::ZERO,
        Stroke::new(1.0, LINE),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ruolo, nome e stato (selezionato o attivo) di ogni elemento, come li riceve il lettore di schermo.
    fn accessible(draw: impl FnMut(&mut Ui)) -> Vec<(Role, String, Option<bool>)> {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut out = ctx.run_ui(Default::default(), draw);
        out.textures_delta.clear();
        let update = out
            .platform_output
            .accesskit_update
            .expect("albero accessibile");
        update
            .nodes
            .iter()
            .filter_map(|(_, n)| {
                // Il testo di un'etichetta arriva come valore, quello di un controllo come nome.
                let label = n.label().or(n.value())?.to_string();
                let state = n
                    .is_selected()
                    .or(n.toggled().map(|t| t == egui::accesskit::Toggled::True));
                Some((n.role(), label, state))
            })
            .collect()
    }

    #[test]
    fn i_controlli_disegnati_a_mano_hanno_un_nome() {
        let nodes = accessible(|ui| {
            pill(ui, "Rinomina 7 file", Kind::Primary, 16.0);
            icon_button(ui, Icon::Pencil, false, 26.0, "Correggi i dati");
            close(ui, "Togli dall'elenco");
            tab(ui, "Sottotitoli", true);
            segmented(ui, &["Sposta", "Copia"], 0);
            chip(ui, "2 da rivedere", WARN);
            chip_toggle(ui, "3 da rivedere", WARN, true);
        });
        let has = |r: Role, l: &str, s: Option<bool>| {
            assert!(
                nodes.contains(&(r, l.to_string(), s)),
                "manca {r:?} «{l}» in {nodes:?}"
            );
        };
        has(Role::Button, "Rinomina 7 file", None);
        has(Role::Button, "Correggi i dati", None);
        has(Role::Button, "Togli dall'elenco", None);
        has(Role::Tab, "Sottotitoli", Some(true));
        has(Role::RadioButton, "Sposta", Some(true));
        has(Role::RadioButton, "Copia", Some(false));
        has(Role::Label, "2 da rivedere", None);
        has(Role::Button, "3 da rivedere", Some(true));
    }

    #[test]
    fn il_fuoco_della_tastiera_si_vede() {
        let ctx = egui::Context::default();
        let frame = |want_focus: bool| {
            let input = egui::RawInput {
                focused: true,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let r = pill(ui, "Rinomina", Kind::Primary, 16.0);
                if want_focus {
                    r.request_focus();
                }
            });
            out.textures_delta.clear();
            out.shapes
                .iter()
                .filter(|c| {
                    matches!(&c.shape, Shape::Rect(r)
                        if r.stroke.color == ACCENT_TEXT && r.stroke.width == 2.0)
                })
                .count()
        };
        assert_eq!(frame(false), 0, "senza fuoco nessun anello");
        frame(true);
        assert_eq!(frame(false), 1, "con il fuoco compare l'anello");
    }

    #[test]
    fn i_bordi_indicano_il_lato_o_l_angolo() {
        use ResizeDirection::*;
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 80.0));
        assert_eq!(edge_at(pos2(50.0, 40.0), r, 6.0), None);
        assert_eq!(edge_at(pos2(2.0, 40.0), r, 6.0), Some(West));
        assert_eq!(edge_at(pos2(98.0, 40.0), r, 6.0), Some(East));
        assert_eq!(edge_at(pos2(50.0, 1.0), r, 6.0), Some(North));
        assert_eq!(edge_at(pos2(50.0, 79.0), r, 6.0), Some(South));
        assert_eq!(edge_at(pos2(1.0, 1.0), r, 6.0), Some(NorthWest));
        assert_eq!(edge_at(pos2(99.0, 79.0), r, 6.0), Some(SouthEast));
        assert_eq!(
            edge_at(pos2(7.0, 40.0), r, 6.0),
            None,
            "appena dentro la zona"
        );
    }
}
