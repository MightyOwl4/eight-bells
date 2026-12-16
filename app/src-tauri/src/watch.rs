//! The watch: reads the game's logs, sees what is running, and asks
//! the engine what that comes to.

use std::{collections::HashSet, path::PathBuf, time::SystemTime};

use chrono::{DateTime, Datelike, FixedOffset, Local, NaiveDate, TimeDelta, Utc};
use eight_bells_engine::{
    DayRange, Input, LimitSet, Output, Presence, PresenceState, Span, day_at, judge,
};
use eight_bells_sclog::{Follower, Run, backups, find, read_log};

use crate::{
    kept::Kept,
    log,
    presence::{Eye, Running},
};

/// The runs read, kept beside the limits.
pub const RUNS_FILE: &str = "runs.json";

/// The most days the engine judges at once.
const MOST_DAYS: i64 = 800;

pub struct Watch {
    pub installs: Vec<find::Install>,
    /// The runs that are over: read from the game's logs once and
    /// kept from then on.
    kept: Kept,
    followers: Vec<Follower>,
    /// The runs in the live logs as they would stand if no more were
    /// written: one that is gone from its log at the next look is
    /// over, and is kept.
    closed: Vec<Run>,
    /// The runs in the live logs, as of the last look.
    live: Vec<Run>,
    /// Counts up when the limits were read anew.
    pub limits_version: u64,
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
    pub in_universe: bool,
    /// The player's day now.
    pub today: NaiveDate,
}

impl Watch {
    /// Finds the game and reads its kept logs — seconds of work.
    pub fn begin(limits_path: PathBuf) -> Watch {
        let installs = find::installs();
        // A channel's folder is often made as a copy of another, logs
        // and all: a run is one run however many folders hold its log.
        let mut kept = Kept::open(limits_path.with_file_name(RUNS_FILE));
        let logs: Vec<PathBuf> = installs
            .iter()
            .flat_map(|install| backups(&install.folder))
            .collect();
        kept.take_in(&logs, read_log);
        save(&mut kept);
        let followers = installs
            .iter()
            .map(|i| Follower::new(i.game_log()))
            .collect();
        Watch {
            installs,
            kept,
            followers,
            closed: Vec::new(),
            live: Vec::new(),
            limits_version: 0,
            eye: Eye::new(),
            asked: None,
            limits_path,
            limits: Vec::new(),
            limits_read: None,
            limits_error: None,
        }
    }

    /// What is running, what is left, which bells are due. Asked
    /// every couple of seconds, so it judges the last days only.
    pub fn look(
        &mut self,
        now: DateTime<Local>,
        silenced_until: Option<DateTime<Local>>,
    ) -> Result<Look, String> {
        self.read_limits();
        let running = self.eye.look(now.with_timezone(&Utc));
        let game_running = matches!(running, Running::Game { .. });

        self.live.clear();
        let before = std::mem::take(&mut self.closed);
        for follower in &mut self.followers {
            // a log that cannot be read this once is read the next time
            let _ = follower.poll();
            self.live.extend(follower.run(game_running));
            self.closed.extend(follower.run(false));
        }
        // the game began a new log: the run of the one before is over
        for run in before {
            if !self.closed.iter().any(|now| now.started == run.started) {
                self.kept.add(run);
            }
        }
        save(&mut self.kept);
        // a live log that is a copy of a kept one, or of another
        let mut seen = HashSet::new();
        self.live
            .retain(|run| !self.kept.knows(run.started) && seen.insert(run.started));
        let in_universe = self
            .live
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
            spans: self.spans(),
            limits: self.limits.clone(),
            // the player's day may still be yesterday's
            range: DayRange {
                from: today - TimeDelta::days(1),
                to: today,
            },
            presence,
            since: self.asked,
            silenced_until: silenced_until.map(|at| at.fixed_offset()),
        };
        let output = judge(&input)?;
        self.asked = Some(now);
        Ok(Look {
            output,
            running,
            in_universe,
            today: day_at(&self.limits, now),
        })
    }

    /// Every day there is a log for, judged: for the chart. Asked
    /// now and then, not at every look.
    pub fn history(&self, now: DateTime<Local>) -> Result<Output, String> {
        let today = now.date_naive();
        let first = self
            .kept
            .runs()
            .iter()
            .chain(&self.live)
            .map(|run| local(run.started).date_naive())
            .min()
            .unwrap_or(today);
        // to the end of this week: the days to come have their
        // commitments to show, though nothing was played in them yet
        let sunday = today + TimeDelta::days(6 - i64::from(today.weekday().num_days_from_monday()));
        // the engine judges so many days at once and no more
        let first = first.max(sunday - TimeDelta::days(MOST_DAYS - 1));
        judge(&Input {
            now: now.fixed_offset(),
            spans: self.spans(),
            limits: self.limits.clone(),
            range: DayRange {
                from: first,
                to: sunday,
            },
            presence: Presence::default(),
            since: None,
            silenced_until: None,
        })
    }

    /// What statistics are summed from: every run known, and the day
    /// as the limits now have it.
    pub fn facts(&self, now: DateTime<Local>) -> crate::stats::Known {
        let today = day_at(&self.limits, now.fixed_offset());
        let mut sets: Vec<&LimitSet> = self.limits.iter().collect();
        sets.sort_by_key(|set| set.made_on);
        crate::stats::Known {
            runs: self.kept.runs().iter().chain(&self.live).cloned().collect(),
            turn: eight_bells_engine::day_turns_at(&self.limits, today),
            kinds: sets
                .iter()
                .rev()
                .find(|set| set.made_on <= today)
                .or(sets.first())
                .map(|set| set.week.to_vec()),
        }
    }

    /// The game's runs as the engine takes them: each stay in the
    /// universe, in local time, with the start of its run.
    fn spans(&self) -> Vec<Span> {
        self.kept
            .runs()
            .iter()
            .chain(&self.live)
            .flat_map(|run| {
                run.stays.iter().map(|stay| Span {
                    run_started: local(run.started),
                    from: local(stay.from),
                    to: stay.to.map(local),
                })
            })
            .collect()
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
        self.limits_version += 1;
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

/// A file that cannot be written costs nothing now: the logs are
/// read again at the next start.
fn save(kept: &mut Kept) {
    if let Err(why) = kept.save() {
        log::fault(&format!("the runs read were not kept: {why}"));
    }
}

fn local(at: DateTime<Utc>) -> DateTime<FixedOffset> {
    at.with_timezone(&Local).fixed_offset()
}
