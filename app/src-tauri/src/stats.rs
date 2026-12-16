//! Statistics: what the runs add up to over a span of days. No limit
//! enters here and no verdict leaves: it is given when the game ran
//! and when the player was in the universe, and nothing else.

use std::collections::{BTreeMap, HashSet};

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Utc};
use eight_bells_sclog::Run;
use serde::Serialize;

/// What the watch knows, as it hands it over for summing.
#[derive(Debug, Clone)]
pub struct Known {
    pub runs: Vec<Run>,
    pub turn: NaiveTime,
    /// None: no limits were ever set.
    pub kinds: Option<Vec<String>>,
}

/// What the window is given: the sums over the span asked for, and
/// what it may ask for next.
#[derive(Debug, Clone, Serialize)]
pub struct Answer {
    pub statistics: Statistics,
    /// The first day there is anything for, and the player's today.
    pub first: NaiveDate,
    pub today: NaiveDate,
    /// Every day there is, whatever the span: the picture of the
    /// days shows the span among them.
    pub days: Vec<Day>,
    pub patches: Vec<Patch>,
}

impl Known {
    /// The sums over `from` to `to`; either left out is as far as
    /// there is anything.
    pub fn answer(
        &self,
        from: Option<NaiveDate>,
        to: Option<NaiveDate>,
        now: DateTime<Utc>,
    ) -> Answer {
        // with no limits set, the week as most live it
        let kinds = self.kinds.clone().unwrap_or_else(|| {
            let mut week = vec!["work day".to_string(); 5];
            week.extend(vec!["free day".to_string(); 2]);
            week
        });
        let facts = Facts {
            runs: &self.runs,
            turn: self.turn,
            kinds: &kinds,
            zone: &chrono::Local,
            now,
        };
        let all = facts.statistics(NaiveDate::MIN, NaiveDate::MAX);
        let statistics = match (from, to) {
            (None, None) => all.clone(),
            _ => facts.statistics(from.unwrap_or(NaiveDate::MIN), to.unwrap_or(NaiveDate::MAX)),
        };
        Answer {
            statistics,
            first: all.from,
            today: all.to,
            days: all.by_day,
            patches: facts.patches(),
        }
    }
}

/// What the sums are made from.
pub struct Facts<'a, Tz: TimeZone> {
    pub runs: &'a [Run],
    /// The hour the player's day turns over, as it is now.
    pub turn: NaiveTime,
    /// The kind of each day of the week, Monday first, as set now.
    pub kinds: &'a [String],
    /// The clock the player lives by.
    pub zone: &'a Tz,
    /// A stay still open ends now.
    pub now: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Statistics {
    /// The span as it was summed: not before the first run, not
    /// after today.
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub days: u32,
    pub days_played: u32,
    pub universe_seconds: i64,
    /// With the game running, the menus and the loading too.
    pub game_seconds: i64,
    /// Runs of the game in which the universe was entered: seconds.
    pub sittings: Tally,
    /// Days played in a row, and days not: in days.
    pub streaks: Tally,
    pub pauses: Tally,
    pub by_day: Vec<Day>,
    pub usual_week: UsualWeek,
    pub kinds: Vec<Kind>,
    pub runs: u32,
    /// Runs that ended without the game saying goodbye.
    pub crashes: u32,
    pub channels: Vec<Channel>,
}

