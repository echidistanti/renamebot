//! Scrittura atomica: si scrive un file temporaneo nella stessa cartella e poi lo si rinomina,
//! così un'interruzione non lascia mai un file a metà. E i percorsi incollati con Ctrl+V.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

/// Con `private` il file nasce leggibile solo dal proprietario (dove il sistema lo supporta).
pub fn write_atomic(path: &Path, data: &[u8], private: bool) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_file_name(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    let result = opts.open(&tmp).and_then(|mut f| {
        f.write_all(data)?;
        f.sync_all()
    });
    let result = result.and_then(|()| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// I file nominati in un testo incollato, che con Ctrl+V sostituisce il trascinamento dove non
/// arriva: uno per riga, con o senza virgolette ("Copia come percorso" di Windows) o come
/// indirizzi file:// (quello che copiano i file manager su Linux).
pub fn pasted_paths(text: &str) -> Vec<PathBuf> {
    text.lines()
        .map(|l| l.trim().trim_matches('"').trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| match l.strip_prefix("file://") {
            // file:///home/x oppure file://localhost/home/x
            Some(rest) => percent_decode(rest.strip_prefix("localhost").unwrap_or(rest)).into(),
            None => l.into(),
        })
        .collect()
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%'
            && i + 2 < b.len()
            && let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2]))
        {
            out.push((h * 16 + l) as u8);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testo_incollato_diventa_percorsi() {
        let got = pasted_paths(
            "\"C:\\Film\\Uno.mkv\"\r\nfile:///home/e/Le%20mie%20serie/Due%20%C3%A8.mp4\n\n# commento\nfile://localhost/tmp/x.avi\n  /a/b.mp4  ",
        );
        let want: Vec<PathBuf> = [
            "C:\\Film\\Uno.mkv",
            "/home/e/Le mie serie/Due è.mp4",
            "/tmp/x.avi",
            "/a/b.mp4",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        assert_eq!(got, want);
        assert_eq!(
            percent_decode("a%2"),
            "a%2",
            "un codice troncato resta com'è"
        );
        assert!(pasted_paths("  \n\n").is_empty());
    }

    #[test]
    fn sostituisce_il_file_senza_lasciare_temporanei() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("sub/x.json");
        write_atomic(&p, b"uno", false).unwrap();
        write_atomic(&p, b"due", false).unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "due");
        let names: Vec<_> = fs::read_dir(p.parent().unwrap())
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(names.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn file_privato() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("c.json");
        write_atomic(&p, b"{}", true).unwrap();
        assert_eq!(
            fs::metadata(&p).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
