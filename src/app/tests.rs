//! La finestra guidata senza uno schermo: i nomi che legge un lettore di schermo, dove arriva la tastiera, e i menu e
//! le scorciatoie dove uno potrebbe togliere un tasto all'altro.

use super::{App, Saved, keys};
use crate::ui;
use gpui_kit::base::Root;
use gpui_kit::prelude::*;
use gpui_kit::test::{ElementSnapshot, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AnyWindowHandle, ClipboardItem, ElementId, Entity, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PlatformInput, Role, TestAppContext, VisualTestContext, Window,
    px, size,
};
use renamebot::config::Config;
use renamebot::i18n::{Lang, files_word, tr};
use renamebot::look::{Accent, Mode};
use std::path::PathBuf;
use tempfile::TempDir;

/// La finestra e chi la usa. Ogni gesto è un aggiornamento a sé, perché ciò che ne segue succede quando finisce.
struct Stage<'a> {
    cx: &'a mut TestAppContext,
    window: AnyWindowHandle,
    app: Entity<App>,
    /// I file dell'elenco, vuoti ma veri; la cartella sparisce con la prova.
    dir: TempDir,
}

impl<'a> Stage<'a> {
    fn new(cx: &'a mut TestAppContext, lang: Lang, files: &[&str]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let open: Vec<PathBuf> = files
            .iter()
            .map(|name| {
                let path = dir.path().join(name);
                std::fs::write(&path, b"x").unwrap();
                path
            })
            .collect();
        let saved = Saved {
            config: Config {
                ui_lang: lang,
                online: false,
                ..Config::default()
            },
            ..Saved::default()
        };
        cx.update(|cx| {
            gpui_kit::init(cx);
            ui::apply(Mode::Dark, Accent::default(), 1.0, cx);
            keys::bind(cx);
        });
        let mut app = None;
        let window = cx.open_window(size(px(1180.0), px(760.0)), |window, cx| {
            let view = cx.new(|cx| App::new(saved, open, window, cx));
            app = Some(view.clone());
            Root::new(view, window, cx)
        });
        VisualTestContext::from_window(window.into(), cx).simulate_accessibility_activation();
        let mut stage = Self {
            cx,
            window: window.into(),
            app: app.expect("la finestra c'è"),
            dir,
        };
        // Il fuoco arriva solo in una finestra in primo piano.
        stage.window(|window, _| window.activate_window());
        stage.settle();
        stage
    }

    fn window<R>(&mut self, act: impl FnOnce(&mut Window, &mut gpui_kit::App) -> R) -> R {
        let out = self
            .cx
            .update_window(self.window, |_, window, cx| act(window, cx))
            .unwrap();
        self.cx.run_until_parked();
        out
    }

    /// Un controllo che passa il fuoco a un altro ha bisogno di più di un disegno.
    fn settle(&mut self) {
        for _ in 0..3 {
            self.window(|window, cx| window.render_frame(cx));
        }
    }

    fn press(&mut self, key: &str) {
        self.window(|window, cx| window.press(key, cx));
        self.settle();
    }

    /// Una scorciatoia con Ctrl, o Cmd sul Mac.
    fn command(&mut self, key: &str) {
        let main = if cfg!(target_os = "macos") {
            "cmd"
        } else {
            "ctrl"
        };
        self.press(&format!("{main}-{key}"));
    }

    fn click(&mut self, id: impl Into<ElementId>) {
        self.window(|window, cx| window.click(id, cx));
        self.settle();
    }

