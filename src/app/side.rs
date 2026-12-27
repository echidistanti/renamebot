//! La scheda Rinomina e la sua colonna di sinistra, nell'ordine del lavoro: cosa sono i file, come chiamarli, dove
//! metterli.

use super::{App, GroupState, Pick, is_setup_error};
use crate::icons::Glyph;
use crate::skin;
use crate::ui::{self, Entry, Icon, Kind, LINE, MUTED, STRONG, TEXT, col, muted, u};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Sizable as _, h_flex, spinner::Spinner, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, WeakEntity, Window, div, px};
use renamebot::config::{Preset, builtin_presets};
use renamebot::error::Error;
use renamebot::i18n::tr;
use renamebot::ops::Action;

/// Larghezza della colonna di sinistra, quando le parole ci stanno.
const SIDE: f32 = 360.0;
/// Margine e contorno di una card, sui due lati.
pub(super) const CARD_EDGES: f32 = 30.0;

/// Il rientro di ciò che sta in una sezione aperta.
const INDENT: f32 = 18.0;

/// Cosa si può scrivere in un formato: il codice e la sua spiegazione.
const PLACEHOLDERS: [(&str, &str); 11] = [
    ("{n}", "ph_n"),
    ("{y}", "ph_y"),
    ("{s} {e}", "ph_se"),
    ("{s00} {e00}", "ph_se00"),
    ("{s00e00}", "ph_s00e00"),
    ("{sxe}", "ph_sxe"),
    ("{t}", "ph_t"),
    ("/", "ph_slash"),
    ("|upper |lower |title", "ph_case"),
    ("|default:testo", "ph_default"),
    ("|prefix:… |suffix:…", "ph_affix"),
];
/// Lo spazio fra il codice e la spiegazione.
const PH_GAP: f32 = 12.0;

/// Riporta alla finestra la voce scelta in un menu o in un gruppo di scelte.
pub(super) fn chosen<F>(
    app: WeakEntity<App>,
    f: F,
) -> impl Fn(usize, &mut Window, &mut gpui_kit::App) + 'static
where
    F: Fn(&mut App, usize, &mut Window, &mut Context<App>) + 'static,
{
    move |n, window, cx| {
        app.update(cx, |app, cx| {
            f(app, n, window, cx);
            cx.notify();
        })
        .ok();
    }
}

fn spinner(zoom: f32) -> Spinner {
    Spinner::new().color(col(MUTED)).with_size(px(14.0 * zoom))
}

fn failure(text: impl Into<gpui_kit::SharedString>) -> Div {
    ui::text(text, 13.0, ui::DANGER)
}

