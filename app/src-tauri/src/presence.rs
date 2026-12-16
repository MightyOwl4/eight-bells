//! Is the launcher open, is the game running? Read off the list of
//! processes and of windows, by name — nothing of the game itself is
//! touched.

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
    /// When the launcher's window was first seen, while it shows.
    launcher_shown: Option<DateTime<Utc>>,
}

impl Eye {
    pub fn new() -> Eye {
        Eye {
            system: System::new().ok(),
            launcher_shown: None,
        }
    }

    /// `now` is the moment of this look: a launcher first seen in it
    /// was opened then, not a moment after.
    pub fn look(&mut self, now: DateTime<Utc>) -> Running {
        let Some(system) = self.system.as_mut() else {
            return Running::Nothing;
        };
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        // The launcher's window closed, its process stays in the
        // tray: it is open only while it shows a window.
        let launcher: Vec<u32> = system
            .processes_by_exact_name(LAUNCHER.as_ref())
            .map(|p| p.pid().as_u32())
            .collect();
        if shows_a_window(&launcher) {
            self.launcher_shown.get_or_insert(now);
        } else {
            self.launcher_shown = None;
        }
        if let Some(since) = started(system, GAME) {
            Running::Game { since }
        } else if let Some(since) = self.launcher_shown {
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

/// Does any of these processes show a window on the desktop?
#[cfg(windows)]
fn shows_a_window(pids: &[u32]) -> bool {
    use windows::{
        Win32::UI::WindowsAndMessaging::{
            FindWindowExW, GetWindowThreadProcessId, IsWindowVisible,
        },
        core::PCWSTR,
    };
    if pids.is_empty() {
        return false;
    }
    // every top-level window in turn; the list ends with an error
    let mut window = None;
    // SAFETY: the three calls only read the desktop's list of
    // windows; a handle gone stale in between is answered with
    // "no" by each of them.
    unsafe {
        while let Ok(next) = FindWindowExW(None, window, PCWSTR::null(), PCWSTR::null()) {
            let mut pid = 0u32;
            GetWindowThreadProcessId(next, Some(&mut pid));
            if pids.contains(&pid) && IsWindowVisible(next).as_bool() {
                return true;
            }
            window = Some(next);
        }
    }
    false
}

/// Elsewhere there is no launcher; a process is taken for a window.
#[cfg(not(windows))]
fn shows_a_window(pids: &[u32]) -> bool {
    !pids.is_empty()
}
