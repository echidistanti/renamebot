//! Finestra principale: elenco file, maschera, formati, anteprima della rinomina e sottotitoli.
//! Il lavoro lento (rete, spostamenti di file) gira in thread separati che rispondono con `Msg`.

use crate::ui::{self, Kind, muted};
use eframe::egui::{self, Margin, RichText, Stroke};
use renamebot::config::{Config, Preset, Provider, builtin_presets};
use renamebot::error::Error;
use renamebot::http::{Cached, Http, Ureq};
use renamebot::i18n::{Lang, files_word, tr};
use renamebot::mask::Mask;
use renamebot::metadata::{self, Candidate, Episode, GroupSpec};
use renamebot::ops::{self, Action, Batch, History, Report};
use renamebot::plan::{Formats, PlanItem, Status, build_plan, info_from_name};
use renamebot::subs::{self, Client, Session, SubCandidate};
use renamebot::template::{Fields, MediaInfo, Template};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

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

/// Canale verso la finestra: ogni messaggio risveglia l'interfaccia.
#[derive(Clone)]
struct Notify {
    tx: Sender<Msg>,
    ctx: egui::Context,
}

impl Notify {
    fn send(&self, m: Msg) -> bool {
        let ok = self.tx.send(m).is_ok();
        self.ctx.request_repaint();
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

/// Il riquadro per correggere a mano i dati di un file.
struct Editing {
    path: PathBuf,
    fields: Fields,
}

enum Busy {
    Applying(usize, usize),
    Undoing,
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
    options_button: Option<egui::Rect>,
    /// Le impostazioni di ricerca e l'account OpenSubtitles com'erano all'apertura delle opzioni.
    options_opened_with: Option<(SearchSettings, (String, String, String))>,
    /// Nome del preset da salvare, mentre lo si scrive.
    save_as: Option<String>,
    /// Dati corretti a mano, per file: prendono il posto di quelli riconosciuti.
    overrides: HashMap<PathBuf, MediaInfo>,
    editing: Option<Editing>,
    history: History,
    history_path: Option<PathBuf>,
    notice: Option<Notice>,
    busy: Option<Busy>,
    meta_http: Arc<dyn Http>,
    subs_http: Arc<dyn Http>,
    groups: Vec<Group>,
    /// Titoli di ricerca scritti a mano, per gruppo: restano anche quando si aggiungono file.
    queries: HashMap<String, String>,
    /// Il titolo di un gruppo mentre lo si corregge: chiave del gruppo e testo.
    query_edit: Option<(String, String)>,
    /// Il campo del titolo appena aperto prende il fuoco al prossimo disegno.
    focus_query: bool,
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
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, open: Vec<PathBuf>) -> Self {
        let history_path = History::default_path();
        let history = history_path
            .as_deref()
            .map(History::load)
            .unwrap_or_default();
        let config_path = Config::default_path();
        let config = config_path.as_deref().map(Config::load).unwrap_or_default();
        let cache_dir = Cached::<Ureq>::default_dir()
            .unwrap_or_else(|| std::env::temp_dir().join("renamebot-http"));
        let week = Duration::from_secs(7 * 24 * 3600);
        let (tx, rx) = channel();
        let mut app = Self {
            config,
            config_path,
            files: Vec::new(),
            plan: Vec::new(),
            plan_key: String::new(),
            mask_error: None,
            format_error: None,
            show_options: false,
            options_button: None,
            options_opened_with: None,
            save_as: None,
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
            focus_query: false,
            generation: 0,
            only_review: false,
            confirm_clear: false,
            revision: 0,
            notify: Notify {
                tx,
                ctx: cc.egui_ctx.clone(),
            },
            rx,
            view: View::Rename,
            sub_lang: None,
            sub_rows: Vec::new(),
            session: Arc::new(Mutex::new(None)),
        };
        app.sub_lang = LANGS.iter().position(|(c, _)| *c == app.config.sub_lang);
        for p in open {
            app.add_path(&p);
        }
        app.after_add();
        app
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

    /// La conferma di "Svuota elenco" quando ci sono dati corretti a mano.
    fn clear_modal(&mut self, ctx: &egui::Context) {
        if !self.confirm_clear {
            return;
        }
        let l = self.lang();
        let n = self.overrides.len();
        let mut confirm = false;
        let mut cancel = false;
        let resp = egui::Modal::new(egui::Id::NULL.with("clear"))
            .frame(
                egui::Frame::new()
                    .fill(ui::CARD)
                    .stroke(Stroke::new(1.0, ui::LINE))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui::heading(ui, tr(l, "clear_title"));
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(muted(format!(
                        "{} {n} {} {}",
                        tr(l, "clear_body_a"),
                        files_word(l, n),
                        tr(l, "clear_body_b")
                    )))
                    .wrap(),
                );
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    // I due pulsanti a destra, Annulla per primo: la Tab lo incontra prima di Svuota.
                    let pill = |ui: &egui::Ui, t: &str| {
                        ui.painter()
                            .layout_no_wrap(
                                t.to_owned(),
                                egui::FontId::proportional(14.0),
                                ui::TEXT,
                            )
                            .size()
                            .x
                            + 14.0 * 0.95 * 2.0
                    };
                    let need = pill(ui, tr(l, "cancel"))
                        + pill(ui, tr(l, "clear"))
                        + ui.spacing().item_spacing.x;
                    ui.add_space((ui.available_width() - need).max(0.0));
                    cancel = ui::button(ui, tr(l, "cancel"), Kind::Soft).clicked();
                    confirm = ui::button(ui, tr(l, "clear"), Kind::Primary).clicked();
                });
            });
        if confirm {
            self.confirm_clear = false;
            self.clear_all();
        } else if cancel || resp.should_close() {
            self.confirm_clear = false;
        }
    }

    /// Dopo aver aggiunto file: con i dati online attivi la ricerca riparte (la cache la rende leggera).
    fn after_add(&mut self) {
        if self.config.online && !self.files.is_empty() {
            self.start_search();
        }
    }

    fn pick_files(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter("Video", VIDEO_EXT)
            .pick_files()
        {
            for p in paths {
                self.add_path(&p);
            }
            self.after_add();
        }
    }

    fn pick_folder(&mut self) {
        if let Some(p) = rfd::FileDialog::new().pick_folder() {
            self.add_path(&p);
            self.after_add();
        }
    }

    fn accept_drops(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if dropped.is_empty() || self.busy.is_some() {
            return;
        }
        for p in dropped {
            self.add_path(&p);
        }
        self.after_add();
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (open, esc, comma, undo, enter) = ctx.input(|i| {
            let cmd = i.modifiers.command;
            (
                cmd && i.key_pressed(egui::Key::O),
                i.key_pressed(egui::Key::Escape),
                cmd && i.key_pressed(egui::Key::Comma),
                cmd && !i.modifiers.shift && i.key_pressed(egui::Key::Z),
                cmd && i.key_pressed(egui::Key::Enter),
            )
        });
        let idle = self.busy.is_none();
        if open && idle {
            self.pick_files();
        }
        if comma {
            self.toggle_options();
        }
        if esc {
            if self.show_options {
                self.close_options();
            }
            self.save_as = None;
            self.editing = None;
            self.query_edit = None;
            self.confirm_clear = false;
        }
        // Mentre si scrive in un campo Ctrl+Z annulla il testo, e nessuna scorciatoia deve partire.
        let free = !ctx.egui_wants_keyboard_input()
            && self.editing.is_none()
            && !self.show_options
            && !self.confirm_clear;
        if !(free && idle) {
            return;
        }
        // Ctrl+V con dei percorsi li aggiunge, come un trascinamento.
        let pasted: Vec<PathBuf> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Paste(t) => Some(renamebot::fsx::pasted_paths(t)),
                    _ => None,
                })
                .flatten()
                .collect()
        });
        if !pasted.is_empty() {
            let before = self.files.len();
            // A differenza di un trascinamento, un testo può nominare file che non esistono.
            for p in pasted.iter().filter(|p| p.exists()) {
                self.add_path(p);
            }
            if self.files.len() > before {
                self.after_add();
            }
        }
        if undo && !self.history.batches.is_empty() {
            self.start_undo();
        }
        if enter {
            let working = self
                .sub_rows
                .iter()
                .any(|r| matches!(r.state, SubState::Searching | SubState::Downloading));
            match self.view {
                View::Rename if !working => self.start_apply(),
                View::Subs if !working => self.sub_download(),
                _ => {}
            }
        }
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

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let l = self.lang();
        let idle = self.busy.is_none();
        ui.horizontal(|ui| {
            ui.add_enabled_ui(idle, |ui| {
                if ui::pill(ui, tr(l, "add_files"), Kind::Soft, 15.0)
                    .on_hover_text(tr(l, "tip_add_files"))
                    .clicked()
                {
                    self.pick_files();
                }
                if ui::pill(ui, tr(l, "add_folder"), Kind::Soft, 15.0)
                    .on_hover_text(tr(l, "tip_add_folder"))
                    .clicked()
                {
                    self.pick_folder();
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let kind = if self.show_options {
                    Kind::Selected
                } else {
                    Kind::Soft
                };
                let button =
                    ui::pill(ui, tr(l, "options"), kind, 15.0).on_hover_text(tr(l, "tip_options"));
                self.options_button = Some(button.rect);
                if button.clicked() {
                    self.toggle_options();
                }
            });
        });
    }

    /// Le schede e, a destra, quanti file ci sono e come svuotare l'elenco.
    fn tabs_row(&mut self, ui: &mut egui::Ui) {
        let l = self.lang();
        ui.horizontal(|ui| {
            for (view, key) in [(View::Rename, "tab_rename"), (View::Subs, "tab_subs")] {
                if ui::tab(ui, tr(l, key), self.view == view).clicked() {
                    self.view = view;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.files.is_empty() {
                    ui.add_enabled_ui(self.busy.is_none(), |ui| {
                        if ui::button(ui, tr(l, "clear"), Kind::Soft).clicked() {
                            self.request_clear();
                        }
                    });
                    let n = self.files.len();
                    ui.label(muted(format!("{n} {}", files_word(l, n))));
                }
            });
        });
    }

    fn empty_card(&mut self, ui: &mut egui::Ui, hovering: bool) {
        let l = self.lang();
        let drop = ui::drop_works();
        ui.add_space((ui.available_height() * 0.12).max(0.0));
        let outline = if hovering {
            Stroke::new(1.5, ui::ACCENT)
        } else {
            Stroke::new(1.0, ui::LINE)
        };
        ui::card(ui, outline, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(18.0);
                ui::empty_icon(ui, hovering);
                ui.add_space(8.0);
                let (title, body) = if drop {
                    ("drop_title", "drop_body")
                } else {
                    ("open_title", "open_body")
                };
                let title = if hovering {
                    tr(l, "drop_release")
                } else {
                    tr(l, title)
                };
                ui.label(RichText::new(title).size(19.0).strong());
                ui.label(muted(tr(l, body)));
                ui.add_space(14.0);
                // Due pulsanti centrati: la loro larghezza decide il margine a sinistra.
                let w = 300.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(w, 40.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        if ui::pill(ui, tr(l, "add_files"), Kind::Primary, 15.0).clicked() {
                            self.pick_files();
                        }
                        if ui::pill(ui, tr(l, "add_folder"), Kind::Soft, 15.0).clicked() {
                            self.pick_folder();
                        }
                    },
                );
                ui.add_space(18.0);
            });
        });
    }

    /// Riconoscimento: dati online, titoli trovati e, per i nomi insoliti, la maschera.
    fn recognition_card(&mut self, ui: &mut egui::Ui) {
        let l = self.lang();
        ui::card(ui, Stroke::new(1.0, ui::LINE), |ui| {
            ui.horizontal(|ui| {
                ui::heading(ui, tr(l, "card_reading"));
                if self.config.online {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(!self.files.is_empty(), |ui| {
                            if ui::button(ui, tr(l, "search_again"), Kind::Ghost).clicked() {
                                self.start_search();
                            }
                        });
                    });
                }
            });
            ui.add_space(2.0);
            if ui
                .checkbox(
                    &mut self.config.online,
                    RichText::new(tr(l, "online")).strong(),
                )
                .on_hover_text(tr(l, "online_help"))
                .changed()
            {
                self.revision += 1;
                self.save_config();
                self.after_add();
            }
            if self.config.online {
                self.groups_ui(ui);
            }
            ui.add_space(8.0);
            ui.separator();
            // La maschera serve solo ai nomi che il riconoscimento automatico non capisce:
            // chiusa finché è vuota, e il titolo dice quale maschera è attiva.
            let mask = self.config.mask.trim();
            let header = if mask.is_empty() {
                tr(l, "mask_section").to_string()
            } else {
                format!("{}: {mask}", tr(l, "mask"))
            };
            egui::CollapsingHeader::new(RichText::new(header).size(13.5))
                .icon(ui::collapsing_chevron)
                .id_salt("mask_section")
                .default_open(!mask.is_empty())
                .open(self.mask_error.is_some().then_some(true))
                .show(ui, |ui| {
                    let label = ui.label(muted(tr(l, "mask")));
                    let r = ui
                        .add(
                            egui::TextEdit::singleline(&mut self.config.mask)
                                .font(egui::TextStyle::Monospace)
                                .hint_text(tr(l, "mask_hint"))
                                .desired_width(f32::INFINITY),
                        )
                        .labelled_by(label.id);
                    edit_menu(l, &r, false);
                    ui.add(egui::Label::new(muted(tr(l, "mask_help"))).wrap());
                });
            if let Some(e) = &self.mask_error {
                ui.label(RichText::new(e).size(13.0).color(ui::DANGER));
            }
        });
    }

    /// Un gruppo per titolo. Con dei risultati basta la tendina, perché il titolo trovato è già
    /// scritto lì; senza, si vede il titolo cercato. La matita cerca con un titolo diverso.
    fn groups_ui(&mut self, ui: &mut egui::Ui) {
        let l = self.lang();
        // Un errore che vale per tutti (la chiave) si scrive una volta sola, non sotto ogni titolo.
        let setup = self.groups.iter().find_map(|g| match &g.state {
            GroupState::Failed(e) if is_setup_error(e) => Some(e.localized(l)),
            _ => None,
        });
        if let Some(e) = &setup {
            ui.label(RichText::new(e).size(13.0).color(ui::DANGER));
        }
        let mut pick: Option<(usize, usize)> = None;
        let mut search: Option<(String, String)> = None;
        let mut edit: Option<(String, String)> = None;
        let mut cancel = false;
        let focus = std::mem::take(&mut self.focus_query);
        for (gi, g) in self.groups.iter().enumerate() {
            ui.add_space(6.0);
            let editing = self
                .query_edit
                .as_mut()
                .filter(|(k, _)| *k == g.spec.key)
                .map(|(_, t)| t);
            let pencil = |ui: &mut egui::Ui, edit: &mut Option<(String, String)>| {
                if ui::icon_button(ui, ui::Icon::Pencil, false, 24.0, tr(l, "query_edit")).clicked()
                {
                    *edit = Some((g.spec.key.clone(), g.spec.query.clone()));
                }
            };
            // In ogni riga i controlli nascono nell'ordine in cui si leggono, così la Tab va da sinistra a destra;
            // lo spazio per quelli a destra si misura prima.
            if let Some(text) = editing {
                ui.horizontal(|ui| {
                    let gap = ui.spacing().item_spacing.x;
                    let search_w = ui
                        .painter()
                        .layout_no_wrap(
                            tr(l, "search").to_owned(),
                            egui::FontId::proportional(14.0),
                            ui::TEXT,
                        )
                        .size()
                        .x
                        + 14.0 * 0.95 * 2.0;
                    let r = ui.add(
                        egui::TextEdit::singleline(text)
                            .hint_text(tr(l, "query_hint"))
                            .desired_width(
                                (ui.available_width() - search_w - 26.0 - gap * 2.0).max(60.0),
                            ),
                    );
                    edit_menu(l, &r, false);
                    if focus {
                        r.request_focus();
                    }
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let go = ui::button(ui, tr(l, "search"), Kind::Primary).clicked();
                    if ui::close(ui, tr(l, "cancel")).clicked() {
                        cancel = true;
                    }
                    if go || enter {
                        search = Some((g.spec.key.clone(), text.clone()));
                    }
                });
                ui.add_space(4.0);
            } else if g.candidates.is_empty() {
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 24.0 - ui.spacing().item_spacing.x).max(0.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(w, 24.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            // Tiene la matita sul bordo destro anche con un titolo corto.
                            ui.set_min_width(w);
                            if g.state == GroupState::Loading {
                                ui.add(egui::Spinner::new().size(14.0).color(ui::MUTED));
                            }
                            ui.add(
                                egui::Label::new(RichText::new(&g.spec.query).strong()).truncate(),
                            );
                        },
                    );
                    pencil(ui, &mut edit);
                });
            }
            if let GroupState::Failed(e) = &g.state
                && !is_setup_error(e)
            {
                let mut text = e.localized(l);
                if *e == Error::NoResults {
                    text = format!("{text}: {}", tr(l, "fix_query"));
                }
                ui.add(egui::Label::new(RichText::new(text).size(13.0).color(ui::DANGER)).wrap());
            }
            if !g.candidates.is_empty() {
                let mut sel = g.selected;
                ui.horizontal(|ui| {
                    let gap = ui.spacing().item_spacing.x;
                    let loading = g.state == GroupState::Loading;
                    let spinner = if loading { 14.0 + gap } else { 0.0 };
                    egui::ComboBox::from_id_salt(("cand", gi))
                        .icon(ui::combo_chevron)
                        .width((ui.available_width() - 24.0 - gap - spinner).max(60.0))
                        .truncate()
                        .selected_text(g.candidates[g.selected].label())
                        .show_ui(ui, |ui| {
                            for (i, c) in g.candidates.iter().enumerate() {
                                ui.selectable_value(&mut sel, i, c.label());
                            }
                        });
                    if loading {
                        ui.add(egui::Spinner::new().size(14.0).color(ui::MUTED));
                    }
                    pencil(ui, &mut edit);
                });
                if sel != g.selected {
                    pick = Some((gi, sel));
                }
            }
        }
        if let Some((gi, sel)) = pick {
            self.select_candidate(gi, sel);
        }
        if cancel {
            self.query_edit = None;
        }
        if let Some(e) = edit {
            self.query_edit = Some(e);
            self.focus_query = true;
        }
        if let Some((key, text)) = search {
            self.search_group(&key, &text);
        }
    }

    /// Formato dei nomi: il preset in vista, i modelli da aprire solo per cambiarli.
    fn format_card(&mut self, ui: &mut egui::Ui) {
        let l = self.lang();
        let presets = self.presets();
        let builtin = builtin_presets().len();
        let current = presets
            .iter()
            .position(|p| p.episode == self.config.fmt_episode && p.movie == self.config.fmt_movie);
        ui::card(ui, Stroke::new(1.0, ui::LINE), |ui| {
            ui::heading(ui, tr(l, "card_format"));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let label = ui.label(muted(tr(l, "preset")));
                let mut pick = current;
                egui::ComboBox::from_id_salt("preset")
                    .icon(ui::combo_chevron)
                    .width(150.0)
                    .selected_text(
                        current
                            .map(|i| presets[i].name.as_str())
                            .unwrap_or(tr(l, "preset_custom")),
                    )
                    .show_ui(ui, |ui| {
                        for (i, p) in presets.iter().enumerate() {
                            ui.selectable_value(&mut pick, Some(i), p.name.as_str());
                        }
                    })
                    .response
                    .labelled_by(label.id);
                if pick != current
                    && let Some(i) = pick
                {
                    self.config.fmt_episode = presets[i].episode.clone();
                    self.config.fmt_movie = presets[i].movie.clone();
                }
                if ui::button(ui, tr(l, "preset_save_as"), Kind::Soft).clicked() {
                    let name = current
                        .filter(|&i| i >= builtin)
                        .map(|i| presets[i].name.clone());
                    self.save_as = Some(name.unwrap_or_default());
                }
                let user = current.filter(|&i| i >= builtin);
                if let Some(i) = user
                    && ui::button(ui, tr(l, "preset_delete"), Kind::Ghost).clicked()
                {
                    self.config.presets.remove(i - builtin);
                    self.save_config();
                }
            });
            let mut save = None;
            let mut cancel = false;
            if let Some(name) = &mut self.save_as {
                ui.horizontal(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(name)
                            .hint_text(tr(l, "preset_name"))
                            .desired_width(170.0),
                    );
                    edit_menu(l, &r, false);
                    r.request_focus();
                    let ok = !name.trim().is_empty();
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    ui.add_enabled_ui(ok, |ui| {
                        if ui::button(ui, tr(l, "save"), Kind::Primary).clicked() || (enter && ok) {
                            save = Some(name.trim().to_string());
                        }
                    });
                    if ui::close(ui, tr(l, "cancel")).clicked() {
                        cancel = true;
                    }
                });
            }
            if let Some(name) = save {
                self.config.upsert_preset(Preset {
                    name,
                    episode: self.config.fmt_episode.clone(),
                    movie: self.config.fmt_movie.clone(),
                });
                self.save_as = None;
                self.save_config();
            }
            if cancel {
                self.save_as = None;
            }
            ui.add_space(2.0);
            egui::CollapsingHeader::new(RichText::new(tr(l, "fmt_custom")).size(13.5))
                .icon(ui::collapsing_chevron)
                .id_salt("formats")
                .default_open(current.is_none())
                .open(self.format_error.is_some().then_some(true))
                .show(ui, |ui| {
                    for (key, text) in [
                        ("fmt_episode", &mut self.config.fmt_episode),
                        ("fmt_movie", &mut self.config.fmt_movie),
                    ] {
                        let label = ui.label(muted(tr(l, key)));
                        let r = ui
                            .add(
                                egui::TextEdit::multiline(text)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY),
                            )
                            .labelled_by(label.id);
                        edit_menu(l, &r, false);
                    }
                    ui.add_space(4.0);
                    egui::CollapsingHeader::new(muted(tr(l, "placeholders")))
                        .icon(ui::collapsing_chevron)
                        .id_salt("placeholders")
                        .show(ui, |ui| {
                            egui::Grid::new("ph")
                                .num_columns(2)
                                .spacing([12.0, 4.0])
                                .show(ui, |ui| {
                                    for (code, key) in [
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
                                    ] {
                                        ui.label(
                                            RichText::new(code).monospace().color(ui::ACCENT_TEXT),
                                        );
                                        ui.label(muted(tr(l, key)));
                                        ui.end_row();
                                    }
                                });
                        });
                });
            if let Some(e) = &self.format_error {
                ui.label(
                    RichText::new(format!("{}: {e}", tr(l, "errors")))
                        .size(13.0)
                        .color(ui::DANGER),
                );
            }
        });
    }

    /// Dove vanno i file e come: un solo menu per la cartella, Sposta o Copia, i file collegati.
    fn dest_card(&mut self, ui: &mut egui::Ui) {
        let l = self.lang();
        let mut picked: Option<String> = None;
        let mut choose = false;
        let mut changed = false;
        ui::card(ui, Stroke::new(1.0, ui::LINE), |ui| {
            ui::heading(ui, tr(l, "dest"));
            ui.add_space(4.0);
            let next = self.config.dest.trim().is_empty();
            let width = ui.available_width();
            let fit = ((width - 40.0) / 7.2).max(16.0) as usize;
            let current = if next {
                tr(l, "dest_next").to_string()
            } else {
                elide_middle(&self.config.dest, fit)
            };
            egui::ComboBox::from_id_salt("dest")
                .icon(ui::combo_chevron)
                .width(width)
                .selected_text(current)
                .show_ui(ui, |ui| {
                    if ui.selectable_label(next, tr(l, "dest_next")).clicked() {
                        picked = Some(String::new());
                    }
                    if !self.config.recent_dests.is_empty() {
                        ui.separator();
                        ui.label(muted(tr(l, "dest_recent")).size(12.0));
                        for d in &self.config.recent_dests {
                            let on = !next && *d == self.config.dest;
                            if ui
                                .selectable_label(on, elide_middle(d, 56))
                                .on_hover_text(d)
                                .clicked()
                            {
                                picked = Some(d.clone());
                            }
                        }
                    }
                    ui.separator();
                    if ui.selectable_label(false, tr(l, "dest_choose")).clicked() {
                        choose = true;
                    }
                });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let actions = [Action::Move, Action::Copy];
                let current = actions
                    .iter()
                    .position(|a| *a == self.config.action)
                    .unwrap_or(0);
                if let Some(i) = ui::segmented(ui, &[tr(l, "act_move"), tr(l, "act_copy")], current)
                {
                    self.config.action = actions[i];
                    changed = true;
                }
                ui.add_space(6.0);
                if ui
                    .checkbox(&mut self.config.with_sidecars, tr(l, "sidecars"))
                    .on_hover_text(tr(l, "tip_sidecars"))
                    .changed()
                {
                    changed = true;
                }
            });
        });
        if choose && let Some(p) = rfd::FileDialog::new().pick_folder() {
            picked = Some(p.display().to_string());
        }
        match picked {
            Some(d) if d.is_empty() => {
                self.config.dest.clear();
                changed = true;
            }
            Some(d) => {
                self.config.choose_dest(d);
                changed = true;
            }
            None => {}
        }
        if changed {
            self.save_config();
        }
    }

    /// Testo, colore, suggerimento completo e, per gli stati da rivedere, il rimedio in breve.
    fn status_look(
        &self,
        s: &Status,
    ) -> (String, egui::Color32, &'static str, Option<&'static str>) {
        let l = self.lang();
        match s {
            Status::Ok => (tr(l, "st_ok").into(), ui::SUCCESS, "tip_ok", None),
            Status::Unchanged => (tr(l, "st_same").into(), ui::MUTED, "tip_same", None),
            Status::Exists => (
                tr(l, "st_exists").into(),
                ui::WARN,
                "tip_exists",
                Some("fix_exists"),
            ),
            Status::Duplicate => (tr(l, "st_dup").into(), ui::WARN, "tip_dup", Some("fix_dup")),
            Status::NoMatch => (
                tr(l, "st_nomatch").into(),
                ui::DANGER,
                "tip_nomatch",
                Some("fix_nomatch"),
            ),
            Status::Missing(f) => {
                let fields: Vec<String> = f.iter().map(|x| format!("{{{x}}}")).collect();
                (
                    format!("{} {}", tr(l, "st_missing"), fields.join(" ")),
                    ui::DANGER,
                    "tip_missing",
                    Some("fix_missing"),
                )
            }
            Status::Waiting => (tr(l, "st_waiting").into(), ui::MUTED, "tip_waiting", None),
            Status::NoOnlineData { setup: false } => (
                tr(l, "st_no_online").into(),
                ui::WARN,
                "tip_no_online",
                Some("fix_no_online"),
            ),
            Status::NoOnlineData { setup: true } => (
                tr(l, "st_no_online").into(),
                ui::WARN,
                "tip_no_online_setup",
                Some("fix_no_online_setup"),
            ),
        }
    }

    /// Apre il riquadro di correzione con i dati che il file ha adesso.
    fn open_editor(&mut self, path: PathBuf) {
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
        self.editing = Some(Editing {
            fields: Fields::from_info(&info),
            path,
        });
    }

    /// Riquadro per correggere a mano i dati di un file, con il nome che ne risulterà.
    fn edit_modal(&mut self, ctx: &egui::Context) {
        let l = self.lang();
        let Some(ed) = &self.editing else { return };
        let path = ed.path.clone();
        let parsed = ed.fields.parse();
        let had_override = self.overrides.contains_key(&path);
        // Il nome che risulterà, con le stesse regole dell'anteprima.
        let preview = parsed.as_ref().ok().and_then(|info| {
            let e = Template::parse(&self.config.fmt_episode).ok()?;
            let m = Template::parse(&self.config.fmt_movie).ok()?;
            let dest = self.config.dest.trim();
            let dest = (!dest.is_empty()).then(|| PathBuf::from(dest));
            let item = build_plan(
                std::slice::from_ref(&path),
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
        });
        let preview_look = preview.as_ref().map(|(_, st)| self.status_look(st));
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();

        enum Choice {
            Apply(MediaInfo),
            Reset,
            Cancel,
        }
        let mut choice = None;
        let ed = self.editing.as_mut().expect("controllato sopra");
        let resp = egui::Modal::new(egui::Id::NULL.with("edit"))
            .frame(
                egui::Frame::new()
                    .fill(ui::CARD)
                    .stroke(Stroke::new(1.0, ui::LINE))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(Margin::same(18)),
            )
            .show(ctx, |ui| {
                ui.set_width(540.0);
                ui::heading(ui, tr(l, "edit_title"));
                ui.add(egui::Label::new(muted(&name)).truncate());
                ui.add(egui::Label::new(muted(tr(l, "edit_help")).size(12.0)).wrap());
                ui.add_space(8.0);
                egui::Grid::new("edit_grid")
                    .num_columns(2)
                    .min_col_width(150.0)
                    .spacing([18.0, 10.0])
                    .show(ui, |ui| {
                        for (key, field, width) in [
                            ("f_n", &mut ed.fields.n, 340.0),
                            ("f_y", &mut ed.fields.y, 90.0),
                            ("f_s", &mut ed.fields.s, 90.0),
                            ("f_e", &mut ed.fields.e, 90.0),
                            ("f_t", &mut ed.fields.t, 340.0),
                        ] {
                            let label = ui.label(muted(tr(l, key)));
                            let r = ui
                                .add(egui::TextEdit::singleline(field).desired_width(width))
                                .labelled_by(label.id);
                            edit_menu(l, &r, false);
                            ui.end_row();
                        }
                    });
                if let Err(bad) = &parsed {
                    let key = match *bad {
                        "y" => "f_y",
                        "s" => "f_s",
                        _ => "f_e",
                    };
                    ui.label(
                        RichText::new(format!("{}: {}", tr(l, key), tr(l, "f_invalid")))
                            .size(13.0)
                            .color(ui::DANGER),
                    );
                }
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);
                ui.label(muted(tr(l, "f_result")));
                if let (Some((shown, _)), Some((text, color, tip, _))) = (&preview, &preview_look) {
                    ui.horizontal(|ui| {
                        ui::chip(ui, text, *color).on_hover_text(tr(l, tip));
                        ui.add(
                            egui::Label::new(
                                RichText::new(shown.clone().unwrap_or_else(|| "—".into()))
                                    .size(14.0),
                            )
                            .truncate(),
                        );
                    });
                }
                ui.add_space(14.0);
                // Invio applica, come il pulsante principale; Esc annulla.
                if ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && let Ok(info) = &parsed
                {
                    choice = Some(Choice::Apply(info.clone()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_enabled_ui(parsed.is_ok(), |ui| {
                        if ui::button(ui, tr(l, "apply_edit"), Kind::Primary).clicked()
                            && let Ok(info) = &parsed
                        {
                            choice = Some(Choice::Apply(info.clone()));
                        }
                    });
                    if ui::button(ui, tr(l, "cancel"), Kind::Soft).clicked() {
                        choice = Some(Choice::Cancel);
                    }
                    if had_override && ui::button(ui, tr(l, "reset"), Kind::Ghost).clicked() {
                        choice = Some(Choice::Reset);
                    }
                });
            });
        if resp.should_close() && choice.is_none() {
            choice = Some(Choice::Cancel);
        }
        match choice {
            Some(Choice::Apply(info)) => {
                self.overrides.insert(path, info);
                self.editing = None;
                self.revision += 1;
            }
            Some(Choice::Reset) => {
                self.overrides.remove(&path);
                self.editing = None;
                self.revision += 1;
            }
            Some(Choice::Cancel) => self.editing = None,
            None => {}
        }
    }

    /// L'anteprima riempie lo spazio che resta; si disegnano solo le righe in vista, più una sopra e una sotto.
    /// In prima riga il nome nuovo del file e, se serve, lo stato; sotto la cartella d'arrivo oppure, per i file
    /// da rivedere, come rimediare.
    fn preview_card(&mut self, ui: &mut egui::Ui) {
        const ROW: f32 = 50.0;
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
        let mut remove: Option<PathBuf> = None;
        let mut edit: Option<PathBuf> = None;
        let mut toggle_filter = false;
        egui::Frame::new()
            .fill(ui::CARD)
            .stroke(Stroke::new(1.0, ui::LINE))
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(ui.available_height());
                ui.horizontal(|ui| {
                    ui::heading(ui, tr(l, "card_preview"));
                    ui.add_space(6.0);
                    ui::chip(ui, &format!("{ready} {}", tr(l, "sum_ready")), ui::SUCCESS);
                    if waiting > 0 {
                        ui::chip(
                            ui,
                            &format!("{waiting} {}", tr(l, "sum_waiting")),
                            ui::MUTED,
                        )
                        .on_hover_text(tr(l, "tip_waiting"));
                    }
                    if review > 0 {
                        let tip = if self.only_review {
                            "show_all"
                        } else {
                            "show_review"
                        };
                        let text = format!("{review} {}", tr(l, "sum_review"));
                        if ui::chip_toggle(ui, &text, ui::WARN, self.only_review)
                            .on_hover_text(tr(l, tip))
                            .clicked()
                        {
                            toggle_filter = true;
                        }
                    }
                    if same > 0 {
                        ui::chip(ui, &format!("{same} {}", tr(l, "sum_same")), ui::MUTED);
                    }
                });
                ui.add_space(6.0);
                let width = ui.available_width();
                // Le intestazioni delle due colonne, allineate a quelle delle righe.
                let (head, _) =
                    ui.allocate_exact_size(egui::vec2(width, 18.0), egui::Sense::hover());
                let (old_col, _, new_col, _) = queue_columns(head.shrink2(egui::vec2(8.0, 0.0)));
                for (col, key) in [(old_col, "col_old"), (new_col, "col_new")] {
                    ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(col)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    )
                    .label(RichText::new(tr(l, key)).size(12.0).color(ui::MUTED));
                }
                ui.spacing_mut().item_spacing.y = 0.0;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_viewport(ui, |ui, viewport| {
                        ui.set_height(ROW * rows.len() as f32);
                        let origin = ui.max_rect().left_top();
                        // Una riga in più sopra e una sotto quelle in vista: la Tab ci arriva, e il pulsante che
                        // prende il fuoco fa scorrere l'elenco (ui::keep_in_view). Così con la tastiera si
                        // raggiunge ogni riga, non solo quelle che stanno nella finestra.
                        let first =
                            ((viewport.min.y / ROW).floor().max(0.0) as usize).saturating_sub(1);
                        let last =
                            ((viewport.max.y / ROW).ceil().max(0.0) as usize + 1).min(rows.len());
                        for (k, &row) in rows.iter().enumerate().take(last).skip(first) {
                            let item = &self.plan[row];
                            let slot = egui::Rect::from_min_size(
                                origin + egui::vec2(0.0, k as f32 * ROW),
                                egui::vec2(width, ROW),
                            );
                            // Un identificativo per file, non per posizione: scorrendo, il fuoco resta sul
                            // pulsante giusto.
                            let mut slot_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .scope_id(ui.make_persistent_id(("preview_row", &item.source)))
                                    .max_rect(slot),
                            );
                            let ui = &mut slot_ui;
                            let (rect, resp) = ui
                                .allocate_exact_size(egui::vec2(width, ROW), egui::Sense::hover());
                            if k > 0 {
                                ui.painter().hline(
                                    rect.x_range(),
                                    rect.top(),
                                    Stroke::new(1.0, ui::LINE),
                                );
                            }
                            if resp.hovered() {
                                ui.painter().rect_filled(
                                    rect.shrink(1.0),
                                    egui::CornerRadius::same(8),
                                    ui::PANEL,
                                );
                            }
                            let inner = rect.shrink2(egui::vec2(8.0, 4.0));
                            let (old_col, arrow_col, new_col, buttons) = queue_columns(inner);
                            // Matita e "x" nell'ordine in cui si leggono, così la Tab va da sinistra a destra.
                            let button = egui::vec2(26.0, 26.0);
                            let remove_rect = egui::Rect::from_center_size(
                                egui::pos2(buttons.right() - 13.0, buttons.center().y),
                                button,
                            );
                            let edit_rect = remove_rect.translate(egui::vec2(-34.0, 0.0));
                            let manual = self.overrides.contains_key(&item.source);
                            if ui::icon_button(
                                &mut ui.new_child(egui::UiBuilder::new().max_rect(edit_rect)),
                                ui::Icon::Pencil,
                                manual,
                                26.0,
                                tr(l, "edit"),
                            )
                            .clicked()
                            {
                                edit = Some(item.source.clone());
                            }
                            if ui::close(
                                &mut ui.new_child(egui::UiBuilder::new().max_rect(remove_rect)),
                                tr(l, "remove"),
                            )
                            .clicked()
                            {
                                remove = Some(item.source.clone());
                            }
                            // Colonna di sinistra: il nome che il file ha adesso.
                            ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(old_col)
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                            )
                            .add(
                                egui::Label::new(
                                    RichText::new(file_name(&item.source))
                                        .size(14.0)
                                        .color(ui::MUTED),
                                )
                                .truncate(),
                            );
                            // La freccia sta all'altezza dei due nomi; è decorativa, quindi più spenta del testo.
                            ui::draw_icon(
                                ui.painter(),
                                egui::pos2(arrow_col.center().x, inner.top() + 9.0),
                                ui::Icon::ArrowRight,
                                ui::MUTED.gamma_multiply(0.6),
                            );
                            // Colonna di destra. In alto il nome nuovo e, solo dove c'è qualcosa da sapere, il chip
                            // dello stato; in basso, su tutta la larghezza, la cartella oppure il rimedio.
                            let (name_line, small_line) =
                                new_col.split_top_bottom_at_y(new_col.top() + 21.0);
                            let (text, color, tip, fix) = self.status_look(&item.status);
                            let mut top = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(name_line)
                                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
                            );
                            if item.status != Status::Ok {
                                ui::chip(&mut top, &text, color).on_hover_text(tr(l, tip));
                                top.add_space(8.0);
                            }
                            let (name, folder) = match &item.target {
                                Some(t) => {
                                    let shown = item
                                        .source
                                        .parent()
                                        .and_then(|b| t.strip_prefix(b).ok())
                                        .unwrap_or(t);
                                    let folder = shown
                                        .parent()
                                        .map(|p| {
                                            format!("{}{}", p.display(), std::path::MAIN_SEPARATOR)
                                        })
                                        .filter(|p| p.len() > 1);
                                    // Il nome in attesa dei dati online è provvisorio: si scrive più spento.
                                    let ink = if item.status == Status::Waiting {
                                        ui::MUTED
                                    } else {
                                        ui::TEXT
                                    };
                                    (RichText::new(file_name(shown)).color(ink), folder)
                                }
                                // Senza un nome nuovo la colonna resta vuota: sotto c'è come sistemarla.
                                None => (RichText::new("—").color(ui::MUTED), None),
                            };
                            top.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.add(egui::Label::new(name.size(14.0)).truncate());
                                },
                            );
                            let small = |c: egui::Color32| egui::TextFormat {
                                font_id: egui::FontId::proportional(12.5),
                                color: c,
                                ..Default::default()
                            };
                            // Per un file da rivedere il rigo piccolo è tutto per il rimedio, che così non si
                            // taglia; la cartella resta nel suggerimento, insieme al testo intero.
                            let hint = fix.map(|f| tr(l, f));
                            let mut parts: Vec<(String, egui::Color32)> = Vec::new();
                            let mut tooltip: Vec<String> = Vec::new();
                            if let Some(h) = hint {
                                parts.push((h.to_string(), color));
                                tooltip.push(h.to_string());
                            } else if let Some(f) = &folder {
                                // La cartella si accorcia al centro: inizio e fine dicono dove si va.
                                let fit = (small_line.width() / 6.4) as usize;
                                parts.push((elide_middle(f, fit.max(14)), ui::MUTED));
                            }
                            if let Some(f) = folder {
                                tooltip.push(f);
                            }
                            if manual {
                                parts.push((tr(l, "manual").to_string(), ui::ACCENT_TEXT));
                                tooltip.push(tr(l, "manual").to_string());
                            }
                            let mut job = egui::text::LayoutJob::default();
                            for (k, (t, c)) in parts.into_iter().enumerate() {
                                if k > 0 {
                                    job.append(" · ", 0.0, small(ui::MUTED));
                                }
                                job.append(&t, 0.0, small(c));
                            }
                            let line = ui
                                .new_child(
                                    egui::UiBuilder::new()
                                        .max_rect(small_line)
                                        .layout(egui::Layout::left_to_right(egui::Align::Min)),
                                )
                                .add(
                                    egui::Label::new(job)
                                        .truncate()
                                        .show_tooltip_when_elided(false),
                                );
                            if !tooltip.is_empty() {
                                line.on_hover_text(tooltip.join("\n"));
                            }
                        }
                    });
            });
        if toggle_filter {
            self.only_review = !self.only_review;
        }
        if let Some(p) = edit {
            self.open_editor(p);
        }
        if let Some(p) = remove {
            self.overrides.remove(&p);
            self.files.retain(|f| *f != p);
            self.sub_rows.retain(|r| r.path != p);
            self.plan_key.clear();
        }
    }

    fn rename_page(&mut self, ui: &mut egui::Ui) {
        const SIDE: f32 = 360.0;
        if ui.available_width() >= 900.0 {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let h = ui.available_height();
                ui.allocate_ui_with_layout(
                    egui::vec2(SIDE, h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(SIDE);
                        egui::ScrollArea::vertical()
                            .id_salt("left")
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.side_cards(ui));
                    },
                );
                let w = ui.available_width();
                ui.allocate_ui_with_layout(
                    egui::vec2(w, h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        self.preview_card(ui);
                    },
                );
            });
        } else {
            egui::ScrollArea::vertical()
                .id_salt("narrow")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.side_cards(ui);
                    ui.add_space(12.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), 420.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| self.preview_card(ui),
                    );
                });
        }
    }

    /// Le tre card nell'ordine del lavoro: cosa sono i file, come chiamarli, dove metterli.
    fn side_cards(&mut self, ui: &mut egui::Ui) {
        self.recognition_card(ui);
        ui.add_space(12.0);
        self.format_card(ui);
        ui.add_space(12.0);
        self.dest_card(ui);
    }

    fn subs_page(&mut self, ui: &mut egui::Ui) {
        const ROW: f32 = 72.0;
        let l = self.lang();
        if self.sub_rows.is_empty() {
            ui::card(ui, Stroke::new(1.0, ui::LINE), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new(tr(l, "subs_hint_title")).size(17.0).strong());
                    ui.add(egui::Label::new(muted(tr(l, "subs_hint"))).wrap());
                    ui.add_space(12.0);
                });
            });
            return;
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
        egui::Frame::new()
            .fill(ui::CARD)
            .stroke(Stroke::new(1.0, ui::LINE))
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(ui.available_height());
                ui.horizontal(|ui| {
                    ui::heading(ui, tr(l, "card_subs"));
                    ui.add_space(6.0);
                    ui::chip(ui, &format!("{found} {}", tr(l, "sum_found")), ui::SUCCESS);
                    if none > 0 {
                        ui::chip(ui, &format!("{none} {}", tr(l, "sum_none")), ui::MUTED);
                    }
                });
                ui.add_space(6.0);
                let width = ui.available_width();
                ui.spacing_mut().item_spacing.y = 0.0;
                let rows = self.sub_rows.len();
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_rows(ui, ROW, rows, |ui, range| {
                        for i in range {
                            let (rect, _) = ui
                                .allocate_exact_size(egui::vec2(width, ROW), egui::Sense::hover());
                            if i > 0 {
                                ui.painter().hline(
                                    rect.x_range(),
                                    rect.top(),
                                    Stroke::new(1.0, ui::LINE),
                                );
                            }
                            let mut cell = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(rect.shrink2(egui::vec2(8.0, 6.0)))
                                    .layout(egui::Layout::top_down(egui::Align::Min)),
                            );
                            cell.spacing_mut().item_spacing.y = 4.0;
                            let r = &mut self.sub_rows[i];
                            let (text, color) = match &r.state {
                                SubState::Searching => (tr(l, "searching").to_string(), ui::MUTED),
                                SubState::Found => (tr(l, "sub_found").to_string(), ui::SUCCESS),
                                SubState::NotFound => (tr(l, "sub_none").to_string(), ui::MUTED),
                                SubState::Downloading => {
                                    (tr(l, "sub_downloading").to_string(), ui::ACCENT_TEXT)
                                }
                                SubState::Saved(_) => (tr(l, "sub_saved").to_string(), ui::SUCCESS),
                                SubState::Failed(_) => (tr(l, "sub_error").to_string(), ui::DANGER),
                            };
                            let name = r
                                .path
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            cell.horizontal(|ui| {
                                ui.set_min_height(28.0);
                                // La casella c'è solo dove c'è qualcosa da scaricare.
                                if r.candidates.is_empty() {
                                    ui.add_space(26.0);
                                } else {
                                    ui.checkbox(&mut r.include, "");
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui::chip(ui, &text, color);
                                        ui.with_layout(
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(name).size(14.0),
                                                    )
                                                    .truncate(),
                                                );
                                            },
                                        );
                                    },
                                );
                            });
                            cell.horizontal(|ui| {
                                ui.add_space(26.0);
                                match &r.state {
                                    // Un errore che vale per tutti è già scritto una volta sola, sopra la barra in basso.
                                    SubState::Failed(e) if !is_setup_error(e) => {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(e.localized(l))
                                                    .size(13.0)
                                                    .color(ui::DANGER),
                                            )
                                            .truncate(),
                                        );
                                    }
                                    SubState::Saved(p) => {
                                        let saved = p
                                            .file_name()
                                            .map(|n| n.to_string_lossy().into_owned())
                                            .unwrap_or_default();
                                        ui.add(egui::Label::new(muted(saved)).truncate());
                                    }
                                    _ if !r.candidates.is_empty() => {
                                        egui::ComboBox::from_id_salt(("subcand", i))
                                            .icon(ui::combo_chevron)
                                            .width(ui.available_width())
                                            .selected_text(r.candidates[r.selected].label())
                                            .show_ui(ui, |ui| {
                                                for (k, c) in r.candidates.iter().enumerate() {
                                                    ui.selectable_value(
                                                        &mut r.selected,
                                                        k,
                                                        c.label(),
                                                    );
                                                }
                                            });
                                    }
                                    _ => {}
                                }
                            });
                        }
                    });
            });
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
    fn rename_bar(&mut self, ui: &mut egui::Ui) {
        let l = self.lang();
        let downloading = self
            .sub_rows
            .iter()
            .any(|r| r.state == SubState::Downloading);
        let idle = self.busy.is_none() && !downloading;
        let ready = self.plan.iter().filter(|i| i.status == Status::Ok).count();
        let undo = self.undo_label();
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add_enabled_ui(idle && undo.is_some(), |ui| {
                let text = undo.unwrap_or_else(|| tr(l, "undo").to_string());
                if ui::pill(ui, &text, Kind::Soft, 14.0)
                    .on_hover_text(tr(l, "tip_undo"))
                    .clicked()
                {
                    self.start_undo();
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // L'azione della finestra sta in basso a destra, dove l'occhio arriva per ultimo.
                let verb = if self.config.action == Action::Move {
                    "do_rename"
                } else {
                    "do_copy"
                };
                let label = if ready > 0 {
                    format!("{} {ready} {}", tr(l, verb), files_word(l, ready))
                } else {
                    tr(l, verb).to_string()
                };
                // Dove finiscono i file, sotto gli occhi nel momento in cui si preme.
                let dest = self.config.dest.trim().to_string();
                let summary = if dest.is_empty() {
                    tr(l, "dest_next").to_string()
                } else {
                    elide_middle(&dest, 40)
                };
                ui.add_enabled_ui(idle && ready > 0, |ui| {
                    if ui::pill(ui, &label, Kind::Primary, 16.0)
                        .on_hover_text(tr(l, "tip_rename"))
                        .clicked()
                    {
                        self.start_apply();
                    }
                });
                ui.add_space(4.0);
                ui.label(muted(format!("→ {summary}")))
                    .on_hover_text(if dest.is_empty() {
                        tr(l, "dest_next")
                    } else {
                        &dest
                    });
            });
        });
    }

    fn subs_bar(&mut self, ui: &mut egui::Ui) {
        let l = self.lang();
        let idle = self.busy.is_none();
        let working = self
            .sub_rows
            .iter()
            .any(|r| matches!(r.state, SubState::Searching | SubState::Downloading));
        let to_get = self
            .sub_rows
            .iter()
            .filter(|r| r.include && r.state == SubState::Found)
            .count();
        let before = self.sub_lang;
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let label = ui.label(muted(tr(l, "sub_lang")));
            egui::ComboBox::from_id_salt("sublang")
                .icon(ui::combo_chevron)
                .width(200.0)
                .selected_text(match self.sub_lang {
                    Some(i) => LANGS[i].1,
                    None => tr(l, "sub_lang_pick"),
                })
                .show_ui(ui, |ui| {
                    for (i, (_, name)) in LANGS.iter().enumerate() {
                        ui.selectable_value(&mut self.sub_lang, Some(i), *name);
                    }
                })
                .response
                .labelled_by(label.id);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if to_get > 0 {
                    format!("{} {to_get} {}", tr(l, "sub_download"), tr(l, "subs_word"))
                } else {
                    tr(l, "sub_download").to_string()
                };
                ui.add_enabled_ui(idle && !working && to_get > 0, |ui| {
                    if ui::pill(ui, &label, Kind::Primary, 16.0)
                        .on_hover_text(tr(l, "tip_sub_download"))
                        .clicked()
                    {
                        self.sub_download();
                    }
                });
                let can_search =
                    idle && !working && self.sub_lang.is_some() && !self.files.is_empty();
                ui.add_enabled_ui(can_search, |ui| {
                    if ui::pill(ui, tr(l, "sub_search"), Kind::Soft, 15.0).clicked() {
                        self.sub_search();
                    }
                });
            });
        });
        // L'ultima lingua scelta resta proposta la volta dopo; si sceglie comunque ogni volta.
        if self.sub_lang != before
            && let Some(i) = self.sub_lang
        {
            self.config.sub_lang = LANGS[i].0.to_string();
            self.save_config();
        }
    }

    /// Lavoro in corso, oppure l'esito dell'ultima operazione.
    fn strip(&mut self, ui: &mut egui::Ui) -> bool {
        let l = self.lang();
        let count =
            |s: &dyn Fn(&SubState) -> bool| self.sub_rows.iter().filter(|r| s(&r.state)).count();
        let searching = count(&|s| *s == SubState::Searching);
        let downloading = count(&|s| *s == SubState::Downloading);
        let (title, frac) = match self.busy {
            Some(Busy::Applying(done, total)) => (
                Some((tr(l, "working"), format!("{done}/{total}"))),
                Some(done as f32 / total.max(1) as f32),
            ),
            Some(Busy::Undoing) => (Some((tr(l, "undoing"), String::new())), None),
            None if searching > 0 => {
                let n = self.sub_rows.len();
                (
                    Some((tr(l, "subs_searching"), format!("{}/{n}", n - searching))),
                    Some((n - searching) as f32 / n as f32),
                )
            }
            None if downloading > 0 => (
                Some((tr(l, "subs_downloading"), format!("{downloading}"))),
                None,
            ),
            None => (None, None),
        };
        if let Some((title, detail)) = title {
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).size(14.0).strong());
                ui.label(muted(detail));
            });
            ui.add_space(4.0);
            ui::bar(ui, frac);
            return true;
        }
        let Some(n) = &self.notice else { return false };
        let mut dismiss = false;
        let mut clear = false;
        let mut subs = false;
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                dismiss = ui::close(ui, tr(l, "dismiss")).clicked();
                // Finito un lavoro, i passi dopo sono di solito ricominciare o cercare i sottotitoli.
                if !n.bad && !self.files.is_empty() {
                    clear = ui::button(ui, tr(l, "clear"), Kind::Soft).clicked();
                    if n.after_rename && self.view == View::Rename {
                        subs = ui::button(ui, tr(l, "sub_search"), Kind::Soft).clicked();
                    }
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let (word, color) = if n.bad {
                        ("attention", ui::WARN)
                    } else {
                        ("done", ui::SUCCESS)
                    };
                    ui.label(RichText::new(tr(l, word)).size(14.0).strong().color(color));
                    ui.add(egui::Label::new(muted(&n.text)).truncate());
                });
            });
        });
        if dismiss {
            self.notice = None;
        }
        if clear {
            self.request_clear();
        }
        if subs {
            self.view = View::Subs;
            // Con lingua e chiave già pronte la ricerca parte subito, con i nomi nuovi.
            if self.sub_lang.is_some() && !self.config.os_api_key.trim().is_empty() {
                self.sub_search();
            }
        }
        true
    }

    fn strip_visible(&self) -> bool {
        self.busy.is_some()
            || self.notice.is_some()
            || self
                .sub_rows
                .iter()
                .any(|r| matches!(r.state, SubState::Searching | SubState::Downloading))
    }

    /// Le opzioni galleggiano sopra la finestra, sotto il loro pulsante, così il resto non si sposta.
    /// Ogni modifica si salva subito; il pannello si chiude con ✕, Esc, Ctrl+, o un clic fuori.
    fn options_area(&mut self, ctx: &egui::Context) {
        let l = self.lang();
        let before = self.config.clone();
        let mut close = false;
        let area = egui::Area::new(egui::Id::NULL.with("options"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_TOP, [-16.0, ui::TITLE_HEIGHT + 62.0])
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(ui::CARD)
                    .stroke(Stroke::new(1.0, ui::LINE))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(Margin::same(18))
                    .shadow(egui::Shadow {
                        offset: [0, 6],
                        blur: 24,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(130),
                    })
                    .show(ui, |ui| {
                        ui.set_width(520.0);
                        ui.horizontal(|ui| {
                            ui::heading(ui, tr(l, "options"));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui::close(ui, tr(l, "close")).clicked() {
                                        close = true;
                                    }
                                },
                            );
                        });
                        ui.add_space(6.0);
                        egui::Grid::new("opts")
                            .num_columns(2)
                            .min_col_width(150.0)
                            .spacing([18.0, 10.0])
                            .show(ui, |ui| {
                                let label = ui.label(muted(tr(l, "ui_lang")));
                                egui::ComboBox::from_id_salt("uilang")
                                    .icon(ui::combo_chevron)
                                    .width(220.0)
                                    .selected_text(self.config.ui_lang.name())
                                    .show_ui(ui, |ui| {
                                        for lang in Lang::ALL {
                                            ui.selectable_value(
                                                &mut self.config.ui_lang,
                                                lang,
                                                lang.name(),
                                            );
                                        }
                                    })
                                    .response
                                    .labelled_by(label.id);
                                ui.end_row();
                                let label = ui.label(muted(tr(l, "provider")));
                                egui::ComboBox::from_id_salt("provider")
                                    .icon(ui::combo_chevron)
                                    .width(220.0)
                                    .selected_text(self.config.provider.name())
                                    .show_ui(ui, |ui| {
                                        for p in Provider::ALL {
                                            ui.selectable_value(
                                                &mut self.config.provider,
                                                p,
                                                p.name(),
                                            );
                                        }
                                    })
                                    .response
                                    .labelled_by(label.id);
                                ui.end_row();
                                if metadata::series_provider(&self.config) != self.config.provider {
                                    ui.label("");
                                    ui.label(muted(tr(l, "provider_fallback")).size(12.0));
                                    ui.end_row();
                                }
                                let label = ui.label(muted(tr(l, "meta_lang")));
                                egui::ComboBox::from_id_salt("metalang")
                                    .icon(ui::combo_chevron)
                                    .width(220.0)
                                    .selected_text(match self.config.meta_lang.as_str() {
                                        "en" => "English",
                                        _ => "Italiano",
                                    })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.config.meta_lang,
                                            "it".to_string(),
                                            "Italiano",
                                        );
                                        ui.selectable_value(
                                            &mut self.config.meta_lang,
                                            "en".to_string(),
                                            "English",
                                        );
                                    })
                                    .response
                                    .labelled_by(label.id);
                                ui.end_row();
                                let label = ui.label(muted(tr(l, "tmdb_key")));
                                ui.vertical(|ui| {
                                    let r = ui
                                        .add(
                                            egui::TextEdit::singleline(&mut self.config.tmdb_key)
                                                .password(true)
                                                .desired_width(300.0),
                                        )
                                        .labelled_by(label.id);
                                    edit_menu(l, &r, true);
                                    ui.label(muted(tr(l, "tmdb_help")).size(12.0));
                                });
                                ui.end_row();
                            });
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(4.0);
                        ui.label(RichText::new(tr(l, "os_title")).strong());
                        ui.label(muted(tr(l, "os_help")).size(12.0));
                        ui.add_space(4.0);
                        egui::Grid::new("opts_os")
                            .num_columns(2)
                            .min_col_width(150.0)
                            .spacing([18.0, 10.0])
                            .show(ui, |ui| {
                                for (key, field, secret) in [
                                    ("os_key", &mut self.config.os_api_key, true),
                                    ("os_user", &mut self.config.os_username, false),
                                    ("os_pass", &mut self.config.os_password, true),
                                ] {
                                    let label = ui.label(muted(tr(l, key)));
                                    let r = ui
                                        .add(
                                            egui::TextEdit::singleline(field)
                                                .password(secret)
                                                .desired_width(300.0),
                                        )
                                        .labelled_by(label.id);
                                    edit_menu(l, &r, secret);
                                    ui.end_row();
                                }
                            });
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(4.0);
                        // Le attribuzioni che TMDB e TVmaze chiedono di mostrare nel programma.
                        ui.label(
                            RichText::new(format!(
                                "{} · RenameBot {}",
                                tr(l, "about"),
                                env!("CARGO_PKG_VERSION")
                            ))
                            .strong(),
                        );
                        ui.add(egui::Label::new(muted(tr(l, "about_text")).size(12.0)).wrap());
                        ui.add(
                            egui::Label::new(
                                muted("This product uses the TMDB API but is not endorsed or certified by TMDB.").size(12.0),
                            )
                            .wrap(),
                        );
                        ui.add(egui::Label::new(muted(tr(l, "about_tvmaze")).size(12.0)).wrap());
                    });
            });
        if self.config != before {
            self.save_config();
        }
        // Un clic fuori chiude, come per un pannello che compare sopra la finestra; non quando
        // il clic sceglie una voce da una tendina aperta, che sta su un altro livello, né quando è
        // sul pulsante Options: quello apre o chiude da sé, e contandolo anche qui il pannello si
        // chiudeva nello stesso istante in cui il pulsante lo apriva.
        let on_button = ctx
            .input(|i| i.pointer.interact_pos())
            .zip(self.options_button)
            .is_some_and(|(pos, rect)| rect.contains(pos));
        if area.response.clicked_elsewhere() && !ctx.any_popup_open() && !on_button {
            close = true;
        }
        if close {
            self.close_options();
        }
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

