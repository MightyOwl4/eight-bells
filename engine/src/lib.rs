//! The judging: limits the player set, the time they spent in the
//! universe and the time now go in; what is stretched, what is
//! broken, what is left and which bells are due come out.
//!
//! No file, no clock, no game, no state between calls. Every time is
//! the local time of the player's machine; a clock change shifts one
//! night's arithmetic by an hour and that is accepted.
//!
//! A day here is the player's day: it runs from the turn-over hour
//! to the next one. A run of the game belongs to the day it was
//! started in, and so does a commitment whose slot begins in it.

mod bells;
pub mod model;

use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};

pub use model::*;

/// The most days one call reports on.
pub const MAX_DAYS: i64 = 800;

/// When a day turns over if nothing says otherwise.
const DEFAULT_TURN: NaiveTime = match NaiveTime::from_hms_opt(6, 0, 0) {
    Some(time) => time,
    None => panic!("06:00 is a time"),
};

/// [`judge`] for callers that speak JSON.
pub fn judge_json(input: &str) -> Result<String, String> {
    let input: Input = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let output = judge(&input)?;
    serde_json::to_string(&output).map_err(|e| e.to_string())
}

pub fn judge(input: &Input) -> Result<Output, String> {
    validate(input)?;
    let mut sets: Vec<&LimitSet> = input.limits.iter().collect();
    sets.sort_by_key(|s| s.made_on);
    let now = input.now.naive_local();
    let played = played(input, &sets, now);

    let mut by_day: BTreeMap<NaiveDate, i64> = BTreeMap::new();
    for p in &played {
        *by_day.entry(p.day).or_default() += (p.to - p.from).num_seconds();
    }

    let mut days = Vec::new();
    let mut day = input.range.from;
    while day <= input.range.to {
        days.push(day_verdict(&sets, day, &by_day, &played, now));
        day = next(day);
    }

    let today = day_of(&sets, now);
    let mut weeks = Vec::new();
    let mut monday = monday_of(input.range.from);
    while monday <= input.range.to {
        weeks.push(week_verdict(&sets, monday, today, &by_day));
        monday += TimeDelta::days(7);
    }

    let (left, bells) = bells::now(input, &sets, &played, &by_day, now);
    Ok(Output {
        days,
        weeks,
        left,
        bells,
    })
}

/// One stretch in the universe, in local time, on the day its run
/// was started in.
#[derive(Clone, Copy)]
struct Played {
    day: NaiveDate,
    from: NaiveDateTime,
    /// Now, for a stretch still running.
    to: NaiveDateTime,
    /// Still in the universe.
    open: bool,
}

fn played(input: &Input, sets: &[&LimitSet], now: NaiveDateTime) -> Vec<Played> {
    input
        .spans
        .iter()
        .map(|s| Played {
            day: day_of(sets, s.run_started.naive_local()),
            from: s.from.naive_local(),
            to: s.to.map_or(now, |t| t.naive_local()),
            open: s.to.is_none(),
        })
        .filter(|p| p.to > p.from || (p.open && p.to == p.from))
        .collect()
}

fn validate(input: &Input) -> Result<(), String> {
    let range = input.range;
    if range.to < range.from {
        return Err("range: `to` is before `from`".into());
    }
    if (range.to - range.from).num_days() >= MAX_DAYS {
        return Err(format!("range: more than {MAX_DAYS} days"));
    }
    for set in &input.limits {
        let mut ids: Vec<&str> = set.commitments.iter().map(|c| c.id.as_str()).collect();
        ids.sort_unstable();
        if let Some(pair) = ids.windows(2).find(|pair| pair[0] == pair[1]) {
            return Err(format!(
                "limits of {}: two commitments share the id {:?}",
                set.made_on, pair[0]
            ));
        }
        if ids.contains(&"bedtime") {
            return Err(format!(
                "limits of {}: the id \"bedtime\" is kept for bedtime",
                set.made_on
            ));
        }
        if let Some(night) = set.nights.keys().find(|n| **n > 6) {
            return Err(format!(
                "limits of {}: night {night} is not a day of the week (0 is Monday, 6 Sunday)",
                set.made_on
            ));
        }
        for c in &set.commitments {
            if let Days::Weekdays(days) = &c.days {
                if days.iter().any(|d| *d > 6) {
                    return Err(format!(
                        "commitment {:?}: weekdays run 0 (Monday) to 6",
                        c.id
                    ));
                }
            }
        }
    }
    Ok(())
}

