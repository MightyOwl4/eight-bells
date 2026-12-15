//! Where the game is installed.
//!
//! A library is the launcher's `StarCitizen` folder; inside it each
//! channel (LIVE, PTU, …) has a folder of its own holding `Game.log`
//! and `logbackups`.

use std::path::{Path, PathBuf};

pub const CHANNELS: [&str; 5] = ["LIVE", "PTU", "EPTU", "HOTFIX", "TECH-PREVIEW"];

/// Where a library usually is, under a drive's root.
const USUAL: [&str; 4] = [
    r"Roberts Space Industries\StarCitizen",
    r"Program Files\Roberts Space Industries\StarCitizen",
    r"Games\StarCitizen",
    "StarCitizen",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Install {
    pub channel: String,
    /// Holds `Game.log` and `logbackups`.
    pub folder: PathBuf,
}

impl Install {
    pub fn game_log(&self) -> PathBuf {
        self.folder.join("Game.log")
    }
}

/// Every install on this machine: the usual places on each drive,
/// and the libraries the RSI Launcher's own log names.
pub fn installs() -> Vec<Install> {
    let mut libraries = usual_libraries();
    if let Some(text) = launcher_log().and_then(|p| std::fs::read(p).ok()) {
        libraries.extend(libraries_named_in(&String::from_utf8_lossy(&text)));
    }
    in_libraries(&libraries)
}

/// The channels with a log to read in the libraries given, each
/// folder once.
pub fn in_libraries(libraries: &[PathBuf]) -> Vec<Install> {
    let mut found: Vec<Install> = Vec::new();
    for library in libraries {
        for channel in CHANNELS {
            let folder = library.join(channel);
            let has_logs = folder.join("Game.log").is_file() || folder.join("logbackups").is_dir();
            let known = found.iter().any(|i| same(&i.folder, &folder));
            if has_logs && !known {
                found.push(Install {
                    channel: channel.to_string(),
                    folder,
                });
            }
        }
    }
    found
}

/// The same folder, however it is spelt: Windows takes either slash
/// and either case.
fn same(a: &Path, b: &Path) -> bool {
    let spelt = |p: &Path| {
        p.to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_ascii_lowercase()
    };
    spelt(a) == spelt(b)
}

fn usual_libraries() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for drive in b'A'..=b'Z' {
        let root = PathBuf::from(format!("{}:\\", drive as char));
        if cfg!(windows) && root.is_dir() {
            out.extend(USUAL.iter().map(|usual| root.join(usual)));
        }
    }
    out
}

/// `%APPDATA%\rsilauncher\logs\log.log`
fn launcher_log() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    let path = Path::new(&appdata).join("rsilauncher/logs/log.log");
    path.is_file().then_some(path)
}

/// The library folders a launcher log mentions. The launcher writes
/// paths such as `D:\\Games\\StarCitizen\\LIVE\\…`, backslashes
/// doubled; whatever ends in `StarCitizen` before a channel's name
/// is a library.
pub fn libraries_named_in(launcher_log: &str) -> Vec<PathBuf> {
    const NAME: &str = "StarCitizen";
    let mut out: Vec<PathBuf> = Vec::new();
    let mut from = 0;
    while let Some(found) = launcher_log[from..].find(NAME) {
        let end = from + found + NAME.len();
        from = end;
        let after = launcher_log[end..].trim_start_matches(['\\', '/']);
        if !CHANNELS.iter().any(|c| after.starts_with(c)) {
            continue;
        }
        // back to the drive letter that opens the path
        let head = &launcher_log[..end];
        let Some(colon) = head.rfind(":\\") else {
            continue;
        };
        let Some(start) = colon.checked_sub(1) else {
            continue;
        };
        let path = &head[start..];
        let drive_letter = path.as_bytes()[0].is_ascii_alphabetic();
        if !drive_letter || path.len() > 260 || path.contains(['"', '\n']) {
            continue;
        }
        let library = PathBuf::from(path.replace("\\\\", "\\"));
        if !out.contains(&library) {
            out.push(library);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_folder_spelt_two_ways_is_one() {
        assert!(same(
            Path::new(r"D:\Roberts Space Industries/StarCitizen\LIVE"),
            Path::new(r"d:\Roberts Space Industries\StarCitizen\LIVE\"),
        ));
        assert!(!same(
            Path::new(r"D:\StarCitizen\LIVE"),
            Path::new(r"D:\StarCitizen\PTU")
        ));
    }

    #[test]
    fn libraries_from_a_launcher_log() {
        let log = concat!(
            r#"{ "t":"21.504", "[main][info] ": "[Launcher::launch] Deleting D:\\Roberts Space Industries\\StarCitizen\\LIVE\\loginData.json for " },"#,
            "\n",
            r#"{ "[main][info] ": "Launching E:\\Games\\StarCitizen\\PTU\\Bin64\\StarCitizen.exe" },"#,
            "\n",
            r#"{ "[main][info] ": "again D:\\Roberts Space Industries\\StarCitizen\\LIVE\\x" },"#,
            "\n",
            r#"{ "url": "https://example.org/StarCitizen/LIVE" }"#,
        );
        assert_eq!(
            libraries_named_in(log),
            vec![
                PathBuf::from(r"D:\Roberts Space Industries\StarCitizen"),
                PathBuf::from(r"E:\Games\StarCitizen"),
            ]
        );
    }
}
