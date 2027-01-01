//! Lo stato della finestra e il lavoro che c'è dietro: elenco dei file, ricerca online, rinomina, sottotitoli.
//! Il lavoro lento (rete, spostamenti di file) gira in thread separati che rispondono con `Msg`.
//! I moduli qui sotto disegnano la finestra, uno per zona.

mod keys;
mod modals;
mod options;
mod preview;
mod side;
mod subtitles;
#[cfg(test)]
mod tests;
mod window;

pub use keys::bind as bind_keys;

use crate::ui;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Context, Entity, FocusHandle, Pixels, ScrollHandle, Subscription, Window};
use renamebot::config::{Config, Preset, Provider, builtin_presets};
use renamebot::error::Error;
use renamebot::http::{Cached, Http, Ureq};
use renamebot::i18n::{Lang, tr};
use renamebot::mask::Mask;
use renamebot::metadata::{self, Candidate, Episode, GroupSpec};
use renamebot::ops::{self, Action, Batch, History, Report};
use renamebot::plan::{Formats, PlanItem, Status, build_plan, info_from_name};
use renamebot::subs::{self, Client, Session, SubCandidate};
use renamebot::template::{MediaInfo, Template};
use std::cell::Cell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const VIDEO_EXT: &[&str] = &[
    "mkv", "mp4", "avi", "mov", "m4v", "wmv", "ts", "mpg", "mpeg", "webm", "flv",
];