/// The player's day a moment is part of under these limits — the
/// day a limit set saved at that moment is made on.
pub fn day_at(limits: &[LimitSet], at: Local) -> NaiveDate {
    let mut sets: Vec<&LimitSet> = limits.iter().collect();
    sets.sort_by_key(|s| s.made_on);
    day_of(&sets, at.naive_local())
}

/// The hour the player's day turns over on `day` under these limits.
pub fn day_turns_at(limits: &[LimitSet], day: NaiveDate) -> NaiveTime {
    let mut sets: Vec<&LimitSet> = limits.iter().collect();
    sets.sort_by_key(|s| s.made_on);
    turn(in_force(&sets, day))
}

/// The limit set that judges `day`: the last one saved on or before
/// it. Days before the first set are judged by the first.
fn in_force<'a>(sets: &[&'a LimitSet], day: NaiveDate) -> Option<&'a LimitSet> {
    sets.iter()
        .rev()
        .find(|s| s.made_on <= day)
        .or(sets.first())
        .copied()
}

/// The hour a day turns over under `set`.
fn turn(set: Option<&LimitSet>) -> NaiveTime {
    let Some(set) = set else { return DEFAULT_TURN };
    set.day_turns_at
        .or_else(|| {
            set.kinds
                .values()
                .filter_map(|k| k.bedtime.as_ref())
                .chain(set.nights.values().flatten())
                .map(|b| b.until)
                .min()
        })
        .unwrap_or(DEFAULT_TURN)
}

/// The day a moment is part of: its date, or the date before when
/// the day has not turned over yet.
fn day_of(sets: &[&LimitSet], at: NaiveDateTime) -> NaiveDate {
    let date = at.date();
    if at.time() < turn(in_force(sets, date)) {
        date - TimeDelta::days(1)
    } else {
        date
    }
}

fn weekday(day: NaiveDate) -> usize {
    day.weekday().num_days_from_monday() as usize
}

fn monday_of(day: NaiveDate) -> NaiveDate {
    day - TimeDelta::days(weekday(day) as i64)
}

fn next(day: NaiveDate) -> NaiveDate {
    day + TimeDelta::days(1)
}

fn daily_cap(set: Option<&LimitSet>, day: NaiveDate) -> Option<u32> {
    let set = set?;
    set.kinds.get(&set.week[weekday(day)])?.daily_cap_minutes
}

fn cap_state(played_seconds: i64, cap_minutes: Option<u32>) -> CapState {
    match cap_minutes {
        Some(cap) if played_seconds > i64::from(cap) * 60 => CapState::Stretched,
        _ => CapState::Within,
    }
}

fn day_verdict(
    sets: &[&LimitSet],
    day: NaiveDate,
    by_day: &BTreeMap<NaiveDate, i64>,
    played: &[Played],
    now: NaiveDateTime,
) -> DayVerdict {
    let set = in_force(sets, day);
    let kind = set.map(|s| s.week[weekday(day)].clone());
    let cap_minutes = daily_cap(set, day);
    let played_seconds = by_day.get(&day).copied().unwrap_or(0);
    let cap = cap_state(played_seconds, cap_minutes);
    let mut commitments: Vec<Occurrence> = slots(set, day)
        .iter()
        .map(|slot| slot.occurrence(played, now))
        .collect();
    commitments.sort_by_key(|o| o.from);

    let broken = commitments
        .iter()
        .any(|o| o.state == CommitmentState::Broken);
    let colour = if broken {
        Colour::Broken
    } else if cap == CapState::Stretched {
        Colour::Stretched
    } else {
        Colour::Ok
    };
    let mut play: Vec<Stretch> = played
        .iter()
        .filter(|p| p.day == day && p.to > p.from)
        .map(|p| Stretch {
            from: p.from,
            to: p.to,
        })
        .collect();
    play.sort_by_key(|s| s.from);
    let first = sets.first().map(|s| s.made_on);
    let limits_changed = sets
        .iter()
        .any(|s| s.made_on == day && Some(s.made_on) != first);

    DayVerdict {
        day,
        from: day.and_time(turn(set)),
        kind,
        played_seconds,
        play,
        cap_minutes,
        cap,
        commitments,
        colour,
        limits_changed,
    }
}

