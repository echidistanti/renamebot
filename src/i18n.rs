//! Traduzioni dell'interfaccia. Per aggiungere una lingua: una variante in `Lang`,
//! una voce in `Lang::ALL`/`name` e un ramo in `tr`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    It,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::It, Lang::En];

    pub fn name(self) -> &'static str {
        match self {
            Lang::It => "Italiano",
            Lang::En => "English",
        }
    }
}

/// "file" accordato al numero: in italiano non cambia, in inglese sì.
pub fn files_word(lang: Lang, n: usize) -> &'static str {
    match (lang, n) {
        (Lang::En, 1) => "file",
        _ => tr(lang, "files_count"),
    }
}

/// Il tasto delle scorciatoie com'è scritto sulla tastiera: ⌘ sul Mac, Ctrl altrove.
#[cfg(target_os = "macos")]
macro_rules! key {
    () => {
        "\u{2318}"
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! key {
    () => {
        "Ctrl+"
    };
}

/// Restituisce il testo per `key` nella lingua scelta. Una chiave sconosciuta torna com'è.
pub fn tr(lang: Lang, key: &'static str) -> &'static str {
    let (it, en) = match key {
        // Barra del titolo e barra in alto
        "minimize" => ("Riduci a icona", "Minimize"),
        "maximize" => ("Ingrandisci", "Maximize"),
        "restore" => ("Ripristina", "Restore"),
        "add_files" => ("Aggiungi file", "Add files"),
        "add_folder" => ("Aggiungi cartella", "Add folder"),
        "tip_add_files" => (
            concat!("Scegli uno o più video (", key!(), "O)"),
            concat!("Pick one or more videos (", key!(), "O)"),
        ),
        "tip_add_folder" => (
            "Aggiunge tutti i video della cartella, sottocartelle comprese",
            "Adds every video in the folder, subfolders included",
        ),
        "options" => ("Opzioni", "Options"),
        "tip_options" => (
            concat!("Chiavi, lingue e database (", key!(), ",)"),
            concat!("Keys, languages and databases (", key!(), ",)"),
        ),
        "tab_rename" => ("Rinomina", "Rename"),
        "tab_subs" => ("Sottotitoli", "Subtitles"),
        "clear" => ("Svuota elenco", "Clear list"),
        "clear_title" => ("Svuotare l'elenco?", "Clear the list?"),
        "clear_body_a" => (
            "Le correzioni fatte a mano su",
            "The data you fixed by hand on",
        ),
        "clear_body_b" => (
            "andranno perse. I file sul disco restano come sono.",
            "will be lost. The files on disk stay as they are.",
        ),
        "files_count" => ("file", "files"),
        // Elenco vuoto
        "drop_title" => ("Trascina qui film e serie", "Drop films and series here"),
        "drop_release" => ("Rilascia per aggiungere", "Release to add"),
        // Il Finder copia il nome di un file, non il percorso: sul Mac incollare non si propone.
        "drop_body" if cfg!(target_os = "macos") => (
            "File singoli o cartelle intere: i video li cerco anche nelle sottocartelle.",
            "Single files or whole folders: videos in subfolders are found too.",
        ),
        "drop_body" => (
            "File singoli o cartelle intere, oppure i loro percorsi incollati con Ctrl+V: i video li cerco anche nelle sottocartelle.",
            "Single files or whole folders, or their paths pasted with Ctrl+V: videos in subfolders are found too.",
        ),
        // Lettura dei nomi
        "card_reading" => ("Riconoscimento", "Recognition"),
        "mask_section" => (
            "Nomi insoliti? Usa una maschera",
            "Unusual names? Use a mask",
        ),
        "mask" => ("Maschera", "Mask"),
        "mask_hint" => ("es. {n} - S{s}E{e} - *", "e.g. {n} - S{s}E{e} - *"),
        "mask_help" => (
            "Vuota: titolo, anno, stagione ed episodio li riconosco da solo. Con una maschera indichi dove stanno; * salta il resto.",
            "Empty: title, year, season and episode are recognised automatically. A mask says where they are; * skips the rest.",
        ),
        "online" => ("Completa con i dati online", "Fill in from online data"),
        "online_help" => (
            "Titoli ufficiali e nomi degli episodi da TMDB per i film e dal database scelto nelle opzioni per le serie.",
            "Official titles and episode names from TMDB for films and from the database chosen in the options for series.",
        ),
        "search_again" => ("Cerca di nuovo", "Search again"),
        "search" => ("Cerca", "Search"),
        "query_edit" => ("Cerca con un altro titolo", "Search with another title"),
        "query_hint" => ("Titolo da cercare", "Title to search for"),
        "fix_query" => (
            "prova con un altro titolo: premi la matita",
            "try another title: press the pencil",
        ),
        "searching" => ("ricerca in corso…", "searching…"),
        // Formato
        "card_format" => ("Formato dei nomi", "Name format"),
        "preset" => ("Preset", "Preset"),
        "preset_custom" => ("Personalizzato", "Custom"),
        "preset_save_as" => ("Salva come…", "Save as…"),
        "preset_name" => ("Nome del preset", "Preset name"),
        "preset_delete" => ("Elimina", "Delete"),
        "save" => ("Salva", "Save"),
        "fmt_episode" => ("Serie", "Series"),
        "fmt_movie" => ("Film", "Films"),
        "errors" => ("Errore nel formato", "Format error"),
        "fmt_custom" => ("Personalizza i formati", "Customise the formats"),
        "placeholders" => ("Segnaposto e filtri", "Placeholders and filters"),
        "ph_n" => (
            "titolo del film o della serie",
            "title of the film or series",
        ),
        "ph_y" => ("anno", "year"),
        "ph_se" => ("stagione ed episodio (2, 7)", "season and episode (2, 7)"),
        "ph_se00" => (
            "stagione ed episodio a due cifre (02, 07)",
            "two-digit season and episode (02, 07)",
        ),
        "ph_s00e00" => ("S02E07", "S02E07"),
        "ph_sxe" => ("2x07", "2x07"),
        "ph_t" => ("titolo dell'episodio", "episode title"),
        "ph_slash" => ("separa le cartelle", "separates folders"),
        "ph_case" => (
            "maiuscole, minuscole, iniziali maiuscole",
            "upper case, lower case, title case",
        ),
        "ph_default" => (
            "testo da usare se il dato manca",
            "text to use when the value is missing",
        ),
        "ph_affix" => (
            "testo prima o dopo, solo se il dato c'è",
            "text before or after, only when the value exists",
        ),
        // Anteprima
        "card_preview" => ("Anteprima", "Preview"),
        "sum_ready" => ("pronti", "ready"),
        "sum_review" => ("da rivedere", "to review"),
        "show_review" => (
            "Mostra solo i file da rivedere",
            "Show only the files to review",
        ),
        "show_all" => ("Mostra tutti i file", "Show all files"),
        "sum_same" => ("invariati", "unchanged"),
        "sum_waiting" => ("in attesa", "waiting"),
        "st_ok" => ("Pronto", "Ready"),
        "st_waiting" => ("Dati in arrivo", "Fetching data"),
        "tip_waiting" => (
            "Cerco online titolo ed episodi: il nome può ancora cambiare. Si rinomina appena i dati sono arrivati.",
            "Looking up the title and episodes online: the name may still change. It can be renamed once the data has arrived.",
        ),
        "st_no_online" => ("Senza dati online", "No online data"),
        "tip_no_online" => (
            "La ricerca online non ha dato i dati di questo file, e il nome nuovo verrebbe dal solo nome del file. Premi «Cerca di nuovo» o la matita del riquadro Riconoscimento per un altro titolo, correggi i dati con la matita della riga, oppure togli «Completa con i dati online».",
            "The online search returned no data for this file, so the new name would come from the file name alone. Press “Search again” or the pencil in the Recognition panel for another title, fix the data with the row's pencil, or turn off “Fill in from online data”.",
        ),
        "fix_no_online" => (
            "riprova, cambia titolo o togli i dati online",
            "retry, change the title or turn off online data",
        ),
        "tip_no_online_setup" => (
            "La ricerca online non è partita: manca la chiave TMDB o non è valida. Inseriscila nelle Opzioni, oppure togli «Completa con i dati online» per usare solo il nome del file.",
            "The online search did not start: the TMDB key is missing or invalid. Add it in Options, or turn off “Fill in from online data” to use the file name alone.",
        ),
        "fix_no_online_setup" => (
            "aggiungi la chiave TMDB o togli i dati online",
            "add the TMDB key or turn off online data",
        ),
        "st_same" => ("Invariato", "Unchanged"),
        "st_exists" => ("Esiste già", "Already exists"),
        "st_dup" => ("Nome doppio", "Duplicate name"),
        "st_missing" => ("Manca", "Missing"),
        "st_nomatch" => ("Non riconosciuto", "Not recognised"),
        "tip_ok" => ("Verrà rinominato così.", "It will be renamed like this."),
        "tip_same" => ("Il nome è già quello giusto.", "The name is already right."),
        "tip_exists" => (
            "C'è già un file con questo nome: cambia il formato o la destinazione.",
            "A file with this name already exists: change the format or the destination.",
        ),
        "tip_dup" => (
            "Un altro file avrebbe lo stesso nome: togline uno dall'elenco, correggi i dati con la matita o rendi il formato più preciso (anno, titolo dell'episodio).",
            "Another file would get the same name: remove one from the list, fix the data with the pencil or make the format more specific (year, episode title).",
        ),
        "tip_missing" => (
            "Il formato usa un dato che per questo file manca: aggiungilo con la matita, attiva i dati online oppure rendi il campo facoltativo con |prefix: o |default:.",
            "The format uses a value this file lacks: add it with the pencil, turn on online data or make the field optional with |prefix: or |default:.",
        ),
        "tip_nomatch" => (
            "La maschera non corrisponde al nome di questo file: correggila, oppure inserisci i dati con la matita.",
            "The mask does not match this file name: fix it, or enter the data with the pencil.",
        ),
        "fix_exists" => (
            "cambia formato o destinazione",
            "change the format or the destination",
        ),
        "fix_dup" => (
            "toglierne uno o rendi il formato più preciso",
            "remove one or make the format more specific",
        ),
        "fix_missing" => (
            "aggiungilo con la matita o attiva i dati online",
            "add it with the pencil or turn on online data",
        ),
        "fix_nomatch" => (
            "correggi la maschera o i dati con la matita",
            "fix the mask, or the data with the pencil",
        ),
        "manual" => ("dati corretti a mano", "data fixed by hand"),
        "col_old" => ("Nome attuale", "Current name"),
        "edit_cut" => ("Taglia", "Cut"),
        "edit_copy" => ("Copia", "Copy"),
        "edit_paste" => ("Incolla", "Paste"),
        "col_new" => ("Nuovo nome", "New name"),
        "edit" => (
            "Correggi i dati di questo file",
            "Fix the data of this file",
        ),
        "edit_title" => ("Correggi i dati", "Fix the data"),
        "edit_help" => (
            "Valgono solo per questo file e prendono il posto di quelli riconosciuti. Lascia vuoto ciò che manca.",
            "They apply to this file only and replace the recognised ones. Leave empty what is missing.",
        ),
        "f_n" => ("Titolo", "Title"),
        "f_y" => ("Anno", "Year"),
        "f_s" => ("Stagione", "Season"),
        "f_e" => ("Episodio", "Episode"),
        "f_t" => ("Titolo dell'episodio", "Episode title"),
        "f_invalid" => ("deve essere un numero", "must be a number"),
        "f_result" => ("Diventerà", "It will become"),
        "reset" => ("Ripristina", "Reset"),
        "cancel" => ("Annulla", "Cancel"),
        "apply_edit" => ("Applica", "Apply"),
        "remove" => ("Togli dall'elenco", "Remove from the list"),
        // Destinazione e barra in basso
        "dest" => ("Destinazione", "Destination"),
        "dest_next" => ("Accanto ai file", "Next to the files"),
        "dest_recent" => ("Recenti", "Recent"),
        "dest_choose" => ("Scegli cartella…", "Choose folder…"),
        "act_move" => ("Sposta", "Move"),
        "act_copy" => ("Copia", "Copy"),
        "sidecars" => ("Con sottotitoli e .nfo", "With subtitles and .nfo"),
        "tip_sidecars" => (
            "Porta con il video i sottotitoli e i .nfo che hanno il suo stesso nome",
            "Takes along the subtitles and .nfo files that share the video's name",
        ),
        "do_rename" => ("Rinomina", "Rename"),
        "do_copy" => ("Copia", "Copy"),
        "tip_rename" => (
            concat!("Applica ai file pronti (", key!(), "Invio)"),
            concat!("Applies to the ready files (", key!(), "Enter)"),
        ),
        "undo" => ("Annulla", "Undo"),
        "undo_renamed" => ("rinominati", "renamed"),
        "undo_copied" => ("copiati", "copied"),
        "tip_undo" => (
            concat!(
                "Rimette i file com'erano prima di questa operazione, anche dopo un riavvio (",
                key!(),
                "Z)"
            ),
            concat!(
                "Puts the files back as they were before this operation, even after a restart (",
                key!(),
                "Z)"
            ),
        ),
        "ago_now" => ("adesso", "just now"),
        "ago_min" => ("min fa", "min ago"),
        "ago_hour" => ("1 ora fa", "1 hour ago"),
        "ago_hours" => ("ore fa", "hours ago"),
        "ago_day" => ("1 giorno fa", "1 day ago"),
        "ago_days" => ("giorni fa", "days ago"),
        // Avanzamento ed esito
        "working" => ("Rinomina in corso", "Renaming"),
        "undoing" => ("Annullamento in corso", "Undoing"),
        "done" => ("Fatto", "Done"),
        "attention" => ("Attenzione", "Warning"),
        "msg_done" => ("file elaborati", "files processed"),
        "msg_errors" => ("errori", "errors"),
        "msg_undone" => ("operazione annullata", "operation undone"),
        "dismiss" => ("Chiudi", "Dismiss"),
        // Sottotitoli
        "sub_lang" => ("Lingua", "Language"),
        "sub_lang_pick" => ("scegli una lingua…", "choose a language…"),
        "sub_search" => ("Cerca sottotitoli", "Search subtitles"),
        "sub_download" => ("Scarica", "Download"),
        "tip_sub_download" => (
            concat!("Scarica i sottotitoli spuntati (", key!(), "Invio)"),
            concat!("Downloads the ticked subtitles (", key!(), "Enter)"),
        ),
        "subs_word" => ("sottotitoli", "subtitles"),
        "card_subs" => ("Sottotitoli", "Subtitles"),
        "sub_found" => ("Trovato", "Found"),
        "sum_found" => ("trovati", "found"),
        "sum_none" => ("senza sottotitoli", "without subtitles"),
        "sub_error" => ("Errore", "Error"),
        "sub_none" => ("Nessuno", "None"),
        "sub_saved" => ("Salvato", "Saved"),
        "sub_downloading" => ("Download…", "Downloading…"),
        "subs_searching" => ("Ricerca dei sottotitoli", "Searching subtitles"),
        "subs_downloading" => ("Download dei sottotitoli", "Downloading subtitles"),
        "subs_hint_title" => ("Sottotitoli per i tuoi file", "Subtitles for your files"),
        "subs_hint" => (
            "Scegli la lingua qui sotto e premi «Cerca sottotitoli». Prima di scaricare potrai scegliere quale versione prendere.",
            "Choose the language below and press “Search subtitles”. Before downloading you can pick which version to take.",
        ),
        // Opzioni
        "ui_lang" => ("Lingua dell'interfaccia", "Interface language"),
        "mode" => ("Aspetto", "Appearance"),
        "mode_system" => ("Sistema", "System"),
        "mode_light" => ("Chiaro", "Light"),
        "mode_dark" => ("Scuro", "Dark"),
        "accent" => ("Colore", "Colour"),
        "accents" => (
            "Ottanio Blu Viola Magenta Rosso Verde Grafite",
            "Teal Blue Violet Magenta Red Green Graphite",
        ),
        "provider" => ("Database delle serie", "Series database"),
        "meta_lang" => ("Lingua dei titoli", "Title language"),
        "tmdb_key" => ("Chiave API TMDB", "TMDB API key"),
        "provider_fallback" => (
            "Senza chiave TMDB le serie si cercano su TVmaze.",
            "Without a TMDB key, series are searched on TVmaze.",
        ),
        "tmdb_help" => (
            "Gratuita, da themoviedb.org: Impostazioni → API.",
            "Free, from themoviedb.org: Settings → API.",
        ),
        "os_title" => ("OpenSubtitles", "OpenSubtitles"),
        "os_key" => ("Chiave API", "API key"),
        "os_user" => ("Utente", "Username"),
        "os_pass" => ("Password", "Password"),
        "os_help" => (
            "La chiave basta per cercare; utente e password servono per scaricare.",
            "The key is enough to search; username and password are needed to download.",
        ),
        "close" => ("Chiudi", "Close"),
        "about" => ("Informazioni", "About"),
        "about_text" => (
            "Software libero con licenza MIT. Titoli e anni dei film e delle serie da TMDB e TVmaze, sottotitoli da OpenSubtitles.com.",
            "Free software under the MIT licence. Film and series titles and years from TMDB and TVmaze, subtitles from OpenSubtitles.com.",
        ),
        "about_tvmaze" => (
            "Dati delle serie da TVmaze (tvmaze.com), con licenza CC BY-SA 4.0.",
            "Series data from TVmaze (tvmaze.com), licensed CC BY-SA 4.0.",
        ),
        "msg_history_not_saved" => ("registro non salvato", "history not saved"),
        "msg_settings_not_saved" => ("impostazioni non salvate", "settings not saved"),
        "err_tmdb_key_missing" => (
            "chiave TMDB mancante: inseriscila nelle Opzioni",
            "TMDB key missing: add it in Options",
        ),
        "err_tmdb_key_invalid" => ("chiave TMDB non valida", "invalid TMDB key"),
        "err_os_key_missing" => (
            "chiave OpenSubtitles mancante: inseriscila nelle Opzioni",
            "OpenSubtitles key missing: add it in Options",
        ),
        "err_os_key_invalid" => (
            "chiave API OpenSubtitles non valida",
            "invalid OpenSubtitles API key",
        ),
        "err_os_account_missing" => (
            "account OpenSubtitles mancante: serve per scaricare",
            "OpenSubtitles account missing: needed to download",
        ),
        "err_os_login" => (
            "credenziali OpenSubtitles non valide",
            "invalid OpenSubtitles credentials",
        ),
        "err_os_daily_limit" => (
            "limite di download giornaliero raggiunto",
            "daily download limit reached",
        ),
        "err_too_many_requests" => (
            "troppe richieste, riprova tra poco",
            "too many requests, try again shortly",
        ),
        "err_no_results" => ("nessun risultato", "no results"),
        "err_nothing_to_search" => (
            "niente da cercare: manca il titolo",
            "nothing to search: title missing",
        ),
        "err_name_not_recognized" => ("nome non riconosciuto", "name not recognized"),
        "err_target_exists" => ("la destinazione esiste già", "destination already exists"),
        "err_original_exists" => ("l'originale esiste già", "the original already exists"),
        "err_moved_file_gone" => ("il file spostato non c'è più", "the moved file is gone"),
        "err_file_too_small" => (
            "file troppo piccolo per l'hash",
            "file too small for hashing",
        ),
        "err_http" => ("errore HTTP", "HTTP error"),
        "err_network" => ("errore di rete", "network error"),
        "err_bad_response" => ("risposta non valida", "invalid response"),
        "err_io" => ("errore sul disco", "disk error"),
        "err_unclosed" => ("graffa non chiusa", "unclosed brace"),
        "err_unknown_placeholder" => ("segnaposto sconosciuto", "unknown placeholder"),
        "err_unknown_filter" => ("filtro sconosciuto", "unknown filter"),
        "err_empty_expression" => ("espressione vuota", "empty expression"),
        "err_mask_placeholder" => (
            "segnaposto non valido nella maschera",
            "invalid placeholder in mask",
        ),
        "err_duplicate_placeholder" => ("segnaposto ripetuto", "repeated placeholder"),
        _ => return key,
    };
    match lang {
        Lang::It => it,
        Lang::En => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traduce_e_ripiega_sulla_chiave() {
        assert_eq!(tr(Lang::It, "clear"), "Svuota elenco");
        assert_eq!(tr(Lang::En, "clear"), "Clear list");
        assert_eq!(tr(Lang::It, "chiave_inesistente"), "chiave_inesistente");
        assert_eq!(files_word(Lang::En, 1), "file");
        assert_eq!(files_word(Lang::En, 2), "files");
        assert_eq!(files_word(Lang::It, 1), "file");
    }
}