/// Lingue proposte per i sottotitoli: codice OpenSubtitles e nome.
const LANGS: &[(&str, &str)] = &[
    ("it", "Italiano"),
    ("en", "English"),
    ("fr", "Français"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("pt-BR", "Português (Brasil)"),
    ("pt-PT", "Português"),
    ("ru", "Russian"),
    ("ja", "Japanese"),
    ("zh-CN", "Chinese (Simplified)"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Rename,
    Subs,
}

#[derive(Clone, PartialEq)]
enum SubState {
    Searching,
    Found,
    NotFound,
    Downloading,
    Saved(PathBuf),
    Failed(Error),
}

struct SubRow {
    path: PathBuf,
    state: SubState,
    candidates: Vec<SubCandidate>,
    selected: usize,
    include: bool,
}

#[derive(Clone, PartialEq)]
enum GroupState {
    Loading,
    Ready,
    Failed(Error),
}

/// File che condividono lo stesso titolo: si cercano online una volta sola.
struct Group {
    spec: GroupSpec,
    candidates: Vec<Candidate>,
    selected: usize,
    episodes: Vec<Episode>,
    state: GroupState,
    /// Numero della ricerca in corso: le risposte di ricerche superate si scartano.
    generation: u64,
}

type Found = Result<(Vec<Candidate>, usize, Vec<Episode>), Error>;

enum Msg {
    Found {
        key: String,
        generation: u64,
        res: Found,
    },
    Episodes {
        key: String,
        idx: usize,
        generation: u64,
        res: Result<Vec<Episode>, Error>,
    },
    SubFound {
        path: PathBuf,
        res: Result<Vec<SubCandidate>, Error>,
    },
    SubDone {
        path: PathBuf,
        res: Result<PathBuf, Error>,
    },
    Progress(usize, usize),
    Applied {
        report: Report,
        saved: Result<(), String>,
    },
    Undone {
        batch: Batch,
        errors: Vec<(PathBuf, Error)>,
    },
}

/// Canale verso la finestra: ogni messaggio la risveglia. La sveglia tiene un solo posto, così mille messaggi
/// arrivati insieme fanno ridisegnare una volta sola.
#[derive(Clone)]
struct Notify {
    tx: Sender<Msg>,
    wake: async_channel::Sender<()>,
}

impl Notify {
    fn send(&self, m: Msg) -> bool {
        let ok = self.tx.send(m).is_ok();
        let _ = self.wake.try_send(());
        ok
    }
}

/// Esito dell'ultima operazione, mostrato sopra la barra in basso finché non lo si chiude.
struct Notice {
    text: String,
    bad: bool,
    /// Viene da una rinomina riuscita: il passo dopo può essere cercare i sottotitoli.
    after_rename: bool,
}

impl Notice {
    fn bad(text: String) -> Self {
        Self {
            text,
            bad: true,
            after_rename: false,
        }
    }
}

/// Ciò che decide la ricerca online: se cambia nelle opzioni, la ricerca si rifà.
#[derive(PartialEq)]
struct SearchSettings {
    tmdb_key: String,
    provider: Provider,
    meta_lang: String,
}

impl SearchSettings {
    fn of(c: &Config) -> Self {
        Self {
            tmdb_key: c.tmdb_key.clone(),
            provider: c.provider,
            meta_lang: c.meta_lang.clone(),
        }
    }
}

enum Busy {
    Applying(usize, usize),
    Undoing,
}

/// I campi di testo della finestra. Vivono quanto lei: quello che contengono passa nelle impostazioni a ogni
/// modifica, e ci torna solo quando è il programma a cambiarlo.
struct Inputs {
    mask: Entity<InputState>,
    episode: Entity<TextareaState>,
    movie: Entity<TextareaState>,
    /// Il titolo con cui rifare la ricerca di un gruppo.
    query: Entity<InputState>,
    /// Il nome del preset da salvare.
    preset: Entity<InputState>,
    /// Titolo, anno, stagione, episodio e titolo dell'episodio, nel riquadro che corregge un file.
    edit: [Entity<InputState>; 5],
    tmdb_key: Entity<InputState>,
    os_key: Entity<InputState>,
    os_user: Entity<InputState>,
    os_pass: Entity<InputState>,
}

pub struct App {
    config: Config,
    config_path: Option<PathBuf>,
    files: Vec<PathBuf>,
    plan: Vec<PlanItem>,
    plan_key: String,
    mask_error: Option<String>,
    format_error: Option<String>,
    show_options: bool,
    /// Dove sta il pulsante Options: un clic lì lo gestisce il pulsante, non vale come clic fuori dal pannello.
    options_button: Rc<Cell<Bounds<Pixels>>>,
    /// Le impostazioni di ricerca e l'account OpenSubtitles com'erano all'apertura delle opzioni.
    options_opened_with: Option<(SearchSettings, (String, String, String))>,
    /// Si sta scrivendo il nome del preset da salvare.
    saving_preset: bool,
    /// Dati corretti a mano, per file: prendono il posto di quelli riconosciuti.
    overrides: HashMap<PathBuf, MediaInfo>,
    /// Il file di cui si correggono i dati a mano.
    editing: Option<PathBuf>,
    history: History,
    history_path: Option<PathBuf>,
    notice: Option<Notice>,
    busy: Option<Busy>,
    meta_http: Arc<dyn Http>,
    subs_http: Arc<dyn Http>,
    groups: Vec<Group>,
    /// Titoli di ricerca scritti a mano, per gruppo: restano anche quando si aggiungono file.
    queries: HashMap<String, String>,
    /// Il gruppo di cui si sta correggendo il titolo.
    query_edit: Option<String>,
    generation: u64,
    /// L'anteprima mostra solo i file da rivedere.
    only_review: bool,
    /// Si chiede conferma prima di svuotare un elenco con dati corretti a mano.
    confirm_clear: bool,
    revision: u64,
    notify: Notify,
    rx: Receiver<Msg>,
    view: View,
    sub_lang: Option<usize>,
    sub_rows: Vec<SubRow>,
    session: Arc<Mutex<Option<Session>>>,
    inputs: Inputs,
    mask_open: bool,
    formats_open: bool,
    placeholders_open: bool,
    /// Una finestra di dialogo per scegliere file o cartelle è già aperta.
    picking: bool,
    zoom: f32,
    /// Il fuoco della finestra quando non è su nessun controllo: le scorciatoie partono da qui.
    focus: FocusHandle,
    modal_focus: FocusHandle,
    side_scroll: ScrollHandle,
    preview_scroll: ScrollHandle,
    subs_scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

/// Quale cartella o quali file si stanno scegliendo.
#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Files,
    Folder,
    /// La cartella di destinazione.
    Dest,
}

/// Ciò che resta da un avvio all'altro, con i file in cui sta: senza un percorso non si salva niente.
#[derive(Default)]
pub struct Saved {
    config: Config,
    config_path: Option<PathBuf>,
    history: History,
    history_path: Option<PathBuf>,
}

impl Saved {
    /// Impostazioni e registro dell'utente.
    pub fn load() -> Self {
        let config_path = Config::default_path();
        let history_path = History::default_path();
        Self {
            config: config_path.as_deref().map(Config::load).unwrap_or_default(),
            history: history_path
                .as_deref()
                .map(History::load)
                .unwrap_or_default(),
            config_path,
            history_path,
        }
    }

    /// I colori scelti, prima che ci sia una finestra.
    pub fn dress(&self, cx: &mut gpui_kit::App) {
        ui::apply(self.config.mode, self.config.accent, 1.0, cx);
    }
}

impl App {
    /// Rimette i colori: dopo una scelta, un cambio di zoom o dell'aspetto del sistema.
    fn dress(&self, cx: &mut Context<Self>) {
        ui::apply(self.config.mode, self.config.accent, self.zoom, cx);
        cx.notify();
    }

    pub fn new(
        saved: Saved,
        open: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let Saved {
            config,
            config_path,
            history,
            history_path,
        } = saved;
        let cache_dir = Cached::<Ureq>::default_dir()
            .unwrap_or_else(|| std::env::temp_dir().join("renamebot-http"));
        let week = Duration::from_secs(7 * 24 * 3600);
        let (tx, rx) = channel();
        let (wake, woken) = async_channel::bounded(1);
        let (inputs, mut subscriptions) = Self::inputs(&config, window, cx);
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        // Un campo o un pulsante che sparisce col fuoco addosso lo rende alla finestra, altrimenti le scorciatoie
        // non arriverebbero a nessuno.
        subscriptions
            .push(cx.on_focus_lost(window, |app, window, cx| app.release_focus(window, cx)));
        // Maschera e formati si salvano solo alla chiusura: qui passano la X di Windows, Alt+F4 e il pulsante rosso del
        // Mac. La X disegnata da noi su Linux salva da sé, Cmd+Q passa da on_app_quit, che a finestra chiusa non trova
        // più nulla da salvare.
        let me = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            me.update(cx, |app, _| app.save_config()).ok();
            true
        });
        subscriptions.push(cx.observe_window_appearance(window, |app, _, cx| app.dress(cx)));
        subscriptions.push(cx.on_app_quit(|app, _| {
            app.save_config();
            async {}
        }));
        cx.spawn(async move |app, cx| {
            while woken.recv().await.is_ok() {
                let alive = app.update(cx, |app, cx| {
                    app.poll();
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
        // L'annulla dice da quanto tempo è stata fatta l'operazione: lo si aggiorna ogni tanto.
        cx.spawn(async move |app, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(30))
                    .await;
                let alive = app.update(cx, |app, cx| {
                    if !app.history.batches.is_empty() {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
        let known_format = builtin_presets()
            .iter()
            .chain(&config.presets)
            .any(|p| p.episode == config.fmt_episode && p.movie == config.fmt_movie);
        let mut app = Self {
            mask_open: !config.mask.trim().is_empty(),
            formats_open: !known_format,
            placeholders_open: false,
            sub_lang: LANGS.iter().position(|(c, _)| *c == config.sub_lang),
            config,
            config_path,
            files: Vec::new(),
            plan: Vec::new(),
            plan_key: String::new(),
            mask_error: None,
            format_error: None,
            show_options: false,
            options_button: Rc::default(),
            options_opened_with: None,
            saving_preset: false,
            overrides: HashMap::new(),
            editing: None,
            history,
            history_path,
            notice: None,
            busy: None,
            meta_http: Arc::new(Cached::new(Ureq::default(), cache_dir, week)),
            subs_http: Arc::new(Ureq::default()),
            groups: Vec::new(),
            queries: HashMap::new(),
            query_edit: None,
            generation: 0,
            only_review: false,
            confirm_clear: false,
            revision: 0,
            notify: Notify { tx, wake },
            rx,
            view: View::Rename,
            sub_rows: Vec::new(),
            session: Arc::new(Mutex::new(None)),
            inputs,
            picking: false,
            zoom: 1.0,
            focus,
            modal_focus: cx.focus_handle(),
            side_scroll: ScrollHandle::new(),
            preview_scroll: ScrollHandle::new(),
            subs_scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
        };
        app.apply_language(window, cx);
        for p in open {
            app.add_path(&p);
        }
        app.after_add();
        app
    }

    /// Crea i campi di testo con ciò che dicono le impostazioni, e fa seguire le impostazioni a ciò che si scrive.
    fn inputs(
        config: &Config,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Inputs, Vec<Subscription>) {
        let line = |text: &str, secret: bool, window: &mut Window, cx: &mut Context<Self>| {
            let text = text.to_string();
            cx.new(|cx| {
                InputState::new(window, cx)
                    .masked(secret)
                    .default_value(text)
            })
        };
        let area = |text: &str, window: &mut Window, cx: &mut Context<Self>| {
            let text = text.to_string();
            cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 12)
                    .default_value(text)
            })
        };
        let inputs = Inputs {
            mask: line(&config.mask, false, window, cx),
            episode: area(&config.fmt_episode, window, cx),
            movie: area(&config.fmt_movie, window, cx),
            query: line("", false, window, cx),
            preset: line("", false, window, cx),
            edit: std::array::from_fn(|_| line("", false, window, cx)),
            tmdb_key: line(&config.tmdb_key, true, window, cx),
            os_key: line(&config.os_api_key, true, window, cx),
            os_user: line(&config.os_username, false, window, cx),
            os_pass: line(&config.os_password, true, window, cx),
        };
        let mut subs = Vec::new();
        // Mentre si scrive in un campo delle opzioni si salva subito; maschera e formati si salvano alla chiusura.
        type Slot = fn(&mut Config) -> &mut String;
        let lines: [(&Entity<InputState>, Slot, bool); 5] = [
            (&inputs.mask, |c| &mut c.mask, false),
            (&inputs.tmdb_key, |c| &mut c.tmdb_key, true),
            (&inputs.os_key, |c| &mut c.os_api_key, true),
            (&inputs.os_user, |c| &mut c.os_username, true),
            (&inputs.os_pass, |c| &mut c.os_password, true),
        ];
        for (input, slot, save) in lines {
            subs.push(cx.subscribe(input, move |app, input, e: &InputEvent, cx| {
                if matches!(e, InputEvent::Change) {
                    *slot(&mut app.config) = input.read(cx).value().to_string();
                    if save {
                        app.save_config();
                    }
                    cx.notify();
                }
            }));
        }
        let areas: [(&Entity<TextareaState>, Slot); 2] = [
            (&inputs.episode, |c| &mut c.fmt_episode),
            (&inputs.movie, |c| &mut c.fmt_movie),
        ];
        for (input, slot) in areas {
            subs.push(cx.subscribe(input, move |app, input, e: &InputEvent, cx| {
                if matches!(e, InputEvent::Change) {
                    *slot(&mut app.config) = input.read(cx).value().to_string();
                    cx.notify();
                }
            }));
        }
        for input in &inputs.edit {
            subs.push(cx.subscribe(input, |_, _, e: &InputEvent, cx| {
                if matches!(e, InputEvent::Change) {
                    cx.notify();
                }
            }));
        }
        // Invio nel titolo cerca, nel nome del preset salva.
        subs.push(cx.subscribe_in(
            &inputs.query,
            window,
            |app, _, e: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = e {
                    app.search_typed(window, cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &inputs.preset,
            window,
            |app, _, e: &InputEvent, window, cx| match e {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => app.save_preset(window, cx),
                _ => {}
            },
        ));
        (inputs, subs)
    }

    /// Le parole che stanno nei campi e nella libreria dei controlli seguono la lingua della finestra.
    fn apply_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let l = self.lang();
        gpui_kit::component::set_locale(match l {
            Lang::It => "it",
            Lang::En => "en",
        });
        for (input, key) in [
            (&self.inputs.mask, "mask_hint"),
            (&self.inputs.query, "query_hint"),
            (&self.inputs.preset, "preset_name"),
        ] {
            input.update(cx, |s, cx| s.set_placeholder(tr(l, key), window, cx));
        }
    }

    /// Il fuoco torna alla finestra, fuori da campi e pulsanti; se è aperto un riquadro, resta dentro di lui.
    fn release_focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing.is_some() || self.confirm_clear {
            self.modal_focus.focus(window, cx);
        } else {
            self.focus.focus(window, cx);
        }
    }

    fn lang(&self) -> Lang {
        self.config.ui_lang
    }

    fn presets(&self) -> Vec<Preset> {
        let mut all = builtin_presets();
        all.extend(self.config.presets.iter().cloned());
        all
    }

    fn save_config(&mut self) {
        if let Some(p) = &self.config_path
            && let Err(e) = self.config.save(p)
        {
            self.notice = Some(Notice::bad(format!(
                "{}: {e}",
                tr(self.lang(), "msg_settings_not_saved")
            )));
        }
    }

    fn add_path(&mut self, path: &Path) {
        if path.is_dir() {
            if let Ok(rd) = std::fs::read_dir(path) {
                let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
                entries.sort();
                for p in entries {
                    self.add_path(&p);
                }
            }
        } else if is_video(path) && !self.files.iter().any(|f| f == path) {
            self.files.push(path.to_path_buf());
        }
    }

    /// Dati di un file: dal nome (maschera o riconoscimento automatico), completati online se attivo.
    fn resolve_info(
        mask: Option<&Mask>,
        online: bool,
        groups: &[Group],
        overrides: &HashMap<PathBuf, MediaInfo>,
        path: &Path,
    ) -> Option<MediaInfo> {
        if let Some(fixed) = overrides.get(path) {
            return Some(fixed.clone());
        }
        let base = info_from_name(mask, path)?;
        if online
            && let Some(k) = metadata::group_key(&base)
            && let Some(g) = groups.iter().find(|g| g.spec.key == k)
            && let Some(c) = g.candidates.get(g.selected)
        {
            return Some(metadata::enrich(&base, c, &g.episodes));
        }
        Some(base)
    }

    fn compile_mask(&self) -> Result<Option<Mask>, String> {
        if self.config.mask.trim().is_empty() {
            Ok(None)
        } else {
            Mask::compile(&self.config.mask)
                .map(Some)
                .map_err(|e| e.localized(self.lang()))
        }
    }

    fn refresh_plan(&mut self) {
        let c = &self.config;
        let key = format!(
            "{}|{}|{}|{}|{}|{}|{}|{:?}",
            c.mask,
            c.fmt_episode,
            c.fmt_movie,
            c.dest,
            self.files.len(),
            c.online,
            self.revision,
            c.ui_lang
        );
        if key == self.plan_key {
            return;
        }
        self.plan_key = key;
        self.mask_error = None;
        self.format_error = None;

        let l = self.lang();
        let episode = Template::parse(&self.config.fmt_episode).map_err(|e| e.localized(l));
        let movie = Template::parse(&self.config.fmt_movie).map_err(|e| e.localized(l));
        match (episode, movie, self.compile_mask()) {
            (Ok(e), Ok(m), Ok(mask)) => {
                let dest = self.config.dest.trim();
                let dest = (!dest.is_empty()).then(|| PathBuf::from(dest));
                let (groups, online) = (&self.groups, self.config.online);
                self.plan = build_plan(
                    &self.files,
                    &Formats {
                        episode: &e,
                        movie: &m,
                    },
                    dest.as_deref(),
                    &|p| Self::resolve_info(mask.as_ref(), online, groups, &self.overrides, p),
                );
                if online {
                    mark_online_state(&mut self.plan, mask.as_ref(), &self.groups, &self.overrides);
                }
            }
            (e, m, k) => {
                self.format_error = e.err().or(m.err());
                self.mask_error = k.err();
                self.plan.clear();
            }
        }
    }

    /// Raggruppa i file per titolo e avvia la ricerca online in un thread.
    /// I titoli corretti a mano restano quelli scelti.
    fn start_search(&mut self) {
        let Ok(mask) = self.compile_mask() else {
            return;
        };
        let infos: Vec<MediaInfo> = self
            .files
            .iter()
            .filter_map(|f| info_from_name(mask.as_ref(), f))
            .collect();
        let mut specs = metadata::group_files(&infos);
        for spec in specs.iter_mut() {
            if let Some(q) = self.queries.get(&spec.key) {
                spec.query = q.clone();
            }
        }
        self.generation += 1;
        let generation = self.generation;
        self.groups = specs
            .iter()
            .map(|spec| Group {
                spec: spec.clone(),
                candidates: Vec::new(),
                selected: 0,
                episodes: Vec::new(),
                state: GroupState::Loading,
                generation,
            })
            .collect();
        self.query_edit = None;
        self.revision += 1;
        self.spawn_find(specs, generation);
    }

    /// Rifà la ricerca di un solo gruppo con il titolo scritto a mano.
    fn search_group(&mut self, key: &str, query: &str) {
        let query = query.trim().to_string();
        if query.is_empty() {
            return;
        }
        self.generation += 1;
        let generation = self.generation;
        let Some(g) = self.groups.iter_mut().find(|g| g.spec.key == key) else {
            return;
        };
        g.spec.query = query.clone();
        g.candidates.clear();
        g.episodes.clear();
        g.selected = 0;
        g.state = GroupState::Loading;
        g.generation = generation;
        let spec = g.spec.clone();
        self.queries.insert(key.to_string(), query);
        self.query_edit = None;
        self.revision += 1;
        self.spawn_find(vec![spec], generation);
    }

    fn spawn_find(&self, specs: Vec<GroupSpec>, generation: u64) {
        let (f, cfg, n) = (
            self.meta_http.clone(),
            self.config.clone(),
            self.notify.clone(),
        );
        std::thread::spawn(move || {
            for spec in specs {
                let res = metadata::find(f.as_ref(), &cfg, &spec);
                let key = spec.key;
                if !n.send(Msg::Found {
                    key,
                    generation,
                    res,
                }) {
                    return;
                }
            }
        });
    }

    /// L'utente sceglie un altro candidato: si scaricano gli episodi della nuova serie.
    fn select_candidate(&mut self, gi: usize, sel: usize) {
        let g = &mut self.groups[gi];
        g.selected = sel;
        self.revision += 1;
        if !g.spec.is_episode {
            return;
        }
        // Gli episodi della serie di prima non valgono per quella nuova: finché non arrivano, niente titoli.
        g.episodes.clear();
        g.state = GroupState::Loading;
        let (f, cfg, n) = (
            self.meta_http.clone(),
            self.config.clone(),
            self.notify.clone(),
        );
        let (key, cand, seasons, generation) = (
            g.spec.key.clone(),
            g.candidates[sel].clone(),
            g.spec.seasons.clone(),
            g.generation,
        );
        std::thread::spawn(move || {
            let res = metadata::episodes(f.as_ref(), &cfg, &cand, &seasons);
            n.send(Msg::Episodes {
                key,
                idx: sel,
                generation,
                res,
            });
        });
    }

    fn sub_search(&mut self) {
        let Some(li) = self.sub_lang else { return };
        let lang = LANGS[li].0.to_string();
        let mask = self.compile_mask().ok().flatten();
        let mut jobs = Vec::new();
        self.sub_rows.clear();
        for f in &self.files {
            let info = Self::resolve_info(
                mask.as_ref(),
                self.config.online,
                &self.groups,
                &self.overrides,
                f,
            );
            self.sub_rows.push(SubRow {
                path: f.clone(),
                state: SubState::Searching,
                candidates: Vec::new(),
                selected: 0,
                include: true,
            });
            jobs.push((f.clone(), info));
        }
        let client = Client::new(self.subs_http.clone(), &self.config);
        let n = self.notify.clone();
        std::thread::spawn(move || {
            for (path, info) in jobs {
                let res = match info {
                    None => Err(Error::NameNotRecognized),
                    Some(info) => {
                        let hash = subs::moviehash(&path).ok();
                        client.search(&info, hash.as_deref(), &lang)
                    }
                };
                if !n.send(Msg::SubFound { path, res }) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(300));
            }
        });
    }

    fn sub_download(&mut self) {
        let Some(li) = self.sub_lang else { return };
        let lang = LANGS[li].0.to_string();
        let mut jobs = Vec::new();
        for r in self.sub_rows.iter_mut() {
            if r.include
                && r.state == SubState::Found
                && let Some(c) = r.candidates.get(r.selected)
            {
                r.state = SubState::Downloading;
                jobs.push((r.path.clone(), c.clone()));
            }
        }
        if jobs.is_empty() {
            return;
        }
        let client = Client::new(self.subs_http.clone(), &self.config);
        let (session, n) = (self.session.clone(), self.notify.clone());
        std::thread::spawn(move || {
            for (path, cand) in jobs {
                let res = (|| {
                    let target = subs::subtitle_path(&path, &lang, &cand.file_name);
                    if target.exists() {
                        return Err(Error::TargetExists);
                    }
                    let mut guard = session.lock().unwrap_or_else(|e| e.into_inner());
                    if guard.is_none() {
                        *guard = Some(client.login()?);
                    }
                    let s = guard.clone().expect("sessione appena creata");
                    drop(guard);
                    let (bytes, _name) = client.download(&s, cand.file_id).inspect_err(|_| {
                        // Il token può essere scaduto: al prossimo tentativo si rifà il login.
                        *session.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    })?;
                    std::fs::write(&target, bytes)?;
                    Ok(target)
                })();
                if !n.send(Msg::SubDone { path, res }) {
                    return;
                }
            }
        });
    }

    /// Esegue il piano in un thread, con avanzamento; il registro si salva durante il lavoro.
    fn start_apply(&mut self) {
        let items: Vec<PlanItem> = self
            .plan
            .iter()
            .filter(|i| i.status == Status::Ok)
            .cloned()
            .collect();
        let total = items.len();
        if total == 0 {
            return;
        }
        self.busy = Some(Busy::Applying(0, total));
        let (action, side, hp, n) = (
            self.config.action,
            self.config.with_sidecars,
            self.history_path.clone(),
            self.notify.clone(),
        );
        std::thread::spawn(move || {
            let save = |b: &Batch| match &hp {
                Some(p) => History::update(p, |h| h.upsert(b.clone()))
                    .map(|_| ())
                    .map_err(|e| e.to_string()),
                None => Ok(()),
            };
            let mut last_save = Instant::now();
            let report = ops::apply(&items, action, side, &mut |batch, done| {
                if last_save.elapsed() >= Duration::from_secs(1) {
                    let _ = save(batch);
                    last_save = Instant::now();
                }
                n.send(Msg::Progress(done, total));
            });
            let saved = save(&report.batch);
            n.send(Msg::Applied { report, saved });
        });
    }

    fn start_undo(&mut self) {
        let batch = match &self.history_path {
            Some(p) => match History::update(p, |h| h.batches.pop()) {
                Ok((h, b)) => {
                    self.history = h;
                    b
                }
                Err(e) => {
                    self.notice = Some(Notice::bad(format!(
                        "{}: {e}",
                        tr(self.lang(), "msg_history_not_saved")
                    )));
                    return;
                }
            },
            None => self.history.batches.pop(),
        };
        let Some(batch) = batch else { return };
        self.busy = Some(Busy::Undoing);
        let n = self.notify.clone();
        std::thread::spawn(move || {
            let errors = ops::undo(&batch);
            n.send(Msg::Undone { batch, errors });
        });
    }

    /// Le liste seguono i file spostati dal lotto (o rimessi a posto dall'annulla).
    fn follow_batch(&mut self, batch: &Batch, forward: bool) {
        for f in self.files.iter_mut() {
            if let Some(p) = ops::path_after(batch, f, forward) {
                *f = p;
            }
        }
        for r in self.sub_rows.iter_mut() {
            if let Some(p) = ops::path_after(batch, &r.path, forward) {
                r.path = p;
            }
        }
        let moved: Vec<(PathBuf, PathBuf)> = self
            .overrides
            .keys()
            .filter_map(|k| ops::path_after(batch, k, forward).map(|n| (k.clone(), n)))
            .collect();
        for (old, new) in moved {
            if let Some(v) = self.overrides.remove(&old) {
                self.overrides.insert(new, v);
            }
        }
        if !forward {
            for e in batch.entries.iter().filter(|e| e.action == Action::Move) {
                self.add_path(&e.from);
            }
        }
        self.files.retain(|f| f.exists());
        self.overrides.retain(|k, _| k.exists());
        self.sub_rows.retain(|r| r.path.exists());
        self.plan_key.clear();
    }

    fn errors_text(&self, errors: &[(PathBuf, Error)]) -> String {
        match errors.first() {
            None => String::new(),
            Some((p, e)) => format!(
                ", {} {} ({}: {})",
                errors.len(),
                tr(self.lang(), "msg_errors"),
                p.display(),
                e.localized(self.lang())
            ),
        }
    }

    fn poll(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            let l = self.lang();
            match msg {
                Msg::Found {
                    key,
                    generation,
                    res,
                } => {
                    if let Some(g) = self
                        .groups
                        .iter_mut()
                        .find(|g| g.spec.key == key && g.generation == generation)
                    {
                        match res {
                            Ok((c, best, eps)) => {
                                g.candidates = c;
                                g.selected = best;
                                g.episodes = eps;
                                g.state = GroupState::Ready;
                            }
                            Err(e) => {
                                if is_setup_error(&e) {
                                    self.notice = Some(Notice::bad(e.localized(l)));
                                }
                                g.state = GroupState::Failed(e);
                            }
                        }
                    }
                    self.revision += 1;
                }
                Msg::Episodes {
                    key,
                    idx,
                    generation,
                    res,
                } => {
                    if let Some(g) = self.groups.iter_mut().find(|g| {
                        g.spec.key == key && g.selected == idx && g.generation == generation
                    }) {
                        match res {
                            Ok(eps) => {
                                g.episodes = eps;
                                g.state = GroupState::Ready;
                            }
                            Err(e) => g.state = GroupState::Failed(e),
                        }
                    }
                    self.revision += 1;
                }
                Msg::SubFound { path, res } => {
                    if let Some(r) = self.sub_rows.iter_mut().find(|r| r.path == path) {
                        match res {
                            Ok(c) if c.is_empty() => r.state = SubState::NotFound,
                            Ok(c) => {
                                r.candidates = c;
                                r.selected = 0;
                                r.state = SubState::Found;
                            }
                            Err(e) => {
                                if is_setup_error(&e) {
                                    self.notice = Some(Notice::bad(e.localized(l)));
                                }
                                r.state = SubState::Failed(e);
                            }
                        }
                    }
                }
                Msg::SubDone { path, res } => {
                    if let Some(r) = self.sub_rows.iter_mut().find(|r| r.path == path) {
                        r.state = match res {
                            Ok(p) => SubState::Saved(p),
                            Err(e) => {
                                if is_setup_error(&e) {
                                    self.notice = Some(Notice::bad(e.localized(l)));
                                }
                                SubState::Failed(e)
                            }
                        };
                    }
                }
                Msg::Progress(done, total) => self.busy = Some(Busy::Applying(done, total)),
                Msg::Applied { report, saved } => {
                    self.busy = None;
                    let mut msg = format!(
                        "{} {}{}",
                        report.done,
                        tr(l, "msg_done"),
                        self.errors_text(&report.errors)
                    );
                    let bad = !report.errors.is_empty() || saved.is_err();
                    if let Err(e) = saved {
                        msg.push_str(&format!(" — {}: {e}", tr(l, "msg_history_not_saved")));
                    }
                    self.notice = Some(Notice {
                        text: msg,
                        bad,
                        after_rename: report.done > 0,
                    });
                    self.follow_batch(&report.batch, true);
                    match &self.history_path {
                        Some(p) => self.history = History::load(p),
                        None => self.history.upsert(report.batch),
                    }
                }
                Msg::Undone { batch, errors } => {
                    self.busy = None;
                    self.notice = Some(Notice {
                        text: format!("{}{}", tr(l, "msg_undone"), self.errors_text(&errors)),
                        bad: !errors.is_empty(),
                        after_rename: false,
                    });
                    self.follow_batch(&batch, false);
                }
            }
        }
    }

    /// Ricomincia da capo con altri file: svuota l'elenco e tutto ciò che dipende da quei file.
    /// Formati, maschera e opzioni restano, perché sono scelte e non dati dei file.
    fn clear_all(&mut self) {
        self.files.clear();
        self.overrides.clear();
        self.sub_rows.clear();
        self.groups.clear();
        self.queries.clear();
        self.query_edit = None;
        self.only_review = false;
        self.plan.clear();
        self.editing = None;
        self.notice = None;
        self.plan_key.clear();
    }

    /// Svuota l'elenco; se ci sono dati corretti a mano, che andrebbero persi, prima chiede conferma.
    fn request_clear(&mut self) {
        if self.overrides.is_empty() {
            self.clear_all();
        } else {
            self.confirm_clear = true;
        }
    }

    /// Dopo aver aggiunto file: con i dati online attivi la ricerca riparte (la cache la rende leggera).
    fn after_add(&mut self) {
        if self.config.online && !self.files.is_empty() {
            self.start_search();
        }
    }

    /// Aggiunge file e cartelle arrivati da un trascinamento, da un dialogo o dagli appunti.
    fn add_paths(&mut self, paths: &[PathBuf]) {
        let before = self.files.len();
        for p in paths {
            self.add_path(p);
        }
        if self.files.len() > before {
            self.after_add();
        }
    }

    /// Apre la finestra di dialogo del sistema; la finestra resta viva mentre si sceglie.
    fn pick(&mut self, what: Pick, cx: &mut Context<Self>) {
        if self.picking {
            return;
        }
        self.picking = true;
        cx.spawn(async move |app, cx| {
            let dialog = rfd::AsyncFileDialog::new();
            let picked = match what {
                Pick::Files => dialog.add_filter("Video", VIDEO_EXT).pick_files().await,
                Pick::Folder | Pick::Dest => dialog.pick_folder().await.map(|f| vec![f]),
            };
            let paths: Vec<PathBuf> = picked
                .into_iter()
                .flatten()
                .map(|f| f.path().to_path_buf())
                .collect();
            app.update(cx, |app, cx| {
                app.picking = false;
                match what {
                    Pick::Files | Pick::Folder => app.add_paths(&paths),
                    Pick::Dest => {
                        if let Some(p) = paths.first() {
                            app.config.choose_dest(p.display().to_string());
                            app.save_config();
                        }
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open_options(&mut self) {
        let c = &self.config;
        let account = (
            c.os_api_key.clone(),
            c.os_username.clone(),
            c.os_password.clone(),
        );
        self.options_opened_with = Some((SearchSettings::of(c), account));
        self.show_options = true;
    }

    /// Le opzioni si salvano a ogni modifica. Chiudendo, se è cambiato ciò che decide la ricerca
    /// la si rifà, e se è cambiato l'account OpenSubtitles si rifà l'accesso.
    fn close_options(&mut self) {
        self.show_options = false;
        self.save_config();
        let Some((search, account)) = self.options_opened_with.take() else {
            return;
        };
        let c = &self.config;
        if (
            c.os_api_key.clone(),
            c.os_username.clone(),
            c.os_password.clone(),
        ) != account
        {
            *self.session.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        if search != SearchSettings::of(c) && c.online && !self.files.is_empty() {
            self.start_search();
        }
    }

    fn toggle_options(&mut self) {
        if self.show_options {
            self.close_options();
        } else {
            self.open_options();
        }
    }

    /// La ricerca o il download dei sottotitoli è in corso.
    fn subs_working(&self) -> bool {
        self.sub_rows
            .iter()
            .any(|r| matches!(r.state, SubState::Searching | SubState::Downloading))
    }
}

/// Da rivedere: tutto ciò che non si può applicare così com'è. I file in attesa dei dati online non lo sono:
/// si sistemano da soli appena la ricerca risponde.
fn needs_review(s: &Status) -> bool {
    !matches!(s, Status::Ok | Status::Unchanged | Status::Waiting)
}

/// Il nome di un file il cui titolo si sta ancora cercando online viene dal solo nome del file e cambierà:
/// il file è in attesa, non pronto. Se la ricerca è fallita resta da rivedere, invece di passare in silenzio
/// con i dati del nome. I file corretti a mano non dipendono dalla ricerca.
fn mark_online_state(
    plan: &mut [PlanItem],
    mask: Option<&Mask>,
    groups: &[Group],
    overrides: &HashMap<PathBuf, MediaInfo>,
) {
    for item in plan.iter_mut() {
        if overrides.contains_key(&item.source) {
            continue;
        }
        let Some(group) = info_from_name(mask, &item.source)
            .and_then(|info| metadata::group_key(&info))
            .and_then(|key| groups.iter().find(|g| g.spec.key == key))
        else {
            continue;
        };
        match &group.state {
            GroupState::Loading => item.status = Status::Waiting,
            GroupState::Failed(e) if item.status == Status::Ok => {
                item.status = Status::NoOnlineData {
                    setup: matches!(e, Error::TmdbKeyMissing | Error::TmdbKeyInvalid),
                };
            }
            _ => {}
        }
    }
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Errori che valgono per tutti i file (chiave, account, limite): si mostrano una volta sola.
fn is_setup_error(e: &Error) -> bool {
    matches!(
        e,
        Error::TmdbKeyMissing
            | Error::TmdbKeyInvalid
            | Error::OsKeyMissing
            | Error::OsKeyInvalid
            | Error::OsAccountMissing
            | Error::OsLoginFailed
            | Error::OsDailyLimit
            | Error::Http(429)
    )
}

fn is_video(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| VIDEO_EXT.contains(&e.to_lowercase().as_str()))
}

#[cfg(test)]
mod state_tests {
    use super::*;

    #[test]
    fn solo_gli_stati_da_guardare_chiedono_revisione() {
        assert!(!needs_review(&Status::Ok));
        assert!(!needs_review(&Status::Unchanged));
        assert!(needs_review(&Status::Duplicate));
        assert!(needs_review(&Status::NoMatch));
        assert!(needs_review(&Status::Missing(vec!["t".into()])));
        assert!(!needs_review(&Status::Waiting), "si sistema da solo");
        assert!(needs_review(&Status::NoOnlineData { setup: false }));
    }

    #[test]
    fn senza_i_dati_online_un_file_non_e_pronto() {
        let path = PathBuf::from("/tmp/Twin.Peaks.S02E07.mkv");
        let info = info_from_name(None, &path).expect("nome riconosciuto");
        let spec = metadata::group_files([&info]).remove(0);
        let item = |status: Status| PlanItem {
            source: path.clone(),
            target: None,
            status,
        };
        let group = |state: GroupState| Group {
            spec: spec.clone(),
            candidates: Vec::new(),
            selected: 0,
            episodes: Vec::new(),
            state,
            generation: 0,
        };
        let run = |state: GroupState, status: Status, fixed: &HashMap<PathBuf, MediaInfo>| {
            let mut plan = vec![item(status)];
            mark_online_state(&mut plan, None, &[group(state)], fixed);
            plan.remove(0).status
        };
        let none = HashMap::new();
        assert_eq!(run(GroupState::Loading, Status::Ok, &none), Status::Waiting);
        assert_eq!(run(GroupState::Ready, Status::Ok, &none), Status::Ok);
        assert_eq!(
            run(GroupState::Failed(Error::NoResults), Status::Ok, &none),
            Status::NoOnlineData { setup: false }
        );
        assert_eq!(
            run(GroupState::Failed(Error::TmdbKeyMissing), Status::Ok, &none),
            Status::NoOnlineData { setup: true }
        );
        assert_eq!(
            run(
                GroupState::Failed(Error::NoResults),
                Status::Duplicate,
                &none
            ),
            Status::Duplicate,
            "un problema più preciso resta"
        );
        let fixed = HashMap::from([(path.clone(), info.clone())]);
        assert_eq!(
            run(GroupState::Loading, Status::Ok, &fixed),
            Status::Ok,
            "i dati corretti a mano non aspettano la ricerca"
        );
    }
}