/// A commitment on one day: its slot and what it allows.
struct Slot<'a> {
    id: &'a str,
    name: &'a str,
    from: NaiveDateTime,
    to: NaiveDateTime,
    allowance_seconds: i64,
    /// Bedtime only: how long ahead it is announced.
    lead_seconds: Option<i64>,
}

/// The bedtime of the night that begins in `day`: that night's own
/// if it has one, else the one set for the kind of day that follows.
fn bedtime_of(set: &LimitSet, day: NaiveDate) -> Option<&Bedtime> {
    match set.nights.get(&(weekday(day) as u8)) {
        Some(own) => own.as_ref(),
        None => set
            .kinds
            .get(&set.week[weekday(next(day))])
            .and_then(|k| k.bedtime.as_ref()),
    }
}

/// The commitments whose slot begins in `day`, bedtime among them.
fn slots(set: Option<&LimitSet>, day: NaiveDate) -> Vec<Slot<'_>> {
    let Some(set) = set else { return Vec::new() };
    let turn = turn(Some(set));
    let weekday = weekday(day);
    let kind = &set.week[weekday];
    // A start before the turn-over hour is after midnight, in the
    // day's night. An end at or before the start is a day later.
    let span = |from: NaiveTime, to: NaiveTime| {
        let start = if from < turn { next(day) } else { day };
        let end = if to <= from { next(start) } else { start };
        (start.and_time(from), end.and_time(to))
    };
    let mut out = Vec::new();
    for c in &set.commitments {
        let falls_today = match &c.days {
            Days::Kind(k) => k == kind,
            Days::Weekdays(days) => days.iter().any(|d| usize::from(*d) == weekday),
        };
        if falls_today {
            let (from, to) = span(c.from, c.to);
            out.push(Slot {
                id: &c.id,
                name: &c.name,
                from,
                to,
                allowance_seconds: i64::from(c.allowance_minutes) * 60,
                lead_seconds: None,
            });
        }
    }
    if let Some(bedtime) = bedtime_of(set, day) {
        let (from, to) = span(bedtime.at, bedtime.until);
        out.push(Slot {
            id: "bedtime",
            name: "Bedtime",
            from,
            to,
            allowance_seconds: 0,
            lead_seconds: Some(i64::from(bedtime.lead_minutes) * 60),
        });
    }
    out
}

impl Slot<'_> {
    /// The pieces of play that fall inside the slot, earliest first.
    fn pieces(&self, played: &[Played]) -> Vec<(NaiveDateTime, NaiveDateTime)> {
        let mut pieces: Vec<_> = played
            .iter()
            .map(|p| (p.from.max(self.from), p.to.min(self.to)))
            .filter(|(from, to)| to > from)
            .collect();
        pieces.sort();
        pieces
    }

    fn occurrence(&self, played: &[Played], now: NaiveDateTime) -> Occurrence {
        let mut played_seconds = 0;
        let mut broken_at = None;
        for (from, to) in self.pieces(played) {
            let left = self.allowance_seconds - played_seconds;
            let length = (to - from).num_seconds();
            if broken_at.is_none() && length > left {
                broken_at = Some(from + TimeDelta::seconds(left.max(0)));
            }
            played_seconds += length;
        }
        Occurrence {
            id: self.id.to_string(),
            name: self.name.to_string(),
            from: self.from,
            to: self.to,
            allowance_seconds: self.allowance_seconds,
            played_seconds,
            state: if broken_at.is_some() {
                CommitmentState::Broken
            } else if self.to > now {
                CommitmentState::Pending
            } else {
                CommitmentState::Kept
            },
            broken_at,
        }
    }
}

/// A week is judged by the limits in force at its end, or today for
/// the week still running.
fn week_verdict(
    sets: &[&LimitSet],
    monday: NaiveDate,
    today: NaiveDate,
    by_day: &BTreeMap<NaiveDate, i64>,
) -> WeekVerdict {
    let sunday = monday + TimeDelta::days(6);
    let played_seconds = by_day.range(monday..=sunday).map(|(_, s)| *s).sum();
    let judged_on = sunday.min(today.max(monday));
    let cap_minutes = in_force(sets, judged_on).and_then(|s| s.weekly_cap_minutes);
    WeekVerdict {
        week: monday,
        played_seconds,
        cap_minutes,
        cap: cap_state(played_seconds, cap_minutes),
    }
}
