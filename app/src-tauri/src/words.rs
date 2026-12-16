//! What a bell says, for the notification that goes with its sound.

use eight_bells_engine::{Bell, BellKind, Left};

#[derive(Clone, serde::Serialize)]
pub struct Words {
    pub title: String,
    pub body: String,
}

fn span(seconds: i64) -> String {
    let minutes = (seconds.abs() + 30) / 60;
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

pub fn words(bell: &Bell, left: &Left) -> Words {
    let name = bell.name.as_deref().unwrap_or("Commitment");
    let over = |seconds: Option<i64>| match seconds {
        Some(s) if s < 0 => format!("{} over.", span(s)),
        _ => String::new(),
    };
    let (title, body) = match bell.kind {
        BellKind::CapAhead => ("Today's cap is near".into(), "Fifteen minutes left.".into()),
        BellKind::CapReached => (
            "Today's cap is reached".into(),
            "That was the playtime you set for today.".into(),
        ),
        BellKind::CapOver => ("Past today's cap".into(), over(left.today_seconds)),
        BellKind::WeekAhead => (
            "This week's cap is near".into(),
            "Fifteen minutes left.".into(),
        ),
        BellKind::WeekReached => (
            "This week's cap is reached".into(),
            "That was the playtime you set for the week.".into(),
        ),
        BellKind::WeekOver => ("Past this week's cap".into(), over(left.week_seconds)),
        BellKind::Commitment if bell.splash => (
            format!("{name}, now"),
            "You kept this time for something else, and none of it is for playing.".into(),
        ),
        BellKind::Commitment => (
            format!("{name}, now"),
            "You kept this time for something else.".into(),
        ),
        BellKind::BedtimeAhead => ("Bedtime is near".into(), "Time to wind down.".into()),
        BellKind::Bedtime => ("Eight bells".into(), "It is past your bedtime.".into()),
    };
    Words { title, body }
}

/// What the splash says when several slots have nothing left at
/// once: the first by name, the others named after it. One window
/// says it all.
pub fn splash(bells: &[&Bell], left: &Left) -> Option<Words> {
    let (first, others) = bells.split_first()?;
    let mut said = words(first, left);
    let names: Vec<&str> = others.iter().filter_map(|b| b.name.as_deref()).collect();
    if !names.is_empty() {
        said.body = format!("{} The same goes for: {}.", said.body, names.join(", "));
    }
    Some(said)
}

/// One line for the tray: what is left today.
pub fn tooltip(left: &Left) -> String {
    let today = match left.today_seconds {
        Some(s) if s >= 0 => format!("{} left today", span(s)),
        Some(s) => format!("{} past today's cap", span(s)),
        None => "no cap today".into(),
    };
    match &left.commitment {
        Some(c) if c.seconds == 0 => format!("Eight Bells — {}, now · {today}", c.name),
        _ => format!("Eight Bells — {today}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_read_like_a_person_says_them() {
        assert_eq!(span(0), "0 min");
        assert_eq!(span(600), "10 min");
        assert_eq!(span(3600), "1 h");
        assert_eq!(span(-4200), "1 h 10 min");
    }
}
