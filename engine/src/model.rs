//! What goes into the engine and what comes out. Plain data: every
//! caller (the app, the Python extension, the WebAssembly package)
//! passes and receives the same JSON.

use std::collections::BTreeMap;

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};

/// A moment as the player's machine shows it: local time with its
/// offset. The engine never looks up a time zone.
pub type Local = DateTime<FixedOffset>;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub now: Local,
    /// Time in the universe. Order does not matter.
    #[serde(default)]
    pub spans: Vec<Span>,
    /// Every limit set the player ever saved. Order does not matter.
    #[serde(default)]
    pub limits: Vec<LimitSet>,
    /// The days to report on, both ends included.
    pub range: DayRange,
    /// What is running now. Not given: nothing is.
    #[serde(default)]
    pub presence: Presence,
    /// When the caller last asked. Bells that fell after it, up to
    /// now, are due; earlier ones have been rung. Not given: no bell
    /// is due, only the next one is told.
    #[serde(default)]
    pub since: Option<Local>,
    /// Silence: no bell is due before this.
    #[serde(default)]
    pub silenced_until: Option<Local>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Presence {
    #[serde(default)]
    pub state: PresenceState,
    /// When what is running was started: the launcher for
    /// `launcher`, the game for `game` and `universe` (not when the
    /// universe was entered). Not given: now.
    #[serde(default)]
    pub since: Option<Local>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresenceState {
    #[default]
    Away,
    Launcher,
    /// The game runs, the player is not in the universe.
    Game,
    Universe,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    /// When the game was started for the run this span is part of.
    /// It decides the day: a late night counts against the evening
    /// it began.
    pub run_started: Local,
    pub from: Local,
    /// None: still in the universe.
    #[serde(default)]
    pub to: Option<Local>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DayRange {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

/// The limits as saved on one day. They judge from that day onward,
/// until a later set takes over; the first set ever saved also
/// judges everything before it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimitSet {
    pub made_on: NaiveDate,
    /// The hour the player's day turns over. Not set: the end of
    /// bedtime (the earliest, where day kinds differ), and without a
    /// bedtime 06:00.
    #[serde(default, with = "time_of_day::optional")]
    pub day_turns_at: Option<NaiveTime>,
    /// The day kind of each day of the week, Monday first.
    pub week: [String; 7],
    /// What each day kind allows. A kind that is not listed has no
    /// cap and no bedtime.
    #[serde(default)]
    pub kinds: BTreeMap<String, KindLimits>,
    /// A bedtime for one night of the week alone, by the weekday it
    /// begins on (0 is Monday), in place of the rule. `null`: that
    /// night has no bedtime.
    #[serde(default)]
    pub nights: BTreeMap<u8, Option<Bedtime>>,
    #[serde(default)]
    pub weekly_cap_minutes: Option<u32>,
    #[serde(default)]
    pub commitments: Vec<Commitment>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindLimits {
    #[serde(default)]
    pub daily_cap_minutes: Option<u32>,
    /// For the night before a day of this kind: when to go to bed
    /// follows from when to get up.
    #[serde(default)]
    pub bedtime: Option<Bedtime>,
}

/// A slot of the week kept for something else.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commitment {
    pub id: String,
    pub name: String,
    pub days: Days,
    #[serde(with = "time_of_day")]
    pub from: NaiveTime,
    /// At or before `from`: the slot ends on the next day.
    #[serde(with = "time_of_day")]
    pub to: NaiveTime,
    /// Play allowed inside the slot. 0: none.
    #[serde(default)]
    pub allowance_minutes: u32,
}

/// Which days a commitment falls on. A day runs from its turn-over
/// hour to the next, so a slot after midnight and before that hour
/// is part of the night of the day before.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Days {
    Kind(String),
    /// 0 is Monday.
    Weekdays(Vec<u8>),
}

/// Sleep: a commitment with no allowance, from `at` until `until`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bedtime {
    #[serde(with = "time_of_day")]
    pub at: NaiveTime,
    #[serde(with = "time_of_day")]
    pub until: NaiveTime,
    #[serde(default = "default_lead")]
    pub lead_minutes: u32,
}

