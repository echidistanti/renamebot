//! I riquadri che fermano la finestra finché non si risponde: i dati di un file corretti a mano e la conferma
//! prima di svuotare l'elenco.

use super::keys::{self, ApplyEdit};
use super::options::form_row;
use super::window::name_of;
use super::{App, info_from_name};
use crate::icons::Glyph;
use crate::skin;
use crate::ui::{self, DANGER, Kind, muted, u};
use gpui_kit::component::{FocusTrapElement as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, MouseButton, Window, black, div};
use renamebot::i18n::{files_word, tr};
use renamebot::plan::{Formats, PlanItem, Status, build_plan};
use renamebot::template::{Fields, MediaInfo, Template};
use std::path::{Path, PathBuf};

impl App {
    /// Il velo sulla finestra con il riquadro al centro; un clic fuori lo chiude.
    fn veil(
        &self,
        id: &'static str,
        panel: Div,
        dismiss: fn(&mut App),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        Self::take_files(div().id((id, 0usize)), cx)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(black().opacity(100.0 / 255.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, _, window, cx| {
                    dismiss(app);
                    app.release_focus(window, cx);
                    cx.notify();
                }),
            )
            .child(
                panel
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .focus_trap(id, &self.modal_focus),
            )
            .into_any_element()
    }

    /// Apre il riquadro di correzione con i dati che il file ha adesso.
    pub(super) fn open_editor(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mask = self.compile_mask().ok().flatten();
        let info = Self::resolve_info(
            mask.as_ref(),
            self.config.online,
            &self.groups,
            &self.overrides,
            &path,
        )
        .or_else(|| info_from_name(None, &path))
        .unwrap_or_default();
        let f = Fields::from_info(&info);
        for (input, text) in self.inputs.edit.iter().zip([f.n, f.y, f.s, f.e, f.t]) {
            input.update(cx, |s, cx| s.set_value(text, window, cx));
        }
        self.editing = Some(path);
        self.modal_focus.focus(window, cx);
        cx.notify();
    }

