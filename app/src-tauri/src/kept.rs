//! The runs already read, kept in a file of the app's own: a log is
//! read once, and a run stays known after the game has cleared its
//! log away. The file lies with the limits and goes with them when
//! the app's data is removed.

use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
};

use chrono::{DateTime, Utc};
use eight_bells_sclog::Run;
use serde::{Deserialize, Serialize};

/// Counted up when logs are read differently: every log still there
/// is then read anew, and the runs of logs long gone are kept as they
/// were.
const READING: u32 = 2;

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    reading: u32,
    /// The logs read: name and size. A copy in another channel's
    /// folder is the same log.
    logs: HashSet<(String, u64)>,
    runs: Vec<Run>,
}

pub struct Kept {
    path: PathBuf,
    file: File,
    started: HashSet<DateTime<Utc>>,
    /// The logs still there are read again, and what they say wins.
    anew: bool,
    unsaved: bool,
}

impl Kept {
    /// A file that is missing or cannot be used is an empty one: the
    /// logs are simply read again.
    pub fn open(path: PathBuf) -> Kept {
        let mut file: File = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let anew = file.reading != READING;
        if anew {
            file.logs.clear();
            file.reading = READING;
        }
        let started = file.runs.iter().map(|run| run.started).collect();
        Kept {
            path,
            file,
            started,
            anew,
            unsaved: false,
        }
    }

    /// Reads the logs not read before. A log that cannot be read this
    /// once is tried again at the next start.
    pub fn take_in(&mut self, logs: &[PathBuf], read: impl Fn(&Path) -> io::Result<Option<Run>>) {
        for log in logs {
            let Some(key) = key(log) else { continue };
            if self.file.logs.contains(&key) {
                continue;
            }
            let Ok(run) = read(log) else { continue };
            self.file.logs.insert(key);
            self.unsaved = true;
            if let Some(run) = run {
                self.add(run);
            }
        }
    }

    /// A run that is over. A run is told from another by when it was
    /// started; one already known stays as it is.
    pub fn add(&mut self, run: Run) {
        if self.started.insert(run.started) {
            self.file.runs.push(run);
            self.unsaved = true;
        } else if self.anew
            && let Some(known) = self.file.runs.iter_mut().find(|r| r.started == run.started)
            && *known != run
        {
            *known = run;
            self.unsaved = true;
        }
    }

    pub fn knows(&self, started: DateTime<Utc>) -> bool {
        self.started.contains(&started)
    }

    pub fn runs(&self) -> &[Run] {
        &self.file.runs
    }

    /// Writes the file if there is anything new: beside it first,
    /// then in its place, so that a half-written file is never read.
    pub fn save(&mut self) -> Result<(), String> {
        if !self.unsaved {
            return Ok(());
        }
        let text = serde_json::to_string(&self.file).map_err(|e| e.to_string())?;
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        }
        let beside = self.path.with_extension("json.new");
        std::fs::write(&beside, text).map_err(|e| e.to_string())?;
        std::fs::rename(&beside, &self.path).map_err(|e| e.to_string())?;
        self.unsaved = false;
        Ok(())
    }
}

fn key(log: &Path) -> Option<(String, u64)> {
    let name = log.file_name()?.to_string_lossy().into_owned();
    Some((name, log.metadata().ok()?.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(started: &str, hours: i64) -> Run {
        let started: DateTime<Utc> = started.parse().unwrap();
        Run {
            started,
            ended: Some(started + chrono::TimeDelta::hours(hours)),
            clean: true,
            stays: Vec::new(),
            channel: None,
            version: None,
        }
    }

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("eight-bells-kept-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_log_is_read_once_and_its_run_outlives_it() {
        let folder = folder("once");
        let log = folder.join("a.log");
        std::fs::write(&log, "one run").unwrap();
        let file = folder.join("runs.json");

        let mut kept = Kept::open(file.clone());
        kept.take_in(std::slice::from_ref(&log), |_| {
            Ok(Some(run("2026-05-16T10:15:00Z", 2)))
        });
        assert_eq!(kept.runs().len(), 1);
        kept.save().unwrap();

        // read before: not read again
        let mut kept = Kept::open(file.clone());
        kept.take_in(std::slice::from_ref(&log), |_| panic!("read a second time"));
        assert_eq!(kept.runs().len(), 1);

        // the log is gone, the run is not
        std::fs::remove_file(&log).unwrap();
        let mut kept = Kept::open(file);
        kept.take_in(&[], |_| Ok(None));
        assert_eq!(kept.runs(), [run("2026-05-16T10:15:00Z", 2)]);
        assert!(kept.knows("2026-05-16T10:15:00Z".parse().unwrap()));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_copy_of_a_log_is_the_same_run_and_an_unread_log_is_tried_again() {
        let folder = folder("copy");
        std::fs::create_dir_all(folder.join("ptu")).unwrap();
        let (live, ptu, bad) = (
            folder.join("a.log"),
            folder.join("ptu/a.log"),
            folder.join("b.log"),
        );
        for log in [&live, &ptu, &bad] {
            std::fs::write(log, "one run").unwrap();
        }
        let mut kept = Kept::open(folder.join("runs.json"));
        let reads = std::cell::Cell::new(0);
        kept.take_in(&[live, ptu, bad.clone()], |log| {
            reads.set(reads.get() + 1);
            if log.ends_with("b.log") {
                Err(io::Error::other("in use"))
            } else {
                Ok(Some(run("2026-05-16T10:15:00Z", 2)))
            }
        });
        assert_eq!((kept.runs().len(), reads.get()), (1, 2));
        kept.take_in(&[bad], |_| Ok(Some(run("2026-05-17T10:15:00Z", 1))));
        assert_eq!(kept.runs().len(), 2);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn read_differently_the_logs_there_are_read_anew() {
        let folder = folder("anew");
        let log = folder.join("a.log");
        std::fs::write(&log, "one run").unwrap();
        let file = folder.join("runs.json");
        let old = File {
            reading: READING - 1,
            logs: HashSet::from([("a.log".to_string(), 7)]),
            runs: vec![
                run("2026-05-16T10:15:00Z", 2),
                run("2025-01-01T10:00:00Z", 3),
            ],
        };
        std::fs::write(&file, serde_json::to_string(&old).unwrap()).unwrap();

        let mut kept = Kept::open(file);
        kept.take_in(&[log], |_| Ok(Some(run("2026-05-16T10:15:00Z", 4))));
        // the log still there says four hours now; the run of the log long gone stays
        assert_eq!(
            kept.runs(),
            [
                run("2026-05-16T10:15:00Z", 4),
                run("2025-01-01T10:00:00Z", 3)
            ]
        );
        let _ = std::fs::remove_dir_all(folder);
    }
}