    /// Tasto destro sul controllo con questo nome.
    fn right_click(&mut self, label: &str) {
        let position = self.window(|window, _| window.find_by_label(label).bounds().center());
        let (button, modifiers) = (MouseButton::Right, Modifiers::default());
        for event in [
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                pressed_button: None,
                modifiers,
            }),
            PlatformInput::MouseDown(MouseDownEvent {
                button,
                position,
                modifiers,
                click_count: 1,
                first_mouse: false,
            }),
            PlatformInput::MouseUp(MouseUpEvent {
                button,
                position,
                modifiers,
                click_count: 1,
            }),
        ] {
            self.window(|window, cx| {
                window.dispatch_event(event, cx);
            });
            self.settle();
        }
    }

    fn copy(&mut self, text: impl Into<String>) {
        let item = ClipboardItem::new_string(text.into());
        self.window(|_, cx| cx.write_to_clipboard(item));
    }

    /// Chiede qualcosa allo stato della finestra.
    fn ask<R>(&mut self, about: impl FnOnce(&App) -> R) -> R {
        let app = self.app.clone();
        self.window(|_, cx| about(app.read(cx)))
    }

    /// I controlli in vista, con il loro nome.
    fn controls(&mut self) -> Vec<(Role, String)> {
        self.window(|window, _| {
            window
                .elements()
                .iter()
                .filter(|e| is_control(e))
                .map(|e| (e.role().unwrap(), e.label().unwrap_or_default().to_owned()))
                .collect()
        })
    }

    /// Le voci del menu aperto.
    fn menu(&mut self) -> Vec<String> {
        let mut all = self.controls();
        all.retain(|(role, _)| *role == Role::MenuItem);
        all.into_iter().map(|(_, name)| name).collect()
    }

    /// Il nome del controllo che ha il fuoco, com'è nell'albero che riceve un lettore di schermo.
    fn focused(&mut self) -> String {
        let tree = self.window(|window, _| window.debug_a11y_tree_json());
        let tree: serde_json::Value = serde_json::from_str(&tree.unwrap_or_default()).unwrap();
        let node = tree["gpui_focus"].as_str().unwrap_or_default();
        let name = tree["nodes"][node]["aria"]["label"].as_str();
        name.unwrap_or_default().to_owned()
    }

    /// Preme Tab finché il fuoco non è sul controllo con questo nome, e dice da quali è passato.
    fn tab_to(&mut self, name: &str) -> Vec<String> {
        let mut met = Vec::new();
        for _ in 0..60 {
            self.press("tab");
            met.push(self.focused());
            if met.last().is_some_and(|here| here == name) {
                return met;
            }
        }
        panic!("la Tab non arriva a «{name}», solo a {met:?}");
    }
}

fn is_control(e: &ElementSnapshot) -> bool {
    matches!(
        e.role(),
        Some(
            Role::Button
                | Role::Tab
                | Role::RadioButton
                | Role::CheckBox
                | Role::ComboBox
                | Role::TextInput
                | Role::MenuItem
        )
    )
}

/// Tre film, di cui due con lo stesso nome nuovo.
const FILMS: [&str; 3] = [
    "Blade.Runner.1982.mkv",
    "Solaris (1972).mkv",
    "Solaris.1972.mkv",
];

