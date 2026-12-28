//! La finestra intera: barra del titolo, barra in alto, schede, elenco vuoto, avviso e barre in basso.

use super::{App, Busy, Pick, SubState, View, file_name, is_video, keys};
use crate::icons::Glyph;
use crate::ui::{self, Kind, LINE, MUTED, PANEL, SUCCESS, TEXT, WARN, col, muted, u};
use crate::{brand, skin};
use gpui_kit::component::{h_flex, native_menu::NativeMenu, v_flex, window_paddings};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Decorations, Div, MouseButton, SharedString, Stateful, Window, canvas, div,
};
use renamebot::i18n::{Lang, files_word, tr};
use renamebot::ops::Action;
use renamebot::plan::Status;
use std::time::{SystemTime, UNIX_EPOCH};

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_plan();
        let page = self.page(window, cx);
        let root = div()
            .id("window")
            .key_context(keys::WINDOW)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(col(ui::BG))
            .text_color(col(TEXT))
            .on_action(cx.listener(Self::on_add_files))
            .on_action(cx.listener(Self::on_toggle_options))
            .on_action(cx.listener(Self::on_paste))
            .on_action(cx.listener(Self::on_undo))
            .on_action(cx.listener(Self::on_run))
            .on_action(cx.listener(Self::on_dismiss))
            .on_action(cx.listener(Self::on_zoom_in))
            .on_action(cx.listener(Self::on_zoom_out))
            .on_action(cx.listener(Self::on_zoom_reset))
            .on_action(cx.listener(Self::on_minimize))
            .on_action(cx.listener(Self::on_toggle_size))
            .on_action(cx.listener(Self::on_close))
            .child(self.title(window, cx))
            .child(self.top_bar(cx))
            .child(page)
            .children(self.strip(cx))
            .child(match self.view {
                View::Rename => self.rename_bar(cx).into_any_element(),
                View::Subs => self.subs_bar(window, cx).into_any_element(),
            })
            .children(self.options_panel(window, cx))
            .children(self.edit_modal(cx))
            .children(self.clear_modal(cx))
            .children(ui::field_menu(self.lang(), window, cx));
        Self::take_files(root, cx)
    }
}

impl App {
    /// Aggiunge i file e le cartelle lasciati su `el`. Vale per la finestra e per i riquadri che le stanno sopra.
    pub(super) fn take_files(el: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        let app = cx.entity().downgrade();
        skin::drop_zone(el, move |files, _, cx| {
            app.update(cx, |app, cx| {
                // Come i pulsanti per aggiungere, finché c'è un lavoro in corso il trascinamento non fa niente.
                if app.busy.is_none() {
                    app.add_paths(&files);
                    cx.notify();
                }
            })
            .ok();
        })
    }

    /// Quanto è larga la finestra come la si vede, a zoom 100%: senza l'ombra e il bordo che su Linux le stanno attorno.
    pub(super) fn width(&self, window: &Window) -> f32 {
        let shadow = window_paddings(window);
        let border = match window.window_decorations() {
            Decorations::Client { tiling } if cfg!(target_os = "linux") => {
                [tiling.left, tiling.right]
                    .into_iter()
                    .filter(|t| !t)
                    .count() as f32
            }
            _ => 0.0,
        };
        (f32::from(window.viewport_size().width - shadow.left - shadow.right) - border) / self.zoom
    }

    fn title(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let l = self.lang();
        let labels = skin::TitleLabels {
            minimize: tr(l, "minimize").into(),
            maximize: tr(l, "maximize").into(),
            restore: tr(l, "restore").into(),
            close: tr(l, "close").into(),
        };
        let app = cx.entity().downgrade();
        let bar = skin::title_bar("RenameBot", labels, window, move |window, cx| {
            app.update(cx, |app, _| app.save_config()).ok();
            window.remove_window();
        });
        let size = if window.is_maximized() {
            "restore"
        } else {
            "maximize"
        };
        // Il menu della finestra col tasto destro: su Linux lo mostra il desktop, altrove la libreria non lo apre.
        div()
            .flex_shrink_0()
            .child(bar)
            .when(!cfg!(target_os = "linux"), |s| {
                // Se nessuno prende la pressione del tasto, Windows tiene per sé il rilascio.
                s.on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                    .on_mouse_up(MouseButton::Right, move |e, window, cx| {
                        cx.stop_propagation();
                        NativeMenu::new()
                            .menu(tr(l, "minimize"), Box::new(keys::Minimize))
                            .menu(tr(l, size), Box::new(keys::ToggleSize))
                            .separator()
                            .menu(tr(l, "close"), Box::new(keys::CloseWindow))
                            .show(e.position, window, cx);
                    })
            })
    }

