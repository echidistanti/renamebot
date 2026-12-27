//! Le scorciatoie da tastiera. Una scorciatoia non toglie mai un tasto al campo in cui si sta scrivendo: lì Ctrl+V
//! incolla il testo e Ctrl+Z annulla ciò che si è scritto.

use super::{App, Pick, View};
use crate::{skin, ui};
use gpui_kit::{Context, Focusable as _, KeyBinding, NoAction, Window};

gpui_kit::actions!(
    renamebot,
    [
        AddFiles,
        ToggleOptions,
        PastePaths,
        UndoLast,
        /// L'azione principale della scheda aperta: rinomina, o scarica i sottotitoli.
        Run,
        /// Chiude ciò che è aperto sopra la finestra o in una riga.
        Dismiss,
        ApplyEdit,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        Minimize,
        ToggleSize,
        CloseWindow,
    ]
);

/// La finestra intera, il riquadro che corregge un file, i pulsanti dentro quel riquadro.
pub(super) const WINDOW: &str = "RenameBot";
pub(super) const EDIT: &str = "RenameBotEdit";
pub(super) const BUTTONS: &str = "RenameBotButtons";

/// Il tasto delle scorciatoie: Cmd sul Mac, Ctrl altrove.
macro_rules! command {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}

pub fn bind(cx: &mut gpui_kit::App) {
    cx.bind_keys(bindings());
}

fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new(command!("o"), AddFiles, Some(WINDOW)),
        KeyBinding::new(command!(","), ToggleOptions, Some(WINDOW)),
        KeyBinding::new(command!("v"), PastePaths, Some(WINDOW)),
        KeyBinding::new(command!("z"), UndoLast, Some(WINDOW)),
        KeyBinding::new(command!("enter"), Run, Some(WINDOW)),
        KeyBinding::new("escape", Dismiss, Some(WINDOW)),
        KeyBinding::new(command!("="), ZoomIn, Some(WINDOW)),
        KeyBinding::new(command!("+"), ZoomIn, Some(WINDOW)),
        KeyBinding::new(command!("-"), ZoomOut, Some(WINDOW)),
        KeyBinding::new(command!("0"), ZoomReset, Some(WINDOW)),
        // Nel riquadro Invio applica, come il pulsante principale; su un pulsante preme quel pulsante.
        KeyBinding::new("enter", ApplyEdit, Some(EDIT)),
        KeyBinding::new("enter", NoAction, Some(BUTTONS)),
    ]
}

impl App {
    /// Si sta scrivendo in uno dei campi di testo.
    fn typing(&self, window: &Window, cx: &Context<Self>) -> bool {
        let i = &self.inputs;
        let lines = [
            &i.mask,
            &i.query,
            &i.preset,
            &i.tmdb_key,
            &i.os_key,
            &i.os_user,
            &i.os_pass,
        ];
        lines
            .into_iter()
            .chain(&i.edit)
            .any(|f| f.focus_handle(cx).is_focused(window))
            || [&i.episode, &i.movie]
                .into_iter()
                .any(|f| f.focus_handle(cx).is_focused(window))
    }

    /// Le scorciatoie che agiscono sui file valgono solo fuori dai campi, senza riquadri aperti e senza lavoro in corso.
    fn free(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.busy.is_none()
            && self.editing.is_none()
            && !self.show_options
            && !self.confirm_clear
            && !self.typing(window, cx)
            && !ui::field_menu_open(cx)
    }

    pub(super) fn on_add_files(&mut self, _: &AddFiles, _: &mut Window, cx: &mut Context<Self>) {
        if self.busy.is_none() {
            self.pick(Pick::Files, cx);
        }
    }

    pub(super) fn on_toggle_options(
        &mut self,
        _: &ToggleOptions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_options();
        self.release_focus(window, cx);
        cx.notify();
    }

    /// Ctrl+V con dei file copiati, o con i loro percorsi scritti, li aggiunge come un trascinamento.
    pub(super) fn on_paste(&mut self, _: &PastePaths, window: &mut Window, cx: &mut Context<Self>) {
        if !self.free(window, cx) {
            return;
        }
        let mut paths = skin::clipboard_files(cx);
        if paths.is_empty() {
            let text = cx.read_from_clipboard().and_then(|c| c.text());
            paths = renamebot::fsx::pasted_paths(&text.unwrap_or_default());
        }
        // A differenza di un trascinamento, un testo può nominare file che non esistono.
        paths.retain(|p| p.exists());
        self.add_paths(&paths);
        cx.notify();
    }

    pub(super) fn on_undo(&mut self, _: &UndoLast, window: &mut Window, cx: &mut Context<Self>) {
        if self.free(window, cx) && !self.history.batches.is_empty() {
            self.start_undo();
            cx.notify();
        }
    }

    pub(super) fn on_run(&mut self, _: &Run, window: &mut Window, cx: &mut Context<Self>) {
        if !self.free(window, cx) || self.subs_working() {
            return;
        }
        match self.view {
            View::Rename => self.start_apply(),
            View::Subs => self.sub_download(),
        }
        cx.notify();
    }

    pub(super) fn on_dismiss(&mut self, _: &Dismiss, window: &mut Window, cx: &mut Context<Self>) {
        if self.show_options {
            self.close_options();
        }
        self.saving_preset = false;
        self.editing = None;
        self.query_edit = None;
        self.confirm_clear = false;
        self.release_focus(window, cx);
        cx.notify();
    }

    fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        self.zoom = (zoom.clamp(0.2, 5.0) * 10.0).round() / 10.0;
        ui::apply(self.zoom, cx);
        cx.notify();
    }

    pub(super) fn on_zoom_in(&mut self, _: &ZoomIn, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom + 0.1, cx);
    }

    pub(super) fn on_zoom_out(&mut self, _: &ZoomOut, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(self.zoom - 0.1, cx);
    }

    pub(super) fn on_zoom_reset(&mut self, _: &ZoomReset, _: &mut Window, cx: &mut Context<Self>) {
        self.set_zoom(1.0, cx);
    }

    pub(super) fn on_minimize(&mut self, _: &Minimize, window: &mut Window, _: &mut Context<Self>) {
        window.minimize_window();
    }

    pub(super) fn on_toggle_size(
        &mut self,
        _: &ToggleSize,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.zoom_window();
    }

    pub(super) fn on_close(&mut self, _: &CloseWindow, window: &mut Window, _: &mut Context<Self>) {
        self.save_config();
        window.remove_window();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn le_scorciatoie_sono_scritte_bene() {
        // Un tasto scritto male fa cadere il programma all'avvio.
        assert_eq!(super::bindings().len(), 12);
    }
}