#[gpui_kit::test]
fn i_controlli_hanno_un_nome_nella_lingua_della_finestra(
    it: &mut TestAppContext,
    en: &mut TestAppContext,
) {
    let mut names = Vec::new();
    for (l, cx) in [(Lang::It, it), (Lang::En, en)] {
        let mut stage = Stage::new(cx, l, &FILMS);
        let found = stage.controls();
        for (role, want) in [
            (Role::Button, tr(l, "add_files").to_string()),
            (Role::Button, tr(l, "options").to_string()),
            (Role::Tab, tr(l, "tab_rename").to_string()),
            (Role::Tab, tr(l, "tab_subs").to_string()),
            (Role::Button, tr(l, "clear").to_string()),
            (Role::CheckBox, tr(l, "online").to_string()),
            (Role::Button, tr(l, "mask_section").to_string()),
            (Role::ComboBox, format!("{}: Plex", tr(l, "preset"))),
            (
                Role::ComboBox,
                format!("{}: {}", tr(l, "dest"), tr(l, "dest_next")),
            ),
            (Role::RadioButton, tr(l, "act_move").to_string()),
            (Role::RadioButton, tr(l, "act_copy").to_string()),
            (Role::CheckBox, tr(l, "sidecars").to_string()),
            (Role::Button, format!("2 {}", tr(l, "sum_review"))),
            (Role::Button, tr(l, "edit").to_string()),
            (Role::Button, tr(l, "remove").to_string()),
            (Role::Button, tr(l, "undo").to_string()),
            (
                Role::Button,
                format!("{} 1 {}", tr(l, "do_rename"), files_word(l, 1)),
            ),
        ] {
            assert!(
                found.contains(&(role, want.clone())),
                "manca {role:?} «{want}» in {found:?}"
            );
        }
        assert!(
            found.iter().all(|(_, name)| !name.is_empty()),
            "un controllo senza nome: {found:?}"
        );
        let state = |stage: &mut Stage, name: &str| {
            stage.window(|window, _| window.find_by_label(name).selected())
        };
        assert_eq!(state(&mut stage, tr(l, "tab_rename")), Some(true));
        assert_eq!(state(&mut stage, tr(l, "tab_subs")), Some(false));
        assert_eq!(state(&mut stage, tr(l, "act_move")), Some(true));
        assert_eq!(state(&mut stage, tr(l, "act_copy")), Some(false));
        names.push(found);
    }
    let mut same: Vec<_> = names[0].iter().filter(|n| names[1].contains(n)).collect();
    same.dedup();
    assert_eq!(
        same,
        [&(Role::ComboBox, "Preset: Plex".to_string())],
        "una parola non tradotta"
    );
}

#[gpui_kit::test]
fn la_tab_segue_l_ordine_di_lettura(cx: &mut TestAppContext) {
    let l = Lang::En;
    let mut stage = Stage::new(cx, l, &FILMS);
    let met = stage.tab_to("Rename 1 file");
    let mut from = 0;
    for name in [
        "add_files",
        "add_folder",
        "options",
        "tab_rename",
        "tab_subs",
        "clear",
        "online",
        "mask_section",
        "preset_save_as",
        "fmt_custom",
        "act_move",
        "act_copy",
        "sidecars",
        "edit",
        "remove",
    ]
    .map(|key| tr(l, key))
    {
        let at = met[from..].iter().position(|here| here == name);
        from += at.unwrap_or_else(|| panic!("«{name}» non è al suo posto in {met:?}")) + 1;
    }
}

#[gpui_kit::test]
fn aspetto_e_colore_si_scelgono_dalle_opzioni(cx: &mut TestAppContext) {
    let l = Lang::It;
    let mut stage = Stage::new(cx, l, &[]);
    stage.command(",");
    let found = stage.controls();
    for name in ["Sistema", "Chiaro", "Scuro", "Ottanio", "Grafite"] {
        let want = (Role::RadioButton, name.to_string());
        assert!(found.contains(&want), "«{name}» non c'è in {found:?}");
    }
    stage.click(("mode", 2usize));
    assert!(crate::skin::is_dark());
    stage.click(("mode", 1usize));
    assert_eq!(stage.ask(|app| app.config.mode), Mode::Light);
    assert!(!crate::skin::is_dark());
    stage.click(("accent", 2usize));
    assert_eq!(stage.ask(|app| app.config.accent), Accent::Violet);
}

#[gpui_kit::test]
fn il_menu_di_un_campo_nascosto_non_copia(cx: &mut TestAppContext) {
    let l = Lang::It;
    let mut stage = Stage::new(cx, l, &[]);
    stage.command(",");
    assert!(stage.ask(|app| app.show_options));

    stage.right_click(tr(l, "os_user"));
    assert_eq!(stage.menu(), ["Taglia", "Copia", "Incolla"]);
    stage.press("escape");
    assert_eq!(stage.menu(), [""; 0]);
    assert!(stage.ask(|app| app.show_options), "Esc chiude solo il menu");

    stage.right_click(tr(l, "tmdb_key"));
    assert_eq!(stage.menu(), ["Incolla"]);
    stage.copy("abc123");
    stage.click("edit_paste");
    assert_eq!(stage.ask(|app| app.config.tmdb_key.clone()), "abc123");
    assert_eq!(stage.menu(), [""; 0]);
    stage.press("escape");
    assert!(!stage.ask(|app| app.show_options));
}