    fn top_bar(&mut self, cx: &mut Context<Self>) -> Div {
        let l = self.lang();
        let idle = self.busy.is_none();
        let kind = if self.show_options {
            Kind::Selected
        } else {
            Kind::Soft
        };
        let place = self.options_button.clone();
        h_flex()
            .flex_shrink_0()
            .px(u(16.0))
            .py(u(12.0))
            .gap(u(8.0))
            .bg(col(PANEL))
            .border_b_1()
            .border_color(col(LINE))
            .child(ui::press(
                ui::pill(
                    "add-files",
                    (Glyph::FilePlus, tr(l, "add_files")),
                    Kind::Soft,
                    15.0,
                    idle,
                ),
                idle,
                Some(tr(l, "tip_add_files").into()),
                cx.listener(|app, _, _, cx| app.pick(Pick::Files, cx)),
            ))
            .child(ui::press(
                ui::pill(
                    "add-folder",
                    (Glyph::FolderPlus, tr(l, "add_folder")),
                    Kind::Soft,
                    15.0,
                    idle,
                ),
                idle,
                Some(tr(l, "tip_add_folder").into()),
                cx.listener(|app, _, _, cx| app.pick(Pick::Folder, cx)),
            ))
            .child(div().flex_1())
            .child(
                div()
                    .relative()
                    .child(ui::press(
                        ui::pill(
                            "options",
                            (Glyph::Settings, tr(l, "options")),
                            kind,
                            15.0,
                            true,
                        )
                        .aria_expanded(self.show_options),
                        true,
                        Some(tr(l, "tip_options").into()),
                        cx.listener(|app, _, _, cx| {
                            app.toggle_options();
                            cx.notify();
                        }),
                    ))
                    .child(
                        canvas(move |b, _, _| place.set(b), |_, _, _, _| {})
                            .absolute()
                            .inset_0(),
                    ),
            )
    }

