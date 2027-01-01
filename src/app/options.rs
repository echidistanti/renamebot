//! Le opzioni: un pannello sopra la finestra, sotto il suo pulsante, così il resto non si sposta. Ogni modifica si
//! salva subito; si chiude con ✕, Esc, Ctrl+, o un clic fuori.

use super::App;
use super::side::chosen;
use crate::skin;
use crate::ui::{self, Entry, MUTED, STRONG, muted, u};
use gpui_kit::component::input::InputState;
use gpui_kit::component::{GlobalState, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, BoxShadow, Context, Div, Entity, MouseDownEvent, Window, black, div, px,
};
use renamebot::config::Provider;
use renamebot::i18n::{Lang, tr};
use renamebot::look::Mode;
use renamebot::metadata;

/// Le due colonne delle opzioni: le etichette, e lo spazio prima dei campi.
const LABELS: f32 = 150.0;
const GAP: f32 = 18.0;

/// Una riga: l'etichetta e il suo campo.
pub(super) fn form_row(label: Div, field: impl IntoElement) -> Div {
    h_flex()
        .w_full()
        .min_h(u(30.0))
        .gap(u(GAP))
        .child(label.w(u(LABELS)).flex_shrink_0())
        .child(field)
}

fn fine(text: &'static str) -> Div {
    ui::text(text, 12.0, MUTED)
}

/// Una linea fra due gruppi di opzioni.
fn rule(card: Div) -> Div {
    card.child(ui::space(16.0))
        .child(ui::separator())
        .child(ui::space(10.0))
}

