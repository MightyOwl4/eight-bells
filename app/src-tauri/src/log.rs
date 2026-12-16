//! What went wrong, and what the watch saw change, in a file: a
//! windowed app has no console.
//! `eight-bells.log` in the app's data folder, started anew when it
//! has grown large.

use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

use chrono::Local;

const TOO_LARGE: u64 = 512 * 1024;

static FILE: OnceLock<PathBuf> = OnceLock::new();
/// The last line written: a fault that repeats every two seconds is
/// written once.
static LAST: Mutex<String> = Mutex::new(String::new());

pub fn start(path: PathBuf) {
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > TOO_LARGE) {
        let _ = std::fs::remove_file(&path);
    }
    let _ = FILE.set(path);
}

/// Something the watch saw change: what runs, a splash shown. It is
/// what tells, afterwards, why a bell did or did not come.
pub fn note(what: &str) {
    fault(what);
}

pub fn fault(what: &str) {
    eprintln!("{what}");
    let mut last = LAST.lock().unwrap_or_else(|p| p.into_inner());
    if *last == what {
        return;
    }
    *last = what.to_string();
    let Some(path) = FILE.get() else { return };
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{} {what}", Local::now().format("%Y-%m-%d %H:%M:%S"));
    }
}
