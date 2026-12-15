//! What is left, and which bells are due.
//!
//! The engine keeps nothing between calls, so a bell is a moment
//! that can be worked out again from the same facts: the moment a
//! cap's playtime was reached, the moment a slot began with the game
//! running. The caller says when it last asked; what fell since is
//! due. To tell when to ask next, play is taken to go on as it is.

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime, TimeDelta};

use crate::{
    daily_cap, day_of, in_force, monday_of, next, slots, Bell, BellKind, Bells, Input, Left,
    LeftCommitment, LimitSet, NextCommitment, Played, PresenceState, Slot,
};

/// A cap is announced this long before it is reached.
const CAP_AHEAD: i64 = 15 * 60;
/// Past a cap, the bell comes back this often.
const CAP_AGAIN: i64 = 30 * 60;
/// A broken commitment rings this often.
const COMMITMENT_AGAIN: i64 = 10 * 60;
/// How far ahead play is taken to go on, to find the next bell.
const AHEAD_DAYS: i64 = 30;

type Piece = (NaiveDateTime, NaiveDateTime);

pub(crate) fn now(
    input: &Input,
    sets: &[&LimitSet],
    played: &[Played],
    by_day: &BTreeMap<NaiveDate, i64>,
    now: NaiveDateTime,
) -> (Left, Bells) {
    let today = day_of(sets, now);
    let set = in_force(sets, today);
    let monday = monday_of(today);
    let sunday = monday + TimeDelta::days(6);
    let cap = daily_cap(set, today).map(|m| i64::from(m) * 60);
    let week_cap = set
        .and_then(|s| s.weekly_cap_minutes)
        .map(|m| i64::from(m) * 60);

    // yesterday's slots may still run, tomorrow's may be the next
    let mut all_slots = Vec::new();
    for day in [today - TimeDelta::days(1), today, next(today)] {
        all_slots.extend(slots(in_force(sets, day), day));
    }

    let left = Left {
        today_seconds: cap.map(|c| c - by_day.get(&today).copied().unwrap_or(0)),
        week_seconds: week_cap
            .map(|c| c - by_day.range(monday..=sunday).map(|(_, s)| *s).sum::<i64>()),
        commitment: all_slots
            .iter()
            .filter(|s| s.from <= now && now < s.to)
            .map(|s| {
                let spent = s.occurrence(played, now).played_seconds;
                LeftCommitment {
                    id: s.id.to_string(),
                    name: s.name.to_string(),
                    seconds: (s.allowance_seconds - spent).max(0),
                    until: s.to,
                }
            })
            .min_by_key(|c| c.seconds),
        next_commitment: all_slots
            .iter()
            .filter(|s| s.from > now)
            .min_by_key(|s| s.from)
            .map(|s| NextCommitment {
                id: s.id.to_string(),
                name: s.name.to_string(),
                from: s.from,
            }),
    };

    // play as it goes on if the player stays in the universe
    let ahead: Vec<Played> = played
        .iter()
        .map(|p| Played {
            to: if p.open {
                now + TimeDelta::days(AHEAD_DAYS)
            } else {
                p.to
            },
            ..*p
        })
        .collect();
    let started = input.presence.since.map_or(now, |s| s.naive_local());
    let mut ring = Ring {
        since: input.since.map_or(now, |s| s.naive_local()).min(now),
        now,
        game_since: matches!(
            input.presence.state,
            PresenceState::Game | PresenceState::Universe
        )
        .then_some(started),
        launcher_since: (input.presence.state == PresenceState::Launcher).then_some(started),
        due: Vec::new(),
        next: None,
    };

    if let Some(cap) = cap {
        let pieces = pieces_of(&ahead, |day| day == today);
        ring.cap(
            &pieces,
            cap,
            [BellKind::CapAhead, BellKind::CapReached, BellKind::CapOver],
        );
    }
    if let Some(cap) = week_cap {
        let pieces = pieces_of(&ahead, |day| day >= monday && day <= sunday);
        ring.cap(
            &pieces,
            cap,
            [
                BellKind::WeekAhead,
                BellKind::WeekReached,
                BellKind::WeekOver,
            ],
        );
    }
    for slot in &all_slots {
        ring.commitment(slot, &ahead);
    }

    let mut due = ring.due;
    let mut next_bell = ring.next;
    due.sort_by_key(|b| b.at);
    if let Some(until) = input.silenced_until.map(|u| u.naive_local()) {
        if until > now {
            due.clear();
            next_bell = Some(next_bell.map_or(until, |n| n.max(until)));
        }
    }
    (
        left,
        Bells {
            due,
            next: next_bell,
        },
    )
}