    /// I dati scritti nel riquadro, o quale campo non va.
    fn typed_info(&self, cx: &Context<Self>) -> Result<MediaInfo, &'static str> {
        let [n, y, s, e, t] = self
            .inputs
            .edit
            .each_ref()
            .map(|i| i.read(cx).value().to_string());
        Fields { n, y, s, e, t }.parse()
    }

    fn on_apply_edit(&mut self, _: &ApplyEdit, window: &mut Window, cx: &mut Context<Self>) {
        self.apply_edit(window, cx);
    }

    fn apply_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(info) = self.typed_info(cx) else {
            return;
        };
        if let Some(path) = self.editing.take() {
            self.overrides.insert(path, info);
            self.revision += 1;
            self.release_focus(window, cx);
            cx.notify();
        }
    }

    /// Il nome che risulterà da quei dati, con le stesse regole dell'anteprima.
    fn edited_name(&self, path: &Path, info: &MediaInfo) -> Option<(Option<String>, Status)> {
        let e = Template::parse(&self.config.fmt_episode).ok()?;
        let m = Template::parse(&self.config.fmt_movie).ok()?;
        let dest = self.config.dest.trim();
        let dest = (!dest.is_empty()).then(|| PathBuf::from(dest));
        let item: PlanItem = build_plan(
            &[path.to_path_buf()],
            &Formats {
                episode: &e,
                movie: &m,
            },
            dest.as_deref(),
            &|_| Some(info.clone()),
        )
        .pop()?;
        let shown = item.target.as_ref().map(|t| {
            let base = item.source.parent();
            base.and_then(|b| t.strip_prefix(b).ok())
                .unwrap_or(t)
                .display()
                .to_string()
        });
        Some((shown, item.status))
    }

    /// Riquadro per correggere a mano i dati di un file, con il nome che ne risulterà.
    pub(super) fn edit_modal(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = self.lang();
        let path = self.editing.clone()?;
        let parsed = self.typed_info(cx);
        let ok = parsed.is_ok();
        let preview = parsed
            .as_ref()
            .ok()
            .and_then(|info| self.edited_name(&path, info));
        let bad = parsed.err().map(|field| match field {
            "y" => "f_y",
            "s" => "f_s",
            _ => "f_e",
        });
        let fields = [
            ("f_n", 340.0),
            ("f_y", 90.0),
            ("f_s", 90.0),
            ("f_e", 90.0),
            ("f_t", 340.0),
        ];
        let rows = fields
            .iter()
            .zip(&self.inputs.edit)
            .map(|((key, width), input)| {
                form_row(
                    muted(tr(l, key)),
                    ui::field(input, tr(l, key), false).w(u(*width)),
                )
            });
        // L'altezza con il nome che ne risulterà: resta la stessa quando al suo posto c'è un errore.
        let lines: f32 = [15.5, 13.0, 12.0, 13.0]
            .into_iter()
            .map(ui::row_height)
            .sum();
        let panel = ui::floating(540.0)
            .min_h(u(lines + 370.0))
            .key_context(keys::EDIT)
            .on_action(cx.listener(Self::on_apply_edit))
            .child(ui::heading(tr(l, "edit_title")))
            .child(ui::space(6.0))
            .child(
                skin::whole_on_hover(muted(name_of(&path)), "edit-file", name_of(&path), 13.0)
                    .truncate(),
            )
            .child(ui::space(6.0))
            .child(ui::text(tr(l, "edit_help"), 12.0, ui::MUTED))
            .child(ui::space(14.0))
            .child(v_flex().gap(u(10.0)).children(rows))
            .when_some(bad, |s, key| {
                s.child(ui::space(6.0)).child(ui::text(
                    format!("{}: {}", tr(l, key), tr(l, "f_invalid")),
                    13.0,
                    DANGER,
                ))
            })
            .child(ui::space(14.0))
            .child(ui::separator())
            .child(ui::space(10.0))
            .child(muted(tr(l, "f_result")))
            .when_some(preview, |s, (shown, status)| {
                let (state, color, hint, _) = self.status_look(&status);
                let result = shown.unwrap_or_else(|| "—".into());
                s.child(ui::space(6.0)).child(
                    ui::row(8.0)
                        .child(
                            ui::chip(state, color)
                                .id("edit-state")
                                .tooltip(ui::tip(tr(l, hint))),
                        )
                        .child(
                            skin::whole_on_hover(
                                ui::copyable("edit-result", result.clone(), 14.0, ui::TEXT, vec![]),
                                "edit-result-tip",
                                result,
                                14.0,
                            )
                            .flex_1()
                            .min_w_0()
                            .truncate(),
                        ),
                )
            })
            .child(ui::space(20.0))
            .child(
                // Letti da sinistra: Ripristina, Annulla, Applica.
                buttons()
                    .flex_grow(1.0)
                    .when(self.overrides.contains_key(&path), |s| {
                        s.child(ui::press(
                            ui::button(
                                "reset",
                                (Glyph::RotateCcw, tr(l, "reset")),
                                Kind::Ghost,
                                true,
                            ),
                            true,
                            None,
                            cx.listener(|app, _, window, cx| {
                                if let Some(path) = app.editing.take() {
                                    app.overrides.remove(&path);
                                    app.revision += 1;
                                }
                                app.release_focus(window, cx);
                                cx.notify();
                            }),
                        ))
                    })
                    .child(ui::press(
                        ui::button("cancel-edit", tr(l, "cancel"), Kind::Soft, true),
                        true,
                        None,
                        cx.listener(|app, _, window, cx| {
                            app.editing = None;
                            app.release_focus(window, cx);
                            cx.notify();
                        }),
                    ))
                    .child(ui::press(
                        ui::button(
                            "apply-edit",
                            (Glyph::Check, tr(l, "apply_edit")),
                            Kind::Primary,
                            ok,
                        ),
                        ok,
                        None,
                        cx.listener(|app, _, window, cx| app.apply_edit(window, cx)),
                    )),
            );
        Some(self.veil("edit", panel, |app| app.editing = None, cx))
    }

    /// La conferma di "Svuota elenco" quando ci sono dati corretti a mano.
    pub(super) fn clear_modal(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.confirm_clear {
            return None;
        }
        let l = self.lang();
        let n = self.overrides.len();
        let panel = ui::floating(420.0)
            .child(ui::heading(tr(l, "clear_title")))
            .child(ui::space(10.0))
            .child(muted(format!(
                "{} {n} {} {}",
                tr(l, "clear_body_a"),
                files_word(l, n),
                tr(l, "clear_body_b")
            )))
            .child(ui::space(20.0))
            .child(
                // Annulla per primo: la Tab lo incontra prima di Svuota.
                buttons()
                    .child(ui::press(
                        ui::button("cancel-clear", tr(l, "cancel"), Kind::Soft, true),
                        true,
                        None,
                        cx.listener(|app, _, window, cx| {
                            app.confirm_clear = false;
                            app.release_focus(window, cx);
                            cx.notify();
                        }),
                    ))
                    .child(ui::press(
                        ui::button(
                            "confirm-clear",
                            (Glyph::ListX, tr(l, "clear")),
                            Kind::Primary,
                            true,
                        ),
                        true,
                        None,
                        cx.listener(|app, _, window, cx| {
                            app.confirm_clear = false;
                            app.clear_all();
                            app.release_focus(window, cx);
                            cx.notify();
                        }),
                    )),
            );
        Some(self.veil("clear-list", panel, |app| app.confirm_clear = false, cx))
    }
}

/// I pulsanti in fondo a un riquadro, a destra. Su di loro Invio preme il pulsante, non applica.
fn buttons() -> Div {
    h_flex()
        .key_context(keys::BUTTONS)
        .w_full()
        .min_h(u(30.0))
        .justify_end()
        .gap(u(8.0))
}
