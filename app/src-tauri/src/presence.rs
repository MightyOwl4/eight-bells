//! Is the launcher or the game running? Read off the list of
//! processes, by name — nothing of the game itself is touched.

use chrono::{DateTime, Utc};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

const GAME: &str = "StarCitizen.exe";
const LAUNCHER: &str = "RSI Launcher.exe";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Running {
    Nothing,
    Launcher { since: DateTime<Utc> },
    Game { since: DateTime<Utc> },
}

pub struct Eye {
    /// None when the list of processes cannot be had: then nothing is
    /// seen running, and only the logs speak.
    system: Option<System>,
}

impl Eye {
    pub fn new() -> Eye {
        Eye {
            system: System::new().ok(),
        }
    }

    pub fn look(&mut self) -> Running {
        let Some(system) = self.system.as_mut() else {
            return Running::Nothing;
        };
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        if let Some(since) = started(system, GAME) {
            Running::Game { since }
        } else if let Some(since) = started(system, LAUNCHER) {
            Running::Launcher { since }
        } else {
            Running::Nothing
        }
    }
}

/// When the earliest process of that name was started.
fn started(system: &System, name: &str) -> Option<DateTime<Utc>> {
    system
        .processes_by_exact_name(name.as_ref())
        .map(|p| p.start_time())
        .min()
        .and_then(|seconds| DateTime::from_timestamp(i64::try_from(seconds).ok()?, 0))
}