    /// Le schede e, sotto, la pagina aperta.
    fn page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let body = if self.files.is_empty() {
            self.empty_card(cx).into_any_element()
        } else if self.view == View::Subs {
            self.subs_page(window, cx)
        } else {
            self.rename_page(window, cx)
        };
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            // Il primo pixel del margine in alto è la linea della barra.
            .pt(u(15.0))
            .px(u(16.0))
            .pb(u(16.0))
            .child(self.tabs_row(cx))
            .child(ui::space(18.0))
            .child(div().flex_1().min_h_0().w_full().child(body))
    }

    /// Le schede e, a destra, quanti file ci sono e come svuotare l'elenco.
    fn tabs_row(&mut self, cx: &mut Context<Self>) -> Div {
        let l = self.lang();
        let tabs = [(View::Rename, "tab_rename"), (View::Subs, "tab_subs")];
        let n = self.files.len();
        let idle = self.busy.is_none();
        h_flex()
            .flex_shrink_0()
            .w_full()
            .h(u(ui::row_height(15.0) + 16.0))
            .gap(u(8.0))
            .children(tabs.map(|(view, key)| {
                ui::press(
                    ui::tab(key, tr(l, key), self.view == view),
                    true,
                    None,
                    cx.listener(move |app, _, _, cx| {
                        app.view = view;
                        cx.notify();
                    }),
                )
            }))
            .child(div().flex_1())
            .when(n > 0, |s| {
                s.child(muted(format!("{n} {}", files_word(l, n))))
                    .child(ui::press(
                        ui::button("clear", (Glyph::ListX, tr(l, "clear")), Kind::Soft, idle),
                        idle,
                        None,
                        cx.listener(|app, _, window, cx| app.ask_clear(window, cx)),
                    ))
            })
    }

    /// Svuota l'elenco, o apre la domanda se ci sono dati corretti a mano.
    fn ask_clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.request_clear();
        if self.confirm_clear {
            self.modal_focus.focus(window, cx);
        }
        cx.notify();
    }

    fn empty_card(&mut self, cx: &mut Context<Self>) -> Div {
        let l = self.lang();
        let hovering = cx.has_active_drag();
        let title = if hovering {
            "drop_release"
        } else {
            "drop_title"
        };
        // Sopra la card resta libero il 12% dello spazio.
        v_flex()
            .size_full()
            .child(div().flex_basis(gpui_kit::relative(0.12)).flex_shrink_0())
            .child(
                ui::card(LINE)
                    .when(hovering, |s| s.border_color(col(brand::ACCENT)))
                    .flex_shrink_0()
                    .items_center()
                    .child(ui::space(18.0))
                    .child(ui::empty_icon(hovering))
                    .child(ui::space(14.0))
                    .child(ui::text(tr(l, title), 19.0, ui::STRONG))
                    .child(ui::space(6.0))
                    .child(muted(tr(l, "drop_body")).text_center())
                    .child(ui::space(20.0))
                    .child(
                        h_flex()
                            .h(u(40.0))
                            .gap(u(8.0))
                            .child(ui::press(
                                ui::pill(
                                    "empty-files",
                                    (Glyph::FilePlus, tr(l, "add_files")),
                                    Kind::Primary,
                                    15.0,
                                    true,
                                ),
                                true,
                                None,
                                cx.listener(|app, _, _, cx| app.pick(Pick::Files, cx)),
                            ))
                            .child(ui::press(
                                ui::pill(
                                    "empty-folder",
                                    (Glyph::FolderPlus, tr(l, "add_folder")),
                                    Kind::Soft,
                                    15.0,
                                    true,
                                ),
                                true,
                                None,
                                cx.listener(|app, _, _, cx| app.pick(Pick::Folder, cx)),
                            )),
                    )
                    .child(ui::space(24.0)),
            )
    }

    /// "Annulla: 7 file rinominati · 5 min fa", dall'ultimo lotto del registro.
    fn undo_label(&self) -> Option<String> {
        let l = self.lang();
        let b = self.history.batches.last()?;
        let videos = b.entries.iter().filter(|e| is_video(&e.from)).count();
        let n = if videos > 0 { videos } else { b.entries.len() };
        let verb = match b.entries.first().map(|e| e.action) {
            Some(Action::Copy) => "undo_copied",
            _ => "undo_renamed",
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let secs = now.saturating_sub(b.id) / 1_000_000_000;
        Some(format!(
            "{}: {n} {} {} · {}",
            tr(l, "undo"),
            files_word(l, n),
            tr(l, verb),
            ago(l, secs)
        ))
    }

    /// Barra in basso: a sinistra l'annulla, che dice cosa annulla; a destra l'azione principale.
    fn rename_bar(&mut self, cx: &mut Context<Self>) -> Div {
        let l = self.lang();
        let downloading = self
            .sub_rows
            .iter()
            .any(|r| r.state == SubState::Downloading);
        let idle = self.busy.is_none() && !downloading;
        let ready = self.plan.iter().filter(|i| i.status == Status::Ok).count();
        let undo = self.undo_label();
        let can_undo = idle && undo.is_some();
        let undo = undo.unwrap_or_else(|| tr(l, "undo").to_string());
        let (glyph, verb) = if self.config.action == Action::Move {
            (Glyph::TextCursorInput, "do_rename")
        } else {
            (Glyph::Copy, "do_copy")
        };
        let label = if ready > 0 {
            format!("{} {ready} {}", tr(l, verb), files_word(l, ready))
        } else {
            tr(l, verb).to_string()
        };
        // Dove finiscono i file, sotto gli occhi nel momento in cui si preme.
        let dest = self.config.dest.trim();
        let (summary, whole) = if dest.is_empty() {
            (
                tr(l, "dest_next").to_string(),
                tr(l, "dest_next").to_string(),
            )
        } else {
            (ui::elide_middle(dest, 40), dest.to_string())
        };
        let can_run = idle && ready > 0;
        bottom_bar()
            .child(ui::press(
                ui::pill("undo", (Glyph::Undo2, undo), Kind::Soft, 14.0, can_undo),
                can_undo,
                Some(tr(l, "tip_undo").into()),
                cx.listener(|app, _, _, cx| {
                    app.start_undo();
                    cx.notify();
                }),
            ))
            .child(div().flex_1())
            .child(
                muted(format!("→ {summary}"))
                    .id("where")
                    .mr(u(4.0))
                    .tooltip(ui::tip(whole)),
            )
            // L'azione della finestra sta in basso a destra, dove l'occhio arriva per ultimo.
            .child(ui::press(
                ui::pill("run", (glyph, label), Kind::Primary, 16.0, can_run),
                can_run,
                Some(tr(l, "tip_rename").into()),
                cx.listener(|app, _, _, cx| {
                    app.start_apply();
                    cx.notify();
                }),
            ))
    }

    /// Lavoro in corso, oppure l'esito dell'ultima operazione.
    fn strip(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = self.lang();
        let count =
            |s: &dyn Fn(&SubState) -> bool| self.sub_rows.iter().filter(|r| s(&r.state)).count();
        let searching = count(&|s| *s == SubState::Searching);
        let downloading = count(&|s| *s == SubState::Downloading);
        let work = match self.busy {
            Some(Busy::Applying(done, total)) => Some((
                "working",
                format!("{done}/{total}"),
                Some(done as f32 / total.max(1) as f32),
            )),
            Some(Busy::Undoing) => Some(("undoing", String::new(), None)),
            None if searching > 0 => {
                let n = self.sub_rows.len();
                Some((
                    "subs_searching",
                    format!("{}/{n}", n - searching),
                    Some((n - searching) as f32 / n as f32),
                ))
            }
            None if downloading > 0 => Some(("subs_downloading", format!("{downloading}"), None)),
            None => None,
        };
        let strip = div()
            .flex_shrink_0()
            .w_full()
            .px(u(16.0))
            .py(u(10.0))
            .bg(col(ui::CARD))
            .border_t_1()
            .border_color(col(LINE));
        if let Some((title, detail, fraction)) = work {
            let bar = skin::bar("work", fraction, brand::ACCENT, cx);
            return Some(
                strip
                    .child(
                        ui::row(8.0)
                            .child(ui::text(tr(l, title), 14.0, ui::STRONG))
                            .child(muted(detail)),
                    )
                    .child(ui::space(10.0))
                    .child(bar)
                    .into_any_element(),
            );
        }
        let n = self.notice.as_ref()?;
        let (word, color) = if n.bad {
            ("attention", WARN)
        } else {
            ("done", SUCCESS)
        };
        // Finito un lavoro, i passi dopo sono di solito ricominciare o cercare i sottotitoli.
        let next = !n.bad && !self.files.is_empty();
        let subs = next && n.after_rename && self.view == View::Rename;
        let text = n.text.clone();
        Some(
            strip
                .child(
                    ui::row(8.0)
                        .child(ui::text(tr(l, word), 14.0, color).flex_shrink_0())
                        .child(
                            skin::whole_on_hover(
                                ui::copyable("notice", text.clone(), 13.0, MUTED, Vec::new()),
                                "notice-tip",
                                text,
                                13.0,
                            )
                            .flex_1()
                            .min_w_0()
                            .truncate(),
                        )
                        .when(subs, |s| {
                            s.child(ui::press(
                                ui::button(
                                    "next-subs",
                                    (Glyph::Search, tr(l, "sub_search")),
                                    Kind::Soft,
                                    true,
                                ),
                                true,
                                None,
                                cx.listener(|app, _, _, cx| {
                                    app.view = View::Subs;
                                    // Con lingua e chiave già pronte la ricerca parte subito, con i nomi nuovi.
                                    if app.sub_lang.is_some()
                                        && !app.config.os_api_key.trim().is_empty()
                                    {
                                        app.sub_search();
                                    }
                                    cx.notify();
                                }),
                            ))
                        })
                        .when(next, |s| {
                            s.child(ui::press(
                                ui::button(
                                    "next-clear",
                                    (Glyph::ListX, tr(l, "clear")),
                                    Kind::Soft,
                                    true,
                                ),
                                true,
                                None,
                                cx.listener(|app, _, window, cx| app.ask_clear(window, cx)),
                            ))
                        })
                        .child(ui::close(
                            "dismiss",
                            tr(l, "dismiss"),
                            cx.listener(|app, _, _, cx| {
                                app.notice = None;
                                cx.notify();
                            }),
                        )),
                )
                .into_any_element(),
        )
    }
}