#[gpui_kit::test]
fn i_percorsi_si_incollano_nell_elenco_e_il_testo_nel_campo(cx: &mut TestAppContext) {
    let l = Lang::En;
    let mut stage = Stage::new(cx, l, &[]);
    let film = stage.dir.path().join(FILMS[0]);
    std::fs::write(&film, b"x").unwrap();
    stage.copy(format!("\"{}\"\n/non/esiste.mkv", film.display()));
    stage.command("v");
    assert_eq!(stage.ask(|app| app.files.clone()), [film]);

    stage.click("mask-section");
    stage.tab_to(tr(l, "mask"));
    stage.copy("{n}.{y}");
    stage.command("v");
    assert_eq!(stage.ask(|app| app.config.mask.clone()), "{n}.{y}");
    assert_eq!(stage.ask(|app| app.files.len()), 1);
}

#[gpui_kit::test]
fn chiudere_la_finestra_dal_sistema_salva_la_maschera(cx: &mut TestAppContext) {
    let l = Lang::En;
    let mut stage = Stage::new(cx, l, &[FILMS[0]]);
    let path = stage.dir.path().join("config.json");
    let app = stage.app.clone();
    let to = path.clone();
    stage.window(|_, cx| app.update(cx, |app, _| app.config_path = Some(to)));
    stage.click("mask-section");
    stage.tab_to(tr(l, "mask"));
    stage.copy("{n}.{y}");
    stage.command("v");
    assert!(VisualTestContext::from_window(stage.window, stage.cx).simulate_close());
    assert_eq!(Config::load(&path).mask, "{n}.{y}");
}

#[gpui_kit::test]
fn i_dati_corretti_a_mano_si_applicano_e_non_si_perdono_per_sbaglio(cx: &mut TestAppContext) {
    let l = Lang::En;
    let mut stage = Stage::new(cx, l, &["documentary no info.mp4"]);
    stage.click("edit");
    stage.tab_to(tr(l, "f_y"));
    stage.window(|window, cx| window.input("20x5", cx));
    stage.press("enter");
    assert!(
        stage.ask(|app| app.editing.is_some()),
        "un anno che non è un numero non si applica"
    );
    stage.command("a");
    stage.window(|window, cx| window.input("2005", cx));
    stage.press("enter");
    assert!(stage.ask(|app| app.editing.is_none()));
    let years = stage.ask(|app| app.overrides.values().map(|i| i.y).collect::<Vec<_>>());
    assert_eq!(years, [Some(2005)]);

    stage.click("clear");
    assert!(
        stage.ask(|app| app.confirm_clear && app.files.len() == 1),
        "prima si chiede"
    );
    stage.press("escape");
    assert!(!stage.ask(|app| app.confirm_clear));
    stage.click("clear");
    stage.click("confirm-clear");
    assert!(stage.ask(|app| app.files.is_empty()));
}

#[gpui_kit::test]
fn lo_zoom_va_a_passi_e_torna_al_cento_per_cento(cx: &mut TestAppContext) {
    let mut stage = Stage::new(cx, Lang::It, &FILMS);
    stage.command("=");
    stage.command("=");
    assert_eq!(stage.ask(|app| app.zoom), 1.2);
    stage.command("-");
    assert_eq!(stage.ask(|app| app.zoom), 1.1);
    stage.command("0");
    assert_eq!(stage.ask(|app| app.zoom), 1.0);
}
