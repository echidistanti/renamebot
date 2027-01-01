//! L'anteprima: il nome di adesso, quello che verrà e, dove serve, cosa c'è da sistemare.

use super::window::name_of;
use super::{App, file_name, needs_review, side::CARD_EDGES};
use crate::brand;
use crate::skin;
use crate::ui::{self, DANGER, Icon, LINE, MUTED, PANEL, SUCCESS, TEXT, WARN, col, u};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, ElementId, ScrollHandle, Stateful, Window, div, px};
use renamebot::i18n::tr;
use renamebot::plan::{PlanItem, Status};
use std::ops::Range;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::sync::Arc;

/// Altezza di una riga.
const ROW: f32 = 50.0;

impl App {
    /// Testo, colore, suggerimento completo e, per gli stati da rivedere, il rimedio in breve.
    pub(super) fn status_look(
        &self,
        s: &Status,
    ) -> (String, ui::Ink, &'static str, Option<&'static str>) {
        let l = self.lang();
        match s {
            Status::Ok => (tr(l, "st_ok").into(), SUCCESS, "tip_ok", None),
            Status::Unchanged => (tr(l, "st_same").into(), MUTED, "tip_same", None),
            Status::Exists => (
                tr(l, "st_exists").into(),
                WARN,
                "tip_exists",
                Some("fix_exists"),
            ),
            Status::Duplicate => (tr(l, "st_dup").into(), WARN, "tip_dup", Some("fix_dup")),
            Status::NoMatch => (
                tr(l, "st_nomatch").into(),
                DANGER,
                "tip_nomatch",
                Some("fix_nomatch"),
            ),
            Status::Missing(f) => {
                let fields: Vec<String> = f.iter().map(|x| format!("{{{x}}}")).collect();
                (
                    format!("{} {}", tr(l, "st_missing"), fields.join(" ")),
                    DANGER,
                    "tip_missing",
                    Some("fix_missing"),
                )
            }
            Status::Waiting => (tr(l, "st_waiting").into(), MUTED, "tip_waiting", None),
            Status::NoOnlineData { setup: false } => (
                tr(l, "st_no_online").into(),
                WARN,
                "tip_no_online",
                Some("fix_no_online"),
            ),
            Status::NoOnlineData { setup: true } => (
                tr(l, "st_no_online").into(),
                WARN,
                "tip_no_online_setup",
                Some("fix_no_online_setup"),
            ),
        }
    }