/// La barra in fondo alla finestra, con l'azione principale.
pub(super) fn bottom_bar() -> Div {
    h_flex()
        .flex_shrink_0()
        .w_full()
        .px(u(16.0))
        .py(u(10.0))
        .gap(u(8.0))
        .bg(col(PANEL))
        .border_t_1()
        .border_color(col(LINE))
}

/// Il nome di un file, per i testi.
pub(super) fn name_of(path: &std::path::Path) -> SharedString {
    file_name(path).into()
}

/// Da quanto tempo, in parole: "adesso", "5 min fa", "3 ore fa", "2 giorni fa".
fn ago(l: Lang, secs: u64) -> String {
    let (m, h, d) = (secs / 60, secs / 3600, secs / 86_400);
    if m < 1 {
        tr(l, "ago_now").to_string()
    } else if h < 1 {
        format!("{m} {}", tr(l, "ago_min"))
    } else if h == 1 {
        tr(l, "ago_hour").to_string()
    } else if d < 1 {
        format!("{h} {}", tr(l, "ago_hours"))
    } else if d == 1 {
        tr(l, "ago_day").to_string()
    } else {
        format!("{d} {}", tr(l, "ago_days"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn da_quanto_tempo() {
        let it = |s| ago(Lang::It, s);
        assert_eq!(it(20), "adesso");
        assert_eq!(it(5 * 60), "5 min fa");
        assert_eq!(it(90 * 60), "1 ora fa");
        assert_eq!(it(5 * 3600), "5 ore fa");
        assert_eq!(it(30 * 3600), "1 giorno fa");
        assert_eq!(it(3 * 86_400), "3 giorni fa");
        assert_eq!(ago(Lang::En, 5 * 60), "5 min ago");
    }
}