/// The play of the days chosen, earliest first.
fn pieces_of(played: &[Played], days: impl Fn(NaiveDate) -> bool) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = played
        .iter()
        .filter(|p| days(p.day) && p.to > p.from)
        .map(|p| (p.from, p.to))
        .collect();
    pieces.sort();
    pieces
}

/// The moment the pieces add up to `seconds` of play.
fn reached(pieces: &[Piece], seconds: i64) -> Option<NaiveDateTime> {
    let mut sum = 0;
    for (from, to) in pieces {
        let length = (*to - *from).num_seconds();
        if sum + length >= seconds {
            return Some(*from + TimeDelta::seconds((seconds - sum).max(0)));
        }
        sum += length;
    }
    None
}

struct Ring {
    since: NaiveDateTime,
    now: NaiveDateTime,
    /// When the game was started, while it runs.
    game_since: Option<NaiveDateTime>,
    /// When the launcher was opened, while only it runs.
    launcher_since: Option<NaiveDateTime>,
    due: Vec<Bell>,
    next: Option<NaiveDateTime>,
}

/// Where a bell's moment stands.
enum When {
    Rung,
    Due,
    Later,
}

impl Ring {
    fn when(&mut self, at: NaiveDateTime) -> When {
        if at > self.now {
            self.next = Some(self.next.map_or(at, |n| n.min(at)));
            When::Later
        } else if at > self.since {
            When::Due
        } else {
            When::Rung
        }
    }

    /// Ahead of the cap, at the cap, and again and again past it —
    /// all counted in playtime, so they only come in the universe.
    fn cap(&mut self, pieces: &[Piece], cap: i64, kinds: [BellKind; 3]) {
        let ahead = (cap > CAP_AHEAD).then_some((cap - CAP_AHEAD, kinds[0]));
        let steps = ahead
            .into_iter()
            .chain(std::iter::once((cap, kinds[1])))
            .chain((1..2000).map(|n| (cap + n * CAP_AGAIN, kinds[2])));
        let mut latest = None;
        for (seconds, kind) in steps {
            let Some(at) = reached(pieces, seconds) else {
                break;
            };
            match self.when(at) {
                When::Later => break,
                When::Due => latest = Some(bell(kind, at, None, false)),
                When::Rung => {}
            }
        }
        self.due.extend(latest);
    }

    fn commitment(&mut self, slot: &Slot, ahead: &[Played]) {
        // when nothing is left of what the slot allows
        let ran_out = if slot.allowance_seconds == 0 {
            Some(slot.from)
        } else {
            reached(&slot.pieces(ahead), slot.allowance_seconds)
        }
        .filter(|at| *at < slot.to);
        let bedtime = slot.lead_seconds.is_some();

        if let Some(game) = self.game_since {
            if let Some(lead) = slot.lead_seconds {
                let at = (slot.from - TimeDelta::seconds(lead)).max(game);
                if at < slot.from {
                    if let When::Due = self.when(at) {
                        self.due
                            .push(bell(BellKind::BedtimeAhead, at, Some(slot), false));
                    }
                }
            }
            if let Some(ran_out) = ran_out {
                // from then on for as long as the game runs, at the
                // menu too
                let kind = if bedtime {
                    BellKind::Bedtime
                } else {
                    BellKind::Commitment
                };
                let mut latest = None;
                let mut at = ran_out.max(game);
                while at < slot.to {
                    match self.when(at) {
                        When::Later => break,
                        When::Due => latest = Some(bell(kind, at, Some(slot), false)),
                        When::Rung => {}
                    }
                    at += TimeDelta::seconds(COMMITMENT_AGAIN);
                }
                self.due.extend(latest);
            }
        }

        // the launcher opened with nothing left: shown, not sounded
        if let (Some(ran_out), Some(opened)) = (ran_out, self.launcher_since) {
            if ran_out <= opened && opened < slot.to {
                if let When::Due = self.when(opened) {
                    let kind = if bedtime {
                        BellKind::Bedtime
                    } else {
                        BellKind::Commitment
                    };
                    self.due.push(bell(kind, opened, Some(slot), true));
                }
            }
        }
    }
}

fn bell(kind: BellKind, at: NaiveDateTime, slot: Option<&Slot>, splash: bool) -> Bell {
    Bell {
        kind,
        at,
        id: slot.map(|s| s.id.to_string()),
        name: slot.map(|s| s.name.to_string()),
        splash,
    }
}