impl App {
    pub(super) fn options_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.show_options {
            return None;
        }
        let l = self.lang();
        let key = |state: &Entity<InputState>, label: &'static str, secret: bool| {
            form_row(
                muted(tr(l, label)),
                ui::field(state, tr(l, label), secret).w(u(300.0)),
            )
        };
        let meta = [("it", "Italiano"), ("en", "English")];
        let fallback = metadata::series_provider(&self.config) != self.config.provider;

        let ui_lang = ui::combo(
            "ui-lang",
            tr(l, "ui_lang"),
            l.name(),
            Lang::ALL
                .into_iter()
                .map(|x| Entry::choice(x.name(), x == l))
                .collect(),
            self.zoom,
            chosen(cx.entity().downgrade(), |app, n, window, cx| {
                app.config.ui_lang = Lang::ALL[n];
                app.save_config();
                app.apply_language(window, cx);
            }),
            window,
            cx,
        );
        let mode = ui::segmented(
            "mode",
            &[
                tr(l, "mode_system"),
                tr(l, "mode_light"),
                tr(l, "mode_dark"),
            ],
            Mode::ALL
                .iter()
                .position(|m| *m == self.config.mode)
                .unwrap_or(0),
            chosen(cx.entity().downgrade(), |app, n, _, cx| {
                app.config.mode = Mode::ALL[n];
                app.save_config();
                app.dress(cx);
            }),
        );
        let app = cx.entity().downgrade();
        let accent = skin::swatches(
            "accent",
            tr(l, "accents").split(' '),
            self.config.accent,
            move |accent, _, cx| {
                app.update(cx, |app, cx| {
                    app.config.accent = accent;
                    app.save_config();
                    app.dress(cx);
                })
                .ok();
            },
        );
        let provider = ui::combo(
            "provider",
            tr(l, "provider"),
            self.config.provider.name(),
            Provider::ALL
                .into_iter()
                .map(|p| Entry::choice(p.name(), p == self.config.provider))
                .collect(),
            self.zoom,
            chosen(cx.entity().downgrade(), |app, n, _, _| {
                app.config.provider = Provider::ALL[n];
                app.save_config();
            }),
            window,
            cx,
        );
        let titles = meta
            .iter()
            .position(|(code, _)| *code == self.config.meta_lang)
            .unwrap_or(0);
        let meta_lang = ui::combo(
            "meta-lang",
            tr(l, "meta_lang"),
            meta[titles].1,
            meta.iter()
                .enumerate()
                .map(|(i, (_, name))| Entry::choice(*name, i == titles))
                .collect(),
            self.zoom,
            chosen(cx.entity().downgrade(), move |app, n, _, _| {
                app.config.meta_lang = meta[n].0.to_string();
                app.save_config();
            }),
            window,
            cx,
        );

        let mut card = ui::floating(520.0)
            .child(
                ui::row(8.0)
                    .child(ui::heading(tr(l, "options")).flex_1())
                    .child(ui::close(
                        "close-options",
                        tr(l, "close"),
                        cx.listener(|app, _, window, cx| {
                            app.close_options();
                            app.release_focus(window, cx);
                            cx.notify();
                        }),
                    )),
            )
            .child(ui::space(12.0))
            .child(
                v_flex()
                    .gap(u(10.0))
                    .child(form_row(muted(tr(l, "ui_lang")), ui_lang.w(u(220.0))))
                    .child(form_row(muted(tr(l, "mode")), mode))
                    .child(form_row(muted(tr(l, "accent")), accent))
                    .child(form_row(muted(tr(l, "provider")), provider.w(u(220.0))))
                    .when(fallback, |s| {
                        s.child(form_row(div(), fine(tr(l, "provider_fallback"))))
                    })
                    .child(form_row(muted(tr(l, "meta_lang")), meta_lang.w(u(220.0))))
                    .child(form_row(
                        muted(tr(l, "tmdb_key")),
                        v_flex()
                            .gap(u(6.0))
                            .child(
                                ui::field(&self.inputs.tmdb_key, tr(l, "tmdb_key"), true)
                                    .w(u(300.0)),
                            )
                            .child(fine(tr(l, "tmdb_help"))),
                    )),
            );
        card = rule(card)
            .child(ui::text(tr(l, "os_title"), 14.5, STRONG))
            .child(ui::space(6.0))
            .child(fine(tr(l, "os_help")))
            .child(ui::space(10.0))
            .child(
                v_flex()
                    .gap(u(10.0))
                    .child(key(&self.inputs.os_key, "os_key", true))
                    .child(key(&self.inputs.os_user, "os_user", false))
                    .child(key(&self.inputs.os_pass, "os_pass", true)),
            );
        // Le attribuzioni che TMDB e TVmaze chiedono di mostrare nel programma.
        card = rule(card)
            .child(ui::text(
                format!(
                    "{} · RenameBot {}",
                    tr(l, "about"),
                    env!("CARGO_PKG_VERSION")
                ),
                14.5,
                STRONG,
            ))
            .child(ui::space(6.0))
            .child(fine(tr(l, "about_text")))
            .child(ui::space(6.0))
            .child(fine(
                "This product uses the TMDB API but is not endorsed or certified by TMDB.",
            ))
            .child(ui::space(6.0))
            .child(fine(tr(l, "about_tvmaze")));

        let panel = Self::take_files(card.id("options-panel"), cx)
            .flex_shrink_0()
            // In una finestra bassa il pannello la riempie, e il resto si raggiunge scorrendo.
            .max_h_full()
            .overflow_y_scroll()
            .occlude()
            .shadow(vec![
                BoxShadow::new(
                    px(0.0),
                    px(6.0),
                    black().opacity(if skin::is_dark() { 0.5 } else { 0.25 }),
                )
                .blur_radius(px(24.0)),
            ])
            .on_mouse_down_out(cx.listener(|app, e: &MouseDownEvent, _, cx| {
                // Non quando il clic riguarda un menu aperto, che sta sopra il pannello, né quando è sul pulsante
                // Options: quello apre o chiude da sé, e contandolo anche qui il pannello si riaprirebbe.
                let menu = GlobalState::is_in_deferred_context(cx);
                if !menu && !app.options_button.get().contains(&e.position) {
                    app.close_options();
                    cx.notify();
                }
            }));
        // Sotto il pulsante Options; se la finestra è bassa sale quanto basta a starci tutto.
        Some(
            v_flex()
                .absolute()
                .inset_0()
                .items_end()
                .pr(u(16.0))
                .child(div().min_h_0().flex_shrink(1.0).h(u(34.0 + 62.0)))
                .child(panel)
                .into_any_element(),
        )
    }
}