/// Accorcia al centro un testo troppo lungo, così restano l'inizio e la fine.
fn elide_middle(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max || max < 5 {
        return s.to_string();
    }
    let keep = max - 1;
    let head = keep / 2;
    let tail = keep - head;
    let start: String = chars[..head].iter().collect();
    let end: String = chars[chars.len() - tail..].iter().collect();
    format!("{start}…{end}")
}

/// Il menu del tasto destro dei campi di testo, nella lingua dell'interfaccia; `hidden` per chiavi e password.
fn edit_menu(l: Lang, field: &egui::Response, hidden: bool) {
    ui::edit_menu(
        field,
        [tr(l, "edit_cut"), tr(l, "edit_copy"), tr(l, "edit_paste")],
        hidden,
    );
}

/// Le colonne di una riga della coda: nome attuale, freccia, nome nuovo e, a destra, matita e ×.
/// Larghezze fisse, così le colonne restano allineate da una riga all'altra anche con chip diversi.
fn queue_columns(r: egui::Rect) -> (egui::Rect, egui::Rect, egui::Rect, egui::Rect) {
    // Due pulsanti da 26 px, lo spazio fra loro e quello dal testo.
    const BUTTONS: f32 = 68.0;
    const ARROW: f32 = 28.0;
    let (text, buttons) = r.split_left_right_at_x(r.right() - BUTTONS);
    let (old, rest) = text.split_left_right_at_x(text.left() + (text.width() - ARROW) / 2.0);
    let (arrow, new) = rest.split_left_right_at_x(rest.left() + ARROW);
    (old, arrow, new, buttons)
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

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.accept_drops(&ctx);
        self.shortcuts(&ctx);
        self.poll();
        self.refresh_plan();
        let l = self.lang();
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());

        egui::Panel::top("title")
            .exact_size(ui::TITLE_HEIGHT)
            .frame(egui::Frame::new().fill(ui::TITLE))
            .show_separator_line(false)
            .show(ui, |ui| {
                ui::title_bar(
                    ui,
                    "RenameBot",
                    &ui::TitleWords {
                        minimize: tr(l, "minimize"),
                        maximize: tr(l, "maximize"),
                        restore: tr(l, "restore"),
                        close: tr(l, "close"),
                    },
                )
            });

        egui::Panel::top("bar")
            .frame(
                egui::Frame::new()
                    .fill(ui::PANEL)
                    .inner_margin(Margin::symmetric(16, 12)),
            )
            .show(ui, |ui| self.top_bar(ui));

        egui::Panel::bottom("actions")
            .frame(
                egui::Frame::new()
                    .fill(ui::PANEL)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| match self.view {
                View::Rename => self.rename_bar(ui),
                View::Subs => self.subs_bar(ui),
            });

        if self.strip_visible() {
            egui::Panel::bottom("strip")
                .frame(
                    egui::Frame::new()
                        .fill(ui::CARD)
                        .inner_margin(Margin::symmetric(16, 10)),
                )
                .show(ui, |ui| {
                    self.strip(ui);
                });
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui::BG)
                    .inner_margin(Margin::same(16)),
            )
            .show(ui, |ui| {
                self.tabs_row(ui);
                ui.add_space(12.0);
                if self.files.is_empty() {
                    self.empty_card(ui, hovering);
                } else if self.view == View::Subs {
                    self.subs_page(ui);
                } else {
                    self.rename_page(ui);
                }
            });

        if self.show_options {
            self.options_area(&ctx);
        }
        self.edit_modal(&ctx);
        self.clear_modal(&ctx);
        // L'annulla dice da quanto tempo è stata fatta l'operazione: lo si aggiorna ogni tanto.
        if !self.history.batches.is_empty() {
            ctx.request_repaint_after(Duration::from_secs(30));
        }
        // Sul Mac bordo e ridimensionamento li fa la cornice del sistema.
        if !cfg!(target_os = "macos") {
            ui::border(&ctx);
            ui::resize_edges(&ctx);
        }
    }

    fn on_exit(&mut self) {
        self.save_config();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_colonne_della_coda_sono_uguali_e_lasciano_posto_ai_pulsanti() {
        let r = egui::Rect::from_min_size(egui::pos2(10.0, 0.0), egui::vec2(700.0, 42.0));
        let (old, arrow, new, buttons) = queue_columns(r);
        assert_eq!(old.left(), 10.0);
        assert_eq!(old.width(), new.width());
        assert_eq!(old.right(), arrow.left());
        assert_eq!(arrow.right(), new.left());
        assert_eq!(new.right(), buttons.left());
        assert_eq!(buttons.right(), 710.0);
    }

    #[test]
    fn accorcia_al_centro() {
        assert_eq!(elide_middle("breve", 10), "breve");
        let s = elide_middle("TV Shows/Twin Peaks (1990)/Season 02/", 20);
        assert_eq!(s.chars().count(), 20);
        assert!(
            s.starts_with("TV Shows/") && s.ends_with("Season 02/"),
            "{s}"
        );
        assert_eq!(
            elide_middle("àèìòùàèìòù", 7),
            "àèì…ìòù",
            "conta i caratteri, non i byte"
        );
    }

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