impl App {
    pub(super) fn rename_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let room = self.width(window) - 32.0;
        if room >= 900.0 {
            const GAP: f32 = 12.0;
            // La colonna si allarga solo se i pulsanti dei preset, nella lingua scelta, o i segnaposto aperti non ci
            // stanno.
            let side = (self.preset_row_width(GAP, window, cx) + CARD_EDGES)
                .max(self.placeholders_width(window, cx))
                .max(SIDE);
            let cards = v_flex()
                .w_full()
                .gap(u(18.0))
                .child(self.recognition_card(GAP, window, cx).w(u(SIDE)))
                .child(self.format_card(GAP, SIDE, window, cx))
                .child(self.dest_card(GAP, side, window, cx));
            let preview = self.preview_card(room - side - GAP, GAP, window, cx);
            h_flex()
                .size_full()
                .items_start()
                .gap(u(GAP))
                .child(
                    div()
                        .relative()
                        .flex_shrink_0()
                        .w(u(side))
                        .h_full()
                        .child(
                            div()
                                .id("side")
                                .size_full()
                                .overflow_y_scroll()
                                .track_scroll(&self.side_scroll)
                                .child(cards),
                        )
                        .child(ui::edges(&self.side_scroll, ui::BG))
                        .vertical_scrollbar(&self.side_scroll),
                )
                .child(div().flex_1().min_w_0().h_full().child(preview))
                .into_any_element()
        } else {
            // Con la finestra stretta (o molto ingrandita) le card stanno una sotto l'altra.
            const GAP: f32 = 8.0;
            let cards = v_flex()
                .w_full()
                .gap(u(18.0))
                .child(self.recognition_card(GAP, window, cx))
                .child(self.format_card(GAP, room, window, cx))
                .child(self.dest_card(GAP, room, window, cx))
                .child(
                    div()
                        .w_full()
                        .h(u(420.0))
                        .child(self.preview_card(room, GAP, window, cx)),
                );
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .id("narrow")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.side_scroll)
                        .child(cards),
                )
                .child(ui::edges(&self.side_scroll, ui::BG))
                .vertical_scrollbar(&self.side_scroll)
                .into_any_element()
        }
    }

    /// Riconoscimento: dati online, titoli trovati e, per i nomi insoliti, la maschera.
    fn recognition_card(&mut self, gap: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let l = self.lang();
        let online = self.config.online;
        let can_search = !self.files.is_empty();
        let mut card = ui::card(LINE)
            .child(
                ui::row(gap)
                    .child(ui::heading(tr(l, "card_reading")).flex_1())
                    .when(online, |s| {
                        s.child(ui::press(
                            ui::button(
                                "search-again",
                                (Glyph::RotateCw, tr(l, "search_again")),
                                Kind::Ghost,
                                can_search,
                            ),
                            can_search,
                            None,
                            cx.listener(|app, _, _, cx| {
                                app.start_search();
                                cx.notify();
                            }),
                        ))
                    }),
            )
            .child(ui::space(8.0))
            .child(h_flex().child(ui::press(
                ui::checkbox("online", tr(l, "online"), tr(l, "online"), STRONG, online),
                true,
                Some(tr(l, "online_help").into()),
                cx.listener(|app, _, _, cx| {
                    app.config.online = !app.config.online;
                    app.revision += 1;
                    app.save_config();
                    app.after_add();
                    cx.notify();
                }),
            )));
        let mut after = 6.0;
        if online {
            (card, after) = self.groups_ui(card, gap, window, cx);
        }
        // La maschera serve solo ai nomi che il riconoscimento automatico non capisce:
        // chiusa finché è vuota, e il titolo dice quale maschera è attiva.
        let mask = self.config.mask.trim();
        let header = if mask.is_empty() {
            tr(l, "mask_section").to_string()
        } else {
            format!("{}: {mask}", tr(l, "mask"))
        };
        let open = self.mask_open || self.mask_error.is_some();
        card.child(ui::space(after + 8.0))
            .child(ui::separator())
            .child(ui::space(6.0))
            .child(ui::section(
                "mask-section",
                header,
                13.5,
                TEXT,
                open,
                cx.listener(|app, _, _, cx| {
                    app.mask_open = !app.mask_open;
                    cx.notify();
                }),
            ))
            .when(open, |s| {
                let field = ui::field(&self.inputs.mask, tr(l, "mask"), false);
                // Finché è vuoto mostra un esempio, scritto come il resto della finestra.
                let field = if self.config.mask.is_empty() {
                    field
                } else {
                    ui::mono_field(field)
                };
                s.child(ui::space(6.0)).child(
                    ui::section_body()
                        .child(muted(tr(l, "mask")))
                        .child(field.w_full())
                        .child(muted(tr(l, "mask_help"))),
                )
            })
            .when_some(self.mask_error.clone(), |s, e| {
                s.child(ui::space(6.0)).child(failure(e))
            })
    }

    /// Un gruppo per titolo. Con dei risultati basta la tendina, perché il titolo trovato è già
    /// scritto lì; senza, si vede il titolo cercato. La matita cerca con un titolo diverso.
    /// Restituisce anche lo spazio da lasciare prima di ciò che segue.
    fn groups_ui(
        &mut self,
        mut card: Div,
        gap: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Div, f32) {
        let l = self.lang();
        // Un errore che vale per tutti (la chiave) si scrive una volta sola, non sotto ogni titolo.
        let setup = self.groups.iter().find_map(|g| match &g.state {
            GroupState::Failed(e) if is_setup_error(e) => Some(e.localized(l)),
            _ => None,
        });
        if let Some(e) = setup {
            card = card.child(ui::space(6.0)).child(failure(e));
        }
        let mut before = 6.0;
        for (gi, g) in self.groups.iter().enumerate() {
            let loading = g.state == GroupState::Loading;
            let editing = self.query_edit.as_deref() == Some(g.spec.key.as_str());
            let pencil = |cx: &mut Context<Self>| {
                let (key, query) = (g.spec.key.clone(), g.spec.query.clone());
                ui::icon_button(
                    ("query-edit", gi),
                    Icon::Pencil,
                    false,
                    24.0,
                    tr(l, "query_edit"),
                    cx.listener(move |app, _, window, cx| {
                        app.query_edit = Some(key.clone());
                        app.inputs.query.update(cx, |s, cx| {
                            s.set_value(query.clone(), window, cx);
                            s.focus(window, cx);
                        });
                        cx.notify();
                    }),
                )
            };
            card = card.child(ui::space(before + 6.0));
            before = 6.0;
            let mut started = false;
            if editing {
                started = true;
                before = 10.0;
                card = card.child(
                    ui::row(gap)
                        .child(
                            ui::field(&self.inputs.query, tr(l, "query_hint"), false)
                                .flex_1()
                                .min_w(u(60.0)),
                        )
                        .child(ui::press(
                            ui::button(
                                "query-go",
                                (Glyph::Search, tr(l, "search")),
                                Kind::Primary,
                                true,
                            ),
                            true,
                            None,
                            cx.listener(|app, _, window, cx| app.search_typed(window, cx)),
                        ))
                        .child(ui::close(
                            "query-cancel",
                            tr(l, "cancel"),
                            cx.listener(|app, _, window, cx| {
                                app.query_edit = None;
                                app.release_focus(window, cx);
                                cx.notify();
                            }),
                        )),
                );
            } else if g.candidates.is_empty() {
                started = true;
                card = card.child(
                    ui::row(gap)
                        .when(loading, |s| s.child(spinner(self.zoom)))
                        .child(
                            skin::whole_on_hover(
                                ui::text(g.spec.query.clone(), 14.5, STRONG),
                                "query-tip",
                                g.spec.query.clone(),
                                14.5,
                            )
                            .flex_1()
                            .min_w_0()
                            .truncate(),
                        )
                        .child(pencil(cx)),
                );
            }
            if let GroupState::Failed(e) = &g.state
                && !is_setup_error(e)
            {
                let mut text = e.localized(l);
                if *e == Error::NoResults {
                    text = format!("{text}: {}", tr(l, "fix_query"));
                }
                card = card
                    .when(started, |s| s.child(ui::space(before)))
                    .child(failure(text));
                started = true;
                before = 6.0;
            }
            if let Some(current) = g.candidates.get(g.selected) {
                let entries = g
                    .candidates
                    .iter()
                    .enumerate()
                    .map(|(i, c)| Entry::choice(c.label(), i == g.selected))
                    .collect();
                let combo = ui::combo(
                    ("candidate", gi),
                    g.spec.query.clone(),
                    current.label(),
                    entries,
                    self.zoom,
                    chosen(cx.entity().downgrade(), move |app, n, _, _| {
                        if app
                            .groups
                            .get(gi)
                            .is_some_and(|g| g.selected != n && n < g.candidates.len())
                        {
                            app.select_candidate(gi, n);
                        }
                    }),
                    window,
                    cx,
                );
                card = card.when(started, |s| s.child(ui::space(before))).child(
                    ui::row(gap)
                        .child(combo.flex_1().min_w(u(60.0)))
                        .when(loading, |s| s.child(spinner(self.zoom)))
                        .child(pencil(cx)),
                );
                before = 6.0;
            }
        }
        (card, before)
    }

    /// Cerca il gruppo aperto con il titolo scritto nel campo.
    pub(super) fn search_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.query_edit.clone() else {
            return;
        };
        let query = self.inputs.query.read(cx).value();
        self.search_group(&key, &query);
        if self.query_edit.is_none() {
            self.release_focus(window, cx);
        }
        cx.notify();
    }

    /// Quale preset è in uso, fra quelli integrati e quelli salvati.
    fn current_preset(&self, presets: &[Preset]) -> Option<usize> {
        presets
            .iter()
            .position(|p| p.episode == self.config.fmt_episode && p.movie == self.config.fmt_movie)
    }

    /// Il preset in uso è uno di quelli salvati dall'utente: si può eliminare.
    fn own_preset(&self) -> Option<usize> {
        let builtin = builtin_presets().len();
        self.current_preset(&self.presets())?.checked_sub(builtin)
    }

    /// Quanto è larga la riga dei preset, che non va a capo.
    fn preset_row_width(&self, gap: f32, window: &Window, cx: &Context<Self>) -> f32 {
        let l = self.lang();
        let mut width = ui::text_width(tr(l, "preset"), 13.0, window, cx)
            + gap
            + 150.0
            + gap
            + ui::pill_width((Glyph::SavePen, tr(l, "preset_save_as")), 14.0, window, cx);
        if self.own_preset().is_some() {
            width += gap + ui::pill_width((Glyph::Trash, tr(l, "preset_delete")), 14.0, window, cx);
        }
        width.ceil()
    }

    /// I campi dei formati sono in vista: li ha aperti l'utente, o ce n'è uno da correggere.
    fn formats_shown(&self) -> bool {
        self.formats_open || self.format_error.is_some()
    }

    /// Quanto è larga la card con i segnaposto aperti, che non vanno a capo; 0 se sono chiusi.
    fn placeholders_width(&self, window: &Window, cx: &Context<Self>) -> f32 {
        if !self.placeholders_open || !self.formats_shown() {
            return 0.0;
        }
        let l = self.lang();
        let widest = |widths: [f32; 11]| widths.into_iter().fold(0.0, f32::max);
        let codes = widest(PLACEHOLDERS.map(|(code, _)| ui::code_width(code)));
        let words =
            widest(PLACEHOLDERS.map(|(_, key)| ui::text_width(tr(l, key), 13.0, window, cx)));
        (CARD_EDGES + 2.0 * INDENT + codes + PH_GAP + words).ceil()
    }

    /// Formato dei nomi: il preset in vista, i modelli da aprire solo per cambiarli. I campi stanno in una card larga
    /// `width`, anche quando i segnaposto la allargano.
    fn format_card(
        &mut self,
        gap: f32,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let l = self.lang();
        let presets = self.presets();
        let current = self.current_preset(&presets);
        let own = self.own_preset();
        let name = current.map_or(tr(l, "preset_custom").to_string(), |i| {
            presets[i].name.clone()
        });
        let entries = presets
            .iter()
            .enumerate()
            .map(|(i, p)| Entry::choice(p.name.clone(), Some(i) == current))
            .collect();
        let combo = ui::combo(
            "preset",
            tr(l, "preset"),
            name,
            entries,
            self.zoom,
            chosen(cx.entity().downgrade(), move |app, n, window, cx| {
                if let Some(p) = app.presets().get(n) {
                    app.use_formats(p.episode.clone(), p.movie.clone(), window, cx);
                }
            }),
            window,
            cx,
        );
        let open = self.formats_shown();
        let area = width - CARD_EDGES - INDENT;
        ui::card(LINE)
            .child(ui::heading(tr(l, "card_format")))
            .child(ui::space(10.0))
            .child(
                ui::row(gap)
                    .child(muted(tr(l, "preset")).flex_shrink_0())
                    .child(combo.w(u(150.0)).flex_shrink_0())
                    .child(ui::press(
                        ui::button(
                            "save-as",
                            (Glyph::SavePen, tr(l, "preset_save_as")),
                            Kind::Soft,
                            true,
                        ),
                        true,
                        None,
                        cx.listener(|app, _, window, cx| app.name_preset(window, cx)),
                    ))
                    .when_some(own, |s, i| {
                        s.child(ui::press(
                            ui::button(
                                "delete-preset",
                                (Glyph::Trash, tr(l, "preset_delete")),
                                Kind::Ghost,
                                true,
                            ),
                            true,
                            None,
                            cx.listener(move |app, _, _, cx| {
                                if i < app.config.presets.len() {
                                    app.config.presets.remove(i);
                                    app.save_config();
                                }
                                cx.notify();
                            }),
                        ))
                    }),
            )
            .when(self.saving_preset, |s| {
                let ok = !self.inputs.preset.read(cx).value().trim().is_empty();
                s.child(ui::space(6.0)).child(
                    ui::row(gap)
                        .child(
                            ui::field(&self.inputs.preset, tr(l, "preset_name"), false).w(u(170.0)),
                        )
                        .child(ui::press(
                            ui::button(
                                "save-preset",
                                (Glyph::Save, tr(l, "save")),
                                Kind::Primary,
                                ok,
                            ),
                            ok,
                            None,
                            cx.listener(|app, _, window, cx| app.save_preset(window, cx)),
                        ))
                        .child(ui::close(
                            "cancel-preset",
                            tr(l, "cancel"),
                            cx.listener(|app, _, window, cx| {
                                app.saving_preset = false;
                                app.release_focus(window, cx);
                                cx.notify();
                            }),
                        )),
                )
            })
            .child(ui::space(8.0))
            .child(ui::section(
                "formats-section",
                tr(l, "fmt_custom"),
                13.5,
                TEXT,
                open,
                cx.listener(|app, _, _, cx| {
                    app.formats_open = !app.formats_open;
                    cx.notify();
                }),
            ))
            .when(open, |s| {
                s.child(ui::space(6.0)).child(
                    ui::section_body()
                        .child(muted(tr(l, "fmt_episode")))
                        .child(ui::mono_area(
                            &self.inputs.episode,
                            tr(l, "fmt_episode"),
                            area,
                            cx,
                        ))
                        .child(muted(tr(l, "fmt_movie")))
                        .child(ui::mono_area(
                            &self.inputs.movie,
                            tr(l, "fmt_movie"),
                            area,
                            cx,
                        ))
                        .child(self.placeholders(cx).mt(u(4.0))),
                )
            })
            .when_some(self.format_error.clone(), |s, e| {
                s.child(ui::space(6.0))
                    .child(failure(format!("{}: {e}", tr(l, "errors"))))
            })
    }

    /// Cosa si può scrivere in un formato.
    fn placeholders(&self, cx: &mut Context<Self>) -> Div {
        let l = self.lang();
        let open = self.placeholders_open;
        v_flex()
            .w_full()
            .child(ui::section(
                "placeholders",
                tr(l, "placeholders"),
                13.0,
                MUTED,
                open,
                cx.listener(|app, _, _, cx| {
                    app.placeholders_open = !app.placeholders_open;
                    cx.notify();
                }),
            ))
            .when(open, |s| {
                let cell = || h_flex().min_h(u(30.0));
                s.child(ui::space(6.0)).child(
                    ui::section_body().child(
                        h_flex()
                            .w_full()
                            .gap(u(PH_GAP))
                            .child(v_flex().flex_shrink_0().gap(u(4.0)).children(
                                PLACEHOLDERS.map(|(code, _)| cell().child(ui::code(code))),
                            ))
                            .child(v_flex().flex_1().min_w_0().gap(u(4.0)).children(
                                PLACEHOLDERS.map(|(_, key)| {
                                    cell().child(muted(tr(l, key)).whitespace_nowrap())
                                }),
                            )),
                    ),
                )
            })
    }

    /// Mette nei campi e nelle impostazioni i formati di un preset.
    fn use_formats(
        &mut self,
        episode: String,
        movie: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for (input, text) in [
            (&self.inputs.episode, &episode),
            (&self.inputs.movie, &movie),
        ] {
            input.update(cx, |s, cx| s.set_value(text.clone(), window, cx));
        }
        self.config.fmt_episode = episode;
        self.config.fmt_movie = movie;
    }

    /// Apre il campo per il nome del preset, già scritto se quello in uso è dell'utente.
    fn name_preset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .own_preset()
            .and_then(|i| self.config.presets.get(i))
            .map(|p| p.name.clone())
            .unwrap_or_default();
        self.saving_preset = true;
        self.inputs.preset.update(cx, |s, cx| {
            s.set_value(name, window, cx);
            s.focus(window, cx);
        });
        cx.notify();
    }

    pub(super) fn save_preset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.inputs.preset.read(cx).value().trim().to_string();
        if name.is_empty() {
            return;
        }
        self.config.upsert_preset(Preset {
            name,
            episode: self.config.fmt_episode.clone(),
            movie: self.config.fmt_movie.clone(),
        });
        self.saving_preset = false;
        self.save_config();
        self.release_focus(window, cx);
        cx.notify();
    }

    /// Dove vanno i file e come: un solo menu per la cartella, Sposta o Copia, i file collegati.
    fn dest_card(
        &mut self,
        gap: f32,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        const ACTIONS: [Action; 2] = [Action::Move, Action::Copy];
        let l = self.lang();
        let next = self.config.dest.trim().is_empty();
        let fit = ((width - CARD_EDGES - 40.0) / 7.2).max(16.0) as usize;
        let current = if next {
            tr(l, "dest_next").to_string()
        } else {
            ui::elide_middle(&self.config.dest, fit)
        };
        let recent = self.config.recent_dests.clone();
        let mut entries = vec![Entry::choice(tr(l, "dest_next"), next)];
        if !recent.is_empty() {
            entries.push(Entry::Separator);
            entries.push(Entry::Caption(tr(l, "dest_recent").into()));
            entries.extend(recent.iter().map(|d| Entry::Choice {
                label: ui::elide_middle(d, 56).into(),
                selected: !next && *d == self.config.dest,
                hint: Some(d.clone().into()),
            }));
        }
        entries.push(Entry::Separator);
        entries.push(Entry::choice(tr(l, "dest_choose"), false));
        let combo = ui::combo(
            "dest",
            tr(l, "dest"),
            current,
            entries,
            self.zoom,
            chosen(cx.entity().downgrade(), move |app, n, _, cx| match n {
                0 => {
                    app.config.dest.clear();
                    app.save_config();
                }
                n => match recent.get(n - 1) {
                    Some(d) => {
                        app.config.choose_dest(d.clone());
                        app.save_config();
                    }
                    None => app.pick(Pick::Dest, cx),
                },
            }),
            window,
            cx,
        );
        let action = ACTIONS
            .iter()
            .position(|a| *a == self.config.action)
            .unwrap_or(0);
        ui::card(LINE)
            .child(ui::heading(tr(l, "dest")))
            .child(ui::space(10.0))
            .child(combo.w_full())
            .child(ui::space(12.0))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_x(u(gap))
                    .gap_y(u(6.0))
                    .child(ui::segmented(
                        "action",
                        &[tr(l, "act_move"), tr(l, "act_copy")],
                        action,
                        chosen(cx.entity().downgrade(), |app, n, _, _| {
                            app.config.action = ACTIONS[n];
                            app.save_config();
                        }),
                    ))
                    .child(div().pl(u(6.0)).child(ui::press(
                        ui::checkbox(
                            "sidecars",
                            tr(l, "sidecars"),
                            tr(l, "sidecars"),
                            TEXT,
                            self.config.with_sidecars,
                        ),
                        true,
                        Some(tr(l, "tip_sidecars").into()),
                        cx.listener(|app, _, _, cx| {
                            app.config.with_sidecars = !app.config.with_sidecars;
                            app.save_config();
                            cx.notify();
                        }),
                    ))),
            )
    }
}