fn default_lead() -> u32 {
    30
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Output {
    pub days: Vec<DayVerdict>,
    pub weeks: Vec<WeekVerdict>,
    pub left: Left,
    pub bells: Bells,
}

/// What is left, now. Seconds go below zero once a cap is passed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Left {
    /// None: today has no cap.
    pub today_seconds: Option<i64>,
    pub week_seconds: Option<i64>,
    /// The commitment running now with the least left.
    pub commitment: Option<LeftCommitment>,
    pub next_commitment: Option<NextCommitment>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LeftCommitment {
    pub id: String,
    pub name: String,
    /// Of the allowance; never below zero.
    pub seconds: i64,
    pub until: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NextCommitment {
    pub id: String,
    pub name: String,
    pub from: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bells {
    /// To ring now, earliest first. Of a bell that repeats, only the
    /// latest.
    pub due: Vec<Bell>,
    /// When to ask again if nothing changes before: the next bell
    /// should the player stay as they are. Ask at once when a span
    /// opens or closes or what is running changes.
    pub next: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bell {
    pub kind: BellKind,
    pub at: NaiveDateTime,
    /// The commitment, for the bells of one.
    pub id: Option<String>,
    pub name: Option<String>,
    /// Shown, not sounded: the launcher was opened with nothing left.
    pub splash: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BellKind {
    CapAhead,
    CapReached,
    CapOver,
    WeekAhead,
    WeekReached,
    WeekOver,
    Commitment,
    BedtimeAhead,
    Bedtime,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DayVerdict {
    pub day: NaiveDate,
    /// When this day begins; it ends where the next one begins.
    pub from: NaiveDateTime,
    /// None when no limits were ever saved.
    pub kind: Option<String>,
    pub played_seconds: i64,
    /// The day's time in the universe where it fell, earliest first.
    /// A stretch may run past the day's end: it is the day's all the
    /// same.
    pub play: Vec<Stretch>,
    pub cap_minutes: Option<u32>,
    pub cap: CapState,
    /// The commitments (bedtime among them, id "bedtime") whose slot
    /// begins on this day.
    pub commitments: Vec<Occurrence>,
    pub colour: Colour,
    /// A limit set other than the first was saved on this day.
    pub limits_changed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Stretch {
    pub from: NaiveDateTime,
    /// Now, for one still going on.
    pub to: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Occurrence {
    pub id: String,
    pub name: String,
    pub from: NaiveDateTime,
    pub to: NaiveDateTime,
    pub allowance_seconds: i64,
    pub played_seconds: i64,
    pub state: CommitmentState,
    /// The moment the allowance ran out; play inside the slot after
    /// it is what broke the commitment.
    pub broken_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WeekVerdict {
    /// The Monday.
    pub week: NaiveDate,
    pub played_seconds: i64,
    pub cap_minutes: Option<u32>,
    pub cap: CapState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CapState {
    Within,
    Stretched,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CommitmentState {
    Kept,
    Broken,
    /// Not over yet, and not broken so far.
    Pending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Colour {
    Ok,
    Stretched,
    Broken,
}

/// A time of day written "HH:MM" (seconds accepted).
mod time_of_day {
    use chrono::NaiveTime;
    use serde::{Deserialize, Deserializer};

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<NaiveTime, D::Error> {
        let text = String::deserialize(d)?;
        NaiveTime::parse_from_str(&text, "%H:%M")
            .or_else(|_| NaiveTime::parse_from_str(&text, "%H:%M:%S"))
            .map_err(|_| serde::de::Error::custom(format!("not a time of day: {text:?}")))
    }

    pub mod optional {
        use chrono::NaiveTime;
        use serde::{Deserialize, Deserializer};

        #[derive(Deserialize)]
        struct Wrapped(#[serde(with = "super")] NaiveTime);

        pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<NaiveTime>, D::Error> {
            Ok(Option::<Wrapped>::deserialize(d)?.map(|w| w.0))
        }
    }
}
