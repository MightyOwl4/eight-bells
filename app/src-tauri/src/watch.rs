//! The watch: reads the game's logs, sees what is running, and asks
//! the engine what that comes to.

use std::{path::PathBuf, time::SystemTime};

use chrono::{DateTime, FixedOffset, Local, TimeDelta, Utc};
use eight_bells_engine::{DayRange, Input, LimitSet, Output, Presence, PresenceState, Span, judge};
use eight_bells_sclog::{Follower, Run, backups, find, read_log};

use crate::presence::{Eye, Running};

/// The days the report covers, today included.
const DAYS_BACK: i64 = 56;

pub struct Watch {
    pub installs: Vec<find::Install>,
    /// The runs in the kept logs, read once.
    past: Vec<Run>,
    followers: Vec<Follower>,
    eye: Eye,
    /// When the engine was last asked: bells since then are due.
    asked: Option<DateTime<FixedOffset>>,
    limits_path: PathBuf,
    limits: Vec<LimitSet>,
    limits_read: Option<SystemTime>,
    /// Why the limits file could not be used, if it could not.
    pub limits_error: Option<String>,
}

pub struct Look {
    pub output: Output,
    pub running: Running,
}

impl Watch {
    /// Finds the game and reads its kept logs — seconds of work.
    pub fn begin(limits_path: PathBuf) -> Watch {
        let installs = find::installs();
        let mut past = Vec::new();
        for install in &installs {
            for log in backups(&install.folder) {
                if let Ok(Some(run)) = read_log(&log) {
                    past.push(run);
                }
            }
        }
        let followers = installs
            .iter()
            .map(|i| Follower::new(i.game_log()))
            .collect();
        Watch {
            installs,
            past,
            followers,
            eye: Eye::new(),
            asked: None,
            limits_path,
            limits: Vec::new(),
            limits_read: None,
            limits_error: None,
        }
    }

    pub fn look(
        &mut self,
        now: DateTime<Local>,
        silenced_until: Option<DateTime<Local>>,
    ) -> Result<Look, String> {
        self.read_limits();
        let running = self.eye.look();
        let game_running = matches!(running, Running::Game { .. });

        let mut runs: Vec<&Run> = self.past.iter().collect();
        let mut live = Vec::new();
        for follower in &mut self.followers {
            // a log that cannot be read this once is read the next time
            let _ = follower.poll();
            live.extend(follower.run(game_running));
        }
        runs.extend(live.iter());
        let in_universe = live
            .iter()
            .any(|run| run.stays.last().is_some_and(|s| s.to.is_none()));

        let presence = match running {
            Running::Nothing => Presence::default(),
            Running::Launcher { since } => Presence {
                state: PresenceState::Launcher,
                since: Some(local(since)),
            },
            Running::Game { since } => Presence {
                state: if in_universe {
                    PresenceState::Universe
                } else {
                    PresenceState::Game
                },
                since: Some(local(since)),
            },
        };
        let today = now.date_naive();
        let now = now.fixed_offset();
        let input = Input {
            now,
            spans: spans(&runs),
            limits: self.limits.clone(),
            range: DayRange {
                from: today - TimeDelta::days(DAYS_BACK - 1),
                to: today,
            },
            presence,
            since: self.asked,
            silenced_until: silenced_until.map(|at| at.fixed_offset()),
        };
        let output = judge(&input)?;
        self.asked = Some(now);
        Ok(Look { output, running })
    }

    /// Reads `limits.json` when it is new or was changed. A file
    /// that cannot be used leaves the limits as they were.
    fn read_limits(&mut self) {
        let changed = std::fs::metadata(&self.limits_path)
            .and_then(|m| m.modified())
            .ok();
        if changed == self.limits_read {
            return;
        }
        self.limits_read = changed;
        if changed.is_none() {
            self.limits.clear();
            self.limits_error = None;
            return;
        }
        let read = std::fs::read_to_string(&self.limits_path)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                serde_json::from_str::<Vec<LimitSet>>(text.trim_start_matches('\u{feff}'))
                    .map_err(|e| e.to_string())
            });
        match read {
            Ok(limits) => {
                self.limits = limits;
                self.limits_error = None;
            }
            Err(why) => self.limits_error = Some(why),
        }
    }
}

fn local(at: DateTime<Utc>) -> DateTime<FixedOffset> {
    at.with_timezone(&Local).fixed_offset()
}

/// The game's runs as the engine takes them: each stay in the
/// universe, in local time, with the start of its run.
fn spans(runs: &[&Run]) -> Vec<Span> {
    runs.iter()
        .flat_map(|run| {
            run.stays.iter().map(|stay| Span {
                run_started: local(run.started),
                from: local(stay.from),
                to: stay.to.map(local),
            })
        })
        .collect()
}
