//! La scheda Sottotitoli: i candidati per ogni file e la barra con lingua, ricerca e download.

use super::preview::{virtual_list, visible};
use super::side::{CARD_EDGES, chosen};
use super::window::{bottom_bar, name_of};
use super::{App, LANGS, SubState, is_setup_error};
use crate::brand;
use crate::icons::Glyph;
use crate::skin;
use crate::ui::{self, DANGER, Entry, Kind, LINE, MUTED, STRONG, SUCCESS, TEXT, col, muted, u};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, ElementId, Stateful, Window, div, px};
use renamebot::i18n::tr;
use std::path::Path;
use std::sync::Arc;

/// Altezza di una riga.
const ROW: f32 = 72.0;
/// Lo spazio della casella e, sotto, il rientro di ciò che le sta accanto.
const TICK: f32 = 26.0;

impl App {
    pub(super) fn subs_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let l = self.lang();
        if self.sub_rows.is_empty() {
            return ui::card(LINE)
                .items_center()
                .child(ui::space(12.0))
                .child(ui::text(tr(l, "subs_hint_title"), 17.0, STRONG))
                .child(ui::space(6.0))
                .child(muted(tr(l, "subs_hint")).text_center())
                .child(ui::space(18.0))
                .into_any_element();
        }
        let found = self
            .sub_rows
            .iter()
            .filter(|r| !r.candidates.is_empty())
            .count();
        let none = self
            .sub_rows
            .iter()
            .filter(|r| r.state == SubState::NotFound)
            .count();
        let header = ui::row(8.0)
            .child(ui::heading(tr(l, "card_subs")).flex_shrink_0().mr(u(6.0)))
            .child(ui::chip(format!("{found} {}", tr(l, "sum_found")), SUCCESS))
            .when(none > 0, |s| {
                s.child(ui::chip(format!("{none} {}", tr(l, "sum_none")), MUTED))
            });
        let count = self.sub_rows.len();
        let shown = visible(&self.subs_scroll, ROW, count, self.zoom, window);
        let width = self.width(window) - 32.0 - CARD_EDGES;
        let drawn: Vec<_> = shown
            .map(|i| self.sub_row(i, width, window, cx).top(u(i as f32 * ROW)))
            .collect();
        ui::card(LINE)
            .h_full()
            .child(header)
            .child(ui::space(12.0))
            .child(virtual_list(
                "subtitles",
                &self.subs_scroll,
                ROW * count as f32,
                drawn,
            ))
            .into_any_element()
    }

    fn sub_row(
        &self,
        i: usize,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let l = self.lang();
        let r = &self.sub_rows[i];
        let (state, color) = match &r.state {
            SubState::Searching => ("searching", MUTED),
            SubState::Found => ("sub_found", SUCCESS),
            SubState::NotFound => ("sub_none", MUTED),
            SubState::Downloading => ("sub_downloading", brand::ACCENT_TEXT),
            SubState::Saved(_) => ("sub_saved", SUCCESS),
            SubState::Failed(_) => ("sub_error", DANGER),
        };
        let name = name_of(&r.path);
        let below: Option<AnyElement> = match &r.state {
            // Un errore che vale per tutti è già scritto una volta sola, sopra la barra in basso.
            SubState::Failed(e) if !is_setup_error(e) => Some(
                skin::whole_on_hover(
                    ui::copyable("error", e.localized(l), 13.0, DANGER, Vec::new()),
                    "error-tip",
                    e.localized(l),
                    13.0,
                )
                .truncate()
                .into_any_element(),
            ),
            SubState::Saved(p) => Some(
                skin::whole_on_hover(
                    ui::copyable("saved", name_of(p), 13.0, MUTED, Vec::new()),
                    "saved-tip",
                    name_of(p),
                    13.0,
                )
                .truncate()
                .into_any_element(),
            ),
            _ => r.candidates.get(r.selected).map(|current| {
                let entries = r
                    .candidates
                    .iter()
                    .enumerate()
                    .map(|(k, c)| Entry::choice(c.label(), k == r.selected))
                    .collect();
                ui::combo(
                    "subtitle",
                    name.clone(),
                    current.label(),
                    entries,
                    self.zoom,
                    chosen(cx.entity().downgrade(), move |app, n, _, _| {
                        if let Some(r) = app.sub_rows.get_mut(i) {
                            r.selected = n;
                        }
                    }),
                    window,
                    cx,
                )
                .w(u(width - 16.0 - TICK))
                .into_any_element()
            }),
        };
        let path: Arc<Path> = r.path.as_path().into();
        let include = r.include;
        div()
            .id(ElementId::Path(path))
            .absolute()
            .left_0()
            .right_0()
            .h(u(ROW))
            .when(i > 0, |s| {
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
                v_flex()
                    .size_full()
                    .px(u(8.0))
                    .py(u(6.0))
                    .gap(u(4.0))
                    .child(
                        h_flex()
                            .w_full()
                            .h(u(30.0))
                            // La casella c'è solo dove c'è qualcosa da scaricare.
                            .child(div().w(u(TICK)).flex_shrink_0().when(
                                !r.candidates.is_empty(),
                                |s| {
                                    s.child(h_flex().child(ui::press(
                                        ui::checkbox("include", name.clone(), "", TEXT, include),
                                        true,
                                        None,
                                        cx.listener(move |app, _, _, cx| {
                                            if let Some(r) = app.sub_rows.get_mut(i) {
                                                r.include = !r.include;
                                            }
                                            cx.notify();
                                        }),
                                    )))
                                },
                            ))
                            .child(
                                skin::whole_on_hover(
                                    ui::copyable("name", name.clone(), 14.0, TEXT, Vec::new()),
                                    "name-tip",
                                    name,
                                    14.0,
                                )
                                .flex_1()
                                .min_w_0()
                                .truncate(),
                            )
                            .child(ui::chip(tr(l, state), color).ml(u(8.0))),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .min_h(u(26.0))
                            .pl(u(TICK))
                            .children(below.map(|b| div().w_full().min_w_0().child(b))),
                    ),
            )
    }

    pub(super) fn subs_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let l = self.lang();
        let idle = self.busy.is_none();
        let working = self.subs_working();
        let to_get = self
            .sub_rows
            .iter()
            .filter(|r| r.include && r.state == SubState::Found)
            .count();
        let label = if to_get > 0 {
            format!("{} {to_get} {}", tr(l, "sub_download"), tr(l, "subs_word"))
        } else {
            tr(l, "sub_download").to_string()
        };
        let can_get = idle && !working && to_get > 0;
        let can_search = idle && !working && self.sub_lang.is_some() && !self.files.is_empty();
        let entries = LANGS
            .iter()
            .enumerate()
            .map(|(i, (_, name))| Entry::choice(*name, self.sub_lang == Some(i)))
            .collect();
        let combo = ui::combo(
            "sub-lang",
            tr(l, "sub_lang"),
            self.sub_lang.map_or(tr(l, "sub_lang_pick"), |i| LANGS[i].1),
            entries,
            self.zoom,
            // L'ultima lingua scelta resta proposta la volta dopo; si sceglie comunque ogni volta.
            chosen(cx.entity().downgrade(), |app, n, _, _| {
                if app.sub_lang != Some(n) {
                    app.sub_lang = Some(n);
                    app.config.sub_lang = LANGS[n].0.to_string();
                    app.save_config();
                }
            }),
            window,
            cx,
        );
        bottom_bar()
            .child(muted(tr(l, "sub_lang")).flex_shrink_0())
            .child(combo.w(u(200.0)).flex_shrink_0())
            .child(div().flex_1())
            .child(ui::press(
                ui::pill(
                    "sub-search",
                    (Glyph::Search, tr(l, "sub_search")),
                    Kind::Soft,
                    15.0,
                    can_search,
                ),
                can_search,
                None,
                cx.listener(|app, _, _, cx| {
                    app.sub_search();
                    cx.notify();
                }),
            ))
            .child(ui::press(
                ui::pill(
                    "sub-get",
                    (Glyph::Download, label),
                    Kind::Primary,
                    16.0,
                    can_get,
                ),
                can_get,
                Some(tr(l, "tip_sub_download").into()),
                cx.listener(|app, _, _, cx| {
                    app.sub_download();
                    cx.notify();
                }),
            ))
    }
}
