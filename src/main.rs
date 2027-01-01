#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

mod app;
mod brand;
mod icons;
mod skin;
mod ui;

use gpui_kit::prelude::*;
use gpui_kit::{Decorations, px, size};
use renamebot::look;

/// Misura di partenza e misura minima della finestra.
const START: [f32; 2] = [1180.0, 760.0];
const MIN: [f32; 2] = [960.0, 620.0];

#[cfg(target_os = "macos")]
gpui_kit::actions!(renamebot_menu, [Hide, HideOthers, ShowAll, Quit]);

fn main() {
    // File e cartelle passati da riga di comando, come quando il sistema li apre con questo programma.
    let open: Vec<std::path::PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    gpui_kit::application()
        .with_assets(icons::AppAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            let saved = app::Saved::load();
            saved.dress(cx);
            ui::fonts(cx);
            app::bind_keys(cx);
            #[cfg(target_os = "macos")]
            menus(cx);
            // Chiusa la finestra il programma finisce, anche sul Mac.
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            // L'identificativo collega la finestra a renamebot.desktop, e quindi all'icona.
            #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
            let mut options = skin::window_options("renamebot", "RenameBot", START, MIN, cx);
            #[cfg(target_os = "linux")]
            if let Ok(icon) = image::load_from_memory(include_bytes!("../assets/icon-256.png")) {
                options.icon = Some(std::sync::Arc::new(icon.into_rgba8()));
            }
            let window = gpui_kit::open_window(options, cx, move |window, cx| {
                // Un desktop X11 senza compositore mette la sua cornice e nessuna ombra: quello spazio si restituisce.
                if cfg!(target_os = "linux")
                    && matches!(window.window_decorations(), Decorations::Server)
                {
                    window.resize(size(px(START[0]), px(START[1])));
                }
                cx.new(|cx| app::App::new(saved, open, window, cx))
            });
            cx.spawn(async move |cx| {
                if let Err(e) = window.await {
                    eprintln!("RenameBot: {e:#}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
}

/// Il menu dell'applicazione che ogni programma per Mac ha, con le sue scorciatoie.
#[cfg(target_os = "macos")]
fn menus(cx: &mut gpui_kit::App) {
    use gpui_kit::{KeyBinding, Menu, MenuItem, SystemMenuType};
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("alt-cmd-h", HideOthers, None),
        KeyBinding::new("cmd-q", Quit, None),
    ]);
    cx.set_menus([Menu::new("RenameBot").items([
        MenuItem::os_submenu("Services", SystemMenuType::Services),
        MenuItem::separator(),
        MenuItem::action("Hide RenameBot", Hide),
        MenuItem::action("Hide Others", HideOthers),
        MenuItem::action("Show All", ShowAll),
        MenuItem::separator(),
        MenuItem::action("Quit RenameBot", Quit),
    ])]);
}
