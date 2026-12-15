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
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DayVerdict {
    pub day: NaiveDate,
    /// When this day begins; it ends where the next one begins.
    pub from: NaiveDateTime,
    /// None when no limits were ever saved.
    pub kind: Option<String>,
    pub played_seconds: i64,
    pub cap_minutes: Option<u32>,
    pub cap: CapState,
    /// The commitments (bedtime among them, id "bedtime") whose slot
    /// begins on this day.
    pub commitments: Vec<Occurrence>,
    pub colour: Colour,
    /// A limit set other than the first was saved on this day.
    pub limits_changed: bool,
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