    /// L'anteprima riempie lo spazio che resta, larga `width`; si disegnano solo le righe in vista, più qualcuna sopra
    /// e sotto. In prima riga il nome nuovo del file e, se serve, lo stato; sotto la cartella d'arrivo oppure, per i
    /// file da rivedere, come rimediare.
    pub(super) fn preview_card(
        &mut self,
        width: f32,
        gap: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let l = self.lang();
        let count = |s: &Status| self.plan.iter().filter(|i| i.status == *s).count();
        let ready = count(&Status::Ok);
        let same = count(&Status::Unchanged);
        let waiting = count(&Status::Waiting);
        let review = self.plan.len() - ready - same - waiting;
        if review == 0 {
            self.only_review = false;
        }
        let rows: Vec<usize> = (0..self.plan.len())
            .filter(|&i| !self.only_review || needs_review(&self.plan[i].status))
            .collect();
        let only = self.only_review;
        let header = ui::row(gap)
            .child(
                ui::heading(tr(l, "card_preview"))
                    .flex_shrink_0()
                    .mr(u(6.0)),
            )
            .child(ui::chip(format!("{ready} {}", tr(l, "sum_ready")), SUCCESS))
            .when(waiting > 0, |s| {
                s.child(
                    ui::chip(format!("{waiting} {}", tr(l, "sum_waiting")), MUTED)
                        .id("waiting")
                        .tooltip(ui::tip(tr(l, "tip_waiting"))),
                )
            })
            .when(review > 0, |s| {
                let hint = if only { "show_all" } else { "show_review" };
                s.child(ui::press(
                    ui::chip_toggle(
                        "review",
                        format!("{review} {}", tr(l, "sum_review")),
                        WARN,
                        only,
                    ),
                    true,
                    Some(tr(l, hint).into()),
                    cx.listener(|app, _, _, cx| {
                        app.only_review = !app.only_review;
                        cx.notify();
                    }),
                ))
            })
            .when(same > 0, |s| {
                s.child(ui::chip(format!("{same} {}", tr(l, "sum_same")), MUTED))
            });

        // Le intestazioni delle due colonne, allineate a quelle delle righe.
        let inner = width - CARD_EDGES - 16.0;
        let (old_col, arrow_col, new_col, buttons) = queue_columns(inner);
        let titles = h_flex()
            .flex_shrink_0()
            .h(u(18.0))
            .px(u(8.0))
            .child(ui::text(tr(l, "col_old"), 12.0, MUTED).w(u(old_col + arrow_col)))
            .child(ui::text(tr(l, "col_new"), 12.0, MUTED).w(u(new_col + buttons)));

        let shown = visible(&self.preview_scroll, ROW, rows.len(), self.zoom, window);
        let total = ROW * rows.len() as f32;
        let drawn: Vec<_> = shown
            .map(|k| {
                self.preview_row(k, &self.plan[rows[k]], (old_col, new_col), cx)
                    .top(u(k as f32 * ROW))
            })
            .collect();
        ui::card(LINE)
            .h_full()
            .child(header)
            .child(ui::space(12.0))
            .child(titles)
            .child(ui::space(6.0))
            .child(virtual_list("preview", &self.preview_scroll, total, drawn))
    }