/// How many, the longest, and the usual one — the median, which one
/// marathon does not move.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Tally {
    pub count: u32,
    pub longest: i64,
    pub usual: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Day {
    pub day: NaiveDate,
    pub seconds: i64,
    /// Seconds a day over the 7 days ending with this one.
    pub of_late: f64,
    /// Seconds a day over the 28 days ending with this one.
    pub usual: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UsualWeek {
    /// Where the grid begins: the hour the day turns over.
    pub turn: String,
    /// How many of each day of the week the span holds, Monday first.
    pub weekdays: [u32; 7],
    /// For each day of the week, for each hour from the turn-over: on
    /// how many such days any play fell in that hour.
    pub hours: [[u32; 24]; 7],
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Kind {
    pub kind: String,
    pub days: u32,
    pub days_played: u32,
    pub seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Channel {
    /// As the game writes it: `PUB`, `PTU`. None where the log did
    /// not say, or is gone.
    pub channel: Option<String>,
    pub seconds: i64,
}

/// A version of the game, and the day the player first ran it on
/// LIVE. Its lifetime ends where the next begins.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Patch {
    pub version: String,
    pub from: NaiveDate,
}

/// The channel the players call LIVE, as the game writes it.
const LIVE: &str = "PUB";

impl<Tz: TimeZone> Facts<'_, Tz> {
    fn local(&self, at: DateTime<Utc>) -> NaiveDateTime {
        at.with_timezone(self.zone).naive_local()
    }

    /// The player's day a moment is part of.
    fn day_of(&self, at: NaiveDateTime) -> NaiveDate {
        if at.time() < self.turn {
            at.date() - TimeDelta::days(1)
        } else {
            at.date()
        }
    }

    /// The day a run counts to: the one it was started in.
    fn day_of_run(&self, run: &Run) -> NaiveDate {
        self.day_of(self.local(run.started))
    }

    fn universe(&self, run: &Run) -> i64 {
        run.stays
            .iter()
            .map(|stay| {
                (stay.to.unwrap_or(self.now) - stay.from)
                    .num_seconds()
                    .max(0)
            })
            .sum()
    }

    /// The versions run on LIVE, earliest first.
    pub fn patches(&self) -> Vec<Patch> {
        let mut first: BTreeMap<&str, NaiveDate> = BTreeMap::new();
        for run in self.runs {
            if let (Some(LIVE), Some(version)) = (run.channel.as_deref(), run.version.as_deref()) {
                let day = self.day_of_run(run);
                first
                    .entry(version)
                    .and_modify(|known| *known = (*known).min(day))
                    .or_insert(day);
            }
        }
        let mut patches: Vec<Patch> = first
            .into_iter()
            .map(|(version, from)| Patch {
                version: version.to_string(),
                from,
            })
            .collect();
        patches.sort_by_key(|patch| patch.from);
        patches
    }

    /// The sums over the days `from` to `to`, both counted in.
    pub fn statistics(&self, from: NaiveDate, to: NaiveDate) -> Statistics {
        let today = self.day_of(self.local(self.now));
        let first = self.runs.iter().map(|run| self.day_of_run(run)).min();
        let to = to.min(today);
        let from = from.max(first.unwrap_or(to)).min(to);
        let within = |day: NaiveDate| day >= from && day <= to;

        // the time played, by the day: further back than the span,
        // for the averages that reach back
        let mut played: BTreeMap<NaiveDate, i64> = BTreeMap::new();
        let mut sittings = Vec::new();
        let mut channels: BTreeMap<Option<String>, i64> = BTreeMap::new();
        let (mut universe_seconds, mut game_seconds, mut runs, mut crashes) = (0, 0, 0, 0);
        for run in self.runs {
            let day = self.day_of_run(run);
            let seconds = self.universe(run);
            *played.entry(day).or_default() += seconds;
            if !within(day) {
                continue;
            }
            runs += 1;
            universe_seconds += seconds;
            game_seconds += (run.ended.unwrap_or(self.now) - run.started)
                .num_seconds()
                .max(0);
            if run.ended.is_some() && !run.clean {
                crashes += 1;
            }
            if seconds > 0 {
                sittings.push(seconds);
                *channels.entry(run.channel.clone()).or_default() += seconds;
            }
        }

        let span: Vec<NaiveDate> = from.iter_days().take_while(|day| *day <= to).collect();
        let of = |day: NaiveDate| played.get(&day).copied().unwrap_or(0);
        let mean = |day: NaiveDate, over: i64| {
            (0..over)
                .map(|back| of(day - TimeDelta::days(back)))
                .sum::<i64>() as f64
                / over as f64
        };
        let by_day: Vec<Day> = span
            .iter()
            .map(|&day| Day {
                day,
                seconds: of(day),
                of_late: mean(day, 7),
                usual: mean(day, 28),
            })
            .collect();

        // days played in a row, and days not
        let (mut streaks, mut pauses) = (Vec::new(), Vec::new());
        let mut run_of: Option<(bool, i64)> = None;
        for day in &by_day {
            let was_played = day.seconds > 0;
            run_of = match run_of {
                Some((kind, length)) if kind == was_played => Some((kind, length + 1)),
                ended => {
                    if let Some((kind, length)) = ended {
                        if kind { &mut streaks } else { &mut pauses }.push(length);
                    }
                    Some((was_played, 1))
                }
            };
        }
        if let Some((kind, length)) = run_of {
            if kind { &mut streaks } else { &mut pauses }.push(length);
        }

        let mut kinds: Vec<Kind> = Vec::new();
        let mut weekdays = [0u32; 7];
        for day in &by_day {
            let weekday = day.day.weekday().num_days_from_monday() as usize;
            weekdays[weekday] += 1;
            let name = self.kinds.get(weekday).map_or("day", String::as_str);
            let at = kinds
                .iter()
                .position(|k| k.kind == name)
                .unwrap_or_else(|| {
                    kinds.push(Kind {
                        kind: name.to_string(),
                        days: 0,
                        days_played: 0,
                        seconds: 0,
                    });
                    kinds.len() - 1
                });
            kinds[at].days += 1;
            kinds[at].days_played += u32::from(day.seconds > 0);
            kinds[at].seconds += day.seconds;
        }

        Statistics {
            from,
            to,
            days: by_day.len() as u32,
            days_played: by_day.iter().filter(|day| day.seconds > 0).count() as u32,
            universe_seconds,
            game_seconds,
            sittings: tally(sittings),
            streaks: tally(streaks),
            pauses: tally(pauses),
            by_day,
            usual_week: UsualWeek {
                turn: self.turn.format("%H:%M").to_string(),
                weekdays,
                hours: self.hours(from, to),
            },
            kinds,
            runs,
            crashes,
            channels: {
                let mut channels: Vec<Channel> = channels
                    .into_iter()
                    .map(|(channel, seconds)| Channel { channel, seconds })
                    .collect();
                channels.sort_by_key(|c| -c.seconds);
                channels
            },
        }
    }

    /// The hours of the usual week. Here a moment is its own day's:
    /// a night played through runs on into the next column, as it
    /// did on the clock.
    fn hours(&self, from: NaiveDate, to: NaiveDate) -> [[u32; 24]; 7] {
        let mut seen: HashSet<(NaiveDate, usize)> = HashSet::new();
        let hour = TimeDelta::hours(1);
        for stay in self.runs.iter().flat_map(|run| &run.stays) {
            let begin = self.local(stay.from);
            let end = self.local(stay.to.unwrap_or(self.now));
            if end <= begin {
                continue;
            }
            // the hour of the grid the stay begins in
            let day = self.day_of(begin);
            let opens = day.and_time(self.turn);
            let mut slot = opens + hour * ((begin - opens).num_hours() as i32);
            while slot < end {
                let day = self.day_of(slot);
                if day >= from && day <= to {
                    let of_day = ((slot - day.and_time(self.turn)).num_hours() as usize).min(23);
                    seen.insert((day, of_day));
                }
                slot += hour;
            }
        }
        let mut hours = [[0u32; 24]; 7];
        for (day, of_day) in seen {
            hours[day.weekday().num_days_from_monday() as usize][of_day] += 1;
        }
        hours
    }
}

fn tally(mut all: Vec<i64>) -> Tally {
    all.sort_unstable();
    let Some(&longest) = all.last() else {
        return Tally::default();
    };
    let middle = all.len() / 2;
    let usual = if all.len() % 2 == 1 {
        all[middle]
    } else {
        (all[middle - 1] + all[middle]) / 2
    };
    Tally {
        count: all.len() as u32,
        longest,
        usual,
    }
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;
    use eight_bells_sclog::Stay;

    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        // written as the player's clock shows it, two hours east
        format!("{text}:00+02:00")
            .parse::<DateTime<FixedOffset>>()
            .unwrap()
            .to_utc()
    }

    /// A run with one stay: in the universe the whole of it but the
    /// first ten minutes.
    fn run(from: &str, to: &str) -> Run {
        Run {
            started: at(from),
            ended: Some(at(to)),
            clean: true,
            stays: vec![Stay {
                from: at(from) + TimeDelta::minutes(10),
                to: Some(at(to)),
            }],
            channel: Some("PUB".into()),
            version: Some("4.10".into()),
        }
    }

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    fn sums(runs: &[Run], from: &str, to: &str) -> Statistics {
        let kinds: Vec<String> = ["work day"; 5]
            .iter()
            .chain(&["free day"; 2])
            .map(|k| k.to_string())
            .collect();
        Facts {
            runs,
            turn: NaiveTime::from_hms_opt(6, 0, 0).unwrap(),
            kinds: &kinds,
            zone: &FixedOffset::east_opt(2 * 3600).unwrap(),
            now: at("2026-12-20T12:00"),
        }
        .statistics(day(from), day(to))
    }

    #[test]
    fn how_much_and_how_long() {
        // Monday the 7th to Sunday the 13th of December 2026
        let runs = [
            run("2026-12-07T20:00", "2026-12-07T21:10"), // 1 h
            run("2026-12-08T20:00", "2026-12-08T23:10"), // 3 h
            run("2026-12-08T23:30", "2026-12-09T01:40"), // 2 h, late: still Tuesday's
            run("2026-12-12T10:00", "2026-12-12T15:10"), // 5 h, Saturday
        ];
        let s = sums(&runs, "2026-12-07", "2026-12-13");
        assert_eq!((s.days, s.days_played), (7, 3));
        assert_eq!(s.universe_seconds, 11 * 3600);
        assert_eq!(s.game_seconds, 11 * 3600 + 4 * 600);
        assert_eq!(
            s.sittings,
            Tally {
                count: 4,
                longest: 5 * 3600,
                usual: 9000
            }
        );
        assert_eq!(s.by_day[1].seconds, 5 * 3600, "the late run is Tuesday's");
        assert_eq!(s.by_day[2].seconds, 0);
        // played Mon Tue, not Wed Thu Fri, played Sat, not Sun
        assert_eq!(
            s.streaks,
            Tally {
                count: 2,
                longest: 2,
                usual: 1
            }
        );
        assert_eq!(
            s.pauses,
            Tally {
                count: 2,
                longest: 3,
                usual: 2
            }
        );
        assert_eq!(
            s.kinds[0],
            Kind {
                kind: "work day".into(),
                days: 5,
                days_played: 2,
                seconds: 6 * 3600
            }
        );
        assert_eq!(
            s.kinds[1],
            Kind {
                kind: "free day".into(),
                days: 2,
                days_played: 1,
                seconds: 5 * 3600
            }
        );
        assert_eq!((s.runs, s.crashes), (4, 0));
        assert_eq!(
            s.channels,
            [Channel {
                channel: Some("PUB".into()),
                seconds: 11 * 3600
            }]
        );
    }

    #[test]
    fn the_averages_reach_back_before_the_span() {
        // an hour a day for the four weeks before, then nothing
        let runs: Vec<Run> = (0..28)
            .map(|n| {
                let d = day("2026-11-09") + TimeDelta::days(n);
                run(&format!("{d}T20:00"), &format!("{d}T21:10"))
            })
            .collect();
        let s = sums(&runs, "2026-12-07", "2026-12-13");
        let monday = &s.by_day[0];
        assert_eq!(monday.seconds, 0);
        assert_eq!(monday.of_late, 3600.0 * 6.0 / 7.0);
        assert_eq!(monday.usual, 3600.0 * 27.0 / 28.0);
        assert_eq!(s.by_day[6].of_late, 0.0);
        assert_eq!(s.days_played, 0);
    }

    #[test]
    fn the_usual_week_counts_days_not_hours_played() {
        // two Tuesdays 20:00 to 22:10, one of them on past the turn of the day
        let mut runs = vec![
            run("2026-12-01T20:00", "2026-12-01T22:10"),
            run("2026-12-08T20:00", "2026-12-09T07:10"),
        ];
        runs[1].stays[0].from = at("2026-12-08T21:30");
        let s = sums(&runs, "2026-12-01", "2026-12-13");
        let week = &s.usual_week;
        assert_eq!(week.turn, "06:00");
        // the 1st is a Tuesday: one Monday in the span, two of the rest
        assert_eq!(week.weekdays, [1, 2, 2, 2, 2, 2, 2]);
        // the grid begins at 06:00: 20:00 is its hour 14
        assert_eq!(week.hours[1][14], 1, "20:00 on one Tuesday only");
        assert_eq!(week.hours[1][15], 2, "21:00 on both");
        assert_eq!(week.hours[1][16], 2);
        assert_eq!(week.hours[1][23], 1, "05:00, the end of Tuesday's night");
        assert_eq!(week.hours[2][0], 1, "06:00 is Wednesday's first hour");
        assert_eq!(week.hours[2][1], 1);
        assert_eq!(week.hours[2][2], 0);
    }

    #[test]
    fn the_span_is_cut_to_what_there_is() {
        let runs = [run("2026-12-08T20:00", "2026-12-08T21:10")];
        let s = sums(&runs, "2020-01-01", "2030-01-01");
        assert_eq!((s.from, s.to), (day("2026-12-08"), day("2026-12-20")));
        assert_eq!(s.days, 13);
        let none = sums(&[], "2026-12-01", "2026-12-13");
        assert_eq!((none.days_played, none.sittings.count), (0, 0));
    }

    #[test]
    fn crashes_channels_and_patches() {
        let mut runs = vec![
            run("2026-08-20T20:00", "2026-08-20T21:10"),
            run("2026-08-26T20:00", "2026-08-26T22:10"),
            run("2026-07-16T20:00", "2026-07-16T21:10"),
            run("2026-12-08T20:00", "2026-12-08T21:10"),
        ];
        runs[0].channel = Some("PTU".into());
        runs[2].version = Some("4.9".into());
        runs[3].clean = false;
        runs[3].channel = None;
        let kinds: Vec<String> = Vec::new();
        let facts = Facts {
            runs: &runs,
            turn: NaiveTime::from_hms_opt(6, 0, 0).unwrap(),
            kinds: &kinds,
            zone: &FixedOffset::east_opt(2 * 3600).unwrap(),
            now: at("2026-12-20T12:00"),
        };
        // the PTU's 4.10 of the 20th does not begin the patch: LIVE's of the 26th does
        assert_eq!(
            facts.patches(),
            [
                Patch {
                    version: "4.9".into(),
                    from: day("2026-07-16")
                },
                Patch {
                    version: "4.10".into(),
                    from: day("2026-08-26")
                },
            ]
        );
        let s = facts.statistics(day("2026-07-01"), day("2026-12-20"));
        assert_eq!((s.runs, s.crashes), (4, 1));
        assert_eq!(
            s.channels,
            [
                Channel {
                    channel: Some("PUB".into()),
                    seconds: 3 * 3600
                },
                Channel {
                    channel: None,
                    seconds: 3600
                },
                Channel {
                    channel: Some("PTU".into()),
                    seconds: 3600
                },
            ]
        );
        assert_eq!(s.kinds[0].kind, "day");
    }
}