    fn preview_row(
        &self,
        k: usize,
        item: &PlanItem,
        (old_col, new_col): (f32, f32),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let l = self.lang();
        let manual = self.overrides.contains_key(&item.source);
        let (state, color, hint, fix) = self.status_look(&item.status);

        let (name, ink, folder) = match &item.target {
            Some(t) => {
                let shown = item
                    .source
                    .parent()
                    .and_then(|b| t.strip_prefix(b).ok())
                    .unwrap_or(t);
                let folder = shown
                    .parent()
                    .map(|p| format!("{}{MAIN_SEPARATOR}", p.display()))
                    .filter(|p| p.len() > 1);
                // Il nome in attesa dei dati online è provvisorio: si scrive più spento.
                let ink = if item.status == Status::Waiting {
                    MUTED
                } else {
                    TEXT
                };
                (file_name(shown), ink, folder)
            }
            // Senza un nome nuovo la colonna resta vuota: sotto c'è come sistemarla.
            None => ("—".to_string(), MUTED, None),
        };

        // Per un file da rivedere il rigo piccolo è tutto per il rimedio, che così non si taglia; la cartella resta
        // nel suggerimento, insieme al testo intero.
        let mut parts: Vec<(String, ui::Ink)> = Vec::new();
        let mut whole: Vec<String> = Vec::new();
        if let Some(h) = fix.map(|f| tr(l, f)) {
            parts.push((h.to_string(), color));
            whole.push(h.to_string());
        } else if let Some(f) = &folder {
            // La cartella si accorcia al centro: inizio e fine dicono dove si va.
            let fit = (new_col / 6.4) as usize;
            parts.push((ui::elide_middle(f, fit.max(14)), MUTED));
        }
        if let Some(f) = folder {
            whole.push(f);
        }
        if manual {
            parts.push((tr(l, "manual").to_string(), brand::ACCENT_TEXT));
            whole.push(tr(l, "manual").to_string());
        }
        let mut line = String::new();
        let mut marks: Vec<(Range<usize>, ui::Ink)> = Vec::new();
        for (text, color) in parts {
            if !line.is_empty() {
                line.push_str(" · ");
            }
            let from = line.len();
            line.push_str(&text);
            marks.push((from..line.len(), color));
        }

        let source: Arc<Path> = item.source.as_path().into();
        let (to_edit, to_remove) = (item.source.clone(), item.source.clone());
        // Un identificativo per file, non per posizione: scorrendo, il fuoco resta sul pulsante giusto.
        div()
            .id(ElementId::Path(source))
            .group("row")
            .absolute()
            .left_0()
            .right_0()
            .h(u(ROW))
            .when(k > 0, |s| {
                s.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(1.0))
                        .bg(col(LINE)),
                )
            })
            .child(
                div()
                    .absolute()
                    .inset(px(1.0))
                    .rounded(px(8.0))
                    .group_hover("row", |s| s.bg(col(PANEL))),
            )
            .child(
                h_flex()
                    .relative()
                    .size_full()
                    .items_start()
                    .px(u(8.0))
                    .py(u(4.0))
                    // Colonna di sinistra: il nome che il file ha adesso.
                    .child(
                        skin::whole_on_hover(
                            ui::copyable("old", name_of(&item.source), 14.0, MUTED, Vec::new()),
                            "old-tip",
                            name_of(&item.source),
                            14.0,
                        )
                        .w(u(old_col))
                        .flex_shrink_0()
                        .truncate(),
                    )
                    // La freccia sta all'altezza dei due nomi; è decorativa, quindi più spenta del testo.
                    .child(
                        div()
                            .w(u(ARROW))
                            .flex_shrink_0()
                            .flex()
                            .justify_center()
                            .pt(u(1.0))
                            .opacity(0.6)
                            .child(ui::icon(Icon::ArrowRight, 16.0, MUTED)),
                    )
                    // Colonna di destra. In alto il nome nuovo e, solo dove c'è qualcosa da sapere, l'etichetta dello
                    // stato; in basso, su tutta la larghezza, la cartella oppure il rimedio.
                    .child(
                        v_flex()
                            .w(u(new_col))
                            .flex_shrink_0()
                            .child(
                                h_flex()
                                    .w_full()
                                    .h(u(21.0))
                                    .child(
                                        skin::whole_on_hover(
                                            ui::copyable(
                                                "new",
                                                name.clone(),
                                                14.0,
                                                ink,
                                                Vec::new(),
                                            ),
                                            "new-tip",
                                            name,
                                            14.0,
                                        )
                                        .mt(u(1.0))
                                        .flex_1()
                                        .min_w_0()
                                        .truncate(),
                                    )
                                    .when(item.status != Status::Ok, |s| {
                                        s.child(
                                            ui::chip(state, color)
                                                .id("state")
                                                .ml(u(16.0))
                                                .tooltip(ui::tip(tr(l, hint))),
                                        )
                                    }),
                            )
                            .child(
                                ui::copyable("where", line, 12.5, MUTED, marks)
                                    .id("where-tip")
                                    .mt(u(-1.0))
                                    .w_full()
                                    .truncate()
                                    .when(!whole.is_empty(), |s| {
                                        s.tooltip(ui::tip(whole.join("\n")))
                                    }),
                            ),
                    )
                    // Matita e "x" nell'ordine in cui si leggono, così la Tab va da sinistra a destra.
                    .child(
                        h_flex()
                            .w(u(BUTTONS))
                            .h_full()
                            .flex_shrink_0()
                            .justify_end()
                            .gap(u(8.0))
                            .child(ui::icon_button(
                                "edit",
                                Icon::Pencil,
                                manual,
                                26.0,
                                tr(l, "edit"),
                                cx.listener(move |app, _, window, cx| {
                                    app.open_editor(to_edit.clone(), window, cx);
                                }),
                            ))
                            .child(ui::close(
                                "remove",
                                tr(l, "remove"),
                                cx.listener(move |app, _, window, cx| {
                                    app.remove_file(&to_remove);
                                    app.release_focus(window, cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
    }

    fn remove_file(&mut self, p: &PathBuf) {
        self.overrides.remove(p);
        self.files.retain(|f| f != p);
        self.sub_rows.retain(|r| r.path != *p);
        self.plan_key.clear();
    }
}

/// Un elenco che scorre, alto in tutto `total`, con le sole righe `drawn`, già messe al loro posto.
pub(super) fn virtual_list(
    id: &'static str,
    scroll: &ScrollHandle,
    total: f32,
    drawn: Vec<Stateful<Div>>,
) -> Div {
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .w_full()
        .child(
            div()
                .id(id)
                .size_full()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(
                    div()
                        .relative()
                        .w_full()
                        .flex_shrink_0()
                        .h(u(total))
                        .children(drawn),
                ),
        )
        .child(ui::edges(scroll, ui::CARD))
        .vertical_scrollbar(scroll)
}

/// Le righe da disegnare di un elenco lungo. Una in più sopra e qualcuna sotto quelle in vista: la Tab ci arriva, e
/// il pulsante che prende il fuoco fa scorrere l'elenco. Così con la tastiera si raggiunge ogni riga, non solo quelle
/// che stanno nella finestra.
pub(super) fn visible(
    scroll: &ScrollHandle,
    row: f32,
    count: usize,
    zoom: f32,
    window: &Window,
) -> Range<usize> {
    let row = row * zoom;
    // L'altezza dell'elenco è quella dell'ultimo disegno; quella della finestra basta di sicuro, anche mentre la si
    // ridimensiona.
    window_rows(
        f32::from(-scroll.offset().y) / row,
        f32::from(scroll.bounds().size.height) / row,
        f32::from(window.viewport_size().height) / row,
        count,
    )
}

/// `top` è quante righe sono scorse via, `list` quante ne stanno nell'elenco, `most` quante nella finestra intera.
fn window_rows(top: f32, list: f32, most: f32, count: usize) -> Range<usize> {
    let top = top.min(count as f32 - list).max(0.0);
    let first = (top.floor() as usize).saturating_sub(1);
    let last = ((top + most).ceil() as usize + 1).min(count);
    first.min(last)..last
}

/// Due pulsanti da 26 px, lo spazio fra loro e quello dal testo.
const BUTTONS: f32 = 68.0;
const ARROW: f32 = 28.0;

/// Le colonne di una riga della coda: nome attuale, freccia, nome nuovo e, a destra, matita e ×.
/// Larghezze fisse, così le colonne restano allineate da una riga all'altra anche con etichette diverse.
fn queue_columns(width: f32) -> (f32, f32, f32, f32) {
    let name = ((width - BUTTONS - ARROW) / 2.0).max(0.0);
    (name, ARROW, name, BUTTONS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_colonne_della_coda_sono_uguali_e_lasciano_posto_ai_pulsanti() {
        let (old, arrow, new, buttons) = queue_columns(700.0);
        assert_eq!(old, new);
        assert_eq!(old, 302.0);
        assert_eq!(old + arrow + new + buttons, 700.0);
    }

    #[test]
    fn si_disegnano_solo_le_righe_in_vista() {
        assert_eq!(window_rows(0.0, 8.7, 15.0, 5), 0..5, "un elenco corto");
        assert_eq!(window_rows(0.0, 8.7, 15.0, 900), 0..16);
        assert_eq!(window_rows(100.4, 8.7, 15.0, 900), 99..117);
        assert_eq!(window_rows(891.3, 8.7, 15.0, 900), 890..900, "in fondo");
        assert_eq!(
            window_rows(400.0, 8.7, 15.0, 20),
            10..20,
            "un filtro ha accorciato l'elenco mentre era scorso"
        );
        assert_eq!(window_rows(0.0, 0.0, 15.0, 0), 0..0);
    }
}
