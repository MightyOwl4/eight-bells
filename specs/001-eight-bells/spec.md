# 001 — Eight Bells

Status: clarified 2026-12-15, plan drafted

## What & why

Some of us play more than we mean to. Break reminders for typing
(Workrave) and the self-set limits of gambling sites work on the same
idea: you state your own limits while calm, and the tool reminds you of
them later.

**Eight Bells** is that for Star Citizen: the player sets limits on
playtime, and is told — by sound first — when one is near, reached or
broken. On a ship, eight bells is the stroke that ends a watch: you
are relieved, go below.

It only ever reminds. It never closes the game, blocks input or
touches the game's files.

## The language

- **Playtime** is time in the universe: from each entry to the leave
  that follows it, or to the end of the game's run when it closed or
  crashed there. Menu time counts for nothing.
- A **cap** is a budget of playtime for a day or a week. Going over
  it is **stretched**: you played more than you planned.
- A **commitment** is a slot of the week kept for something else
  ("07–09, better go run"). It carries an **allowance**: none, or so
  many minutes of play inside the slot ("workdays 18–22, one hour in
  total"). Playing past the allowance is **broken**: you said you
  would do something else and did not.
- **Bedtime** is a commitment with no allowance and a warning ahead
  of it.
- A **bell** is one reminder: a sound, and a Windows notification
  that says in words what rang.
- A **day** is the player's day, not the calendar's. It turns over
  at one hour, by this machine's clock: the hour the player set;
  failing that, the end of bedtime (the earliest, where nights
  differ); failing that, 06:00. That one hour rules everything:
  what is counted, what is judged and how it is drawn.
- A run of the game belongs to the day it was started in, so a late
  night counts against the evening it began — and so does a run
  started after midnight, before the day has turned over.
- A **day kind** is a name for days that are alike — "work day",
  "free day" to begin with. Each day of the week is given one.

## Rules

### Setting limits

- The player says which days of the week are work days and which
  are free; Monday to Friday and the weekend is only the starting
  guess. More kinds may be added.
- A daily cap is set per day kind. A weekly cap stands beside the
  daily ones; the week runs Monday to Sunday.
- A commitment is a day kind or chosen days of the week, a time
  range and an allowance. Commitments may overlap caps and each
  other; each is judged on its own.
- Bedtime is set per day kind: when sleep begins, when it ends, and
  a lead (30 minutes unless changed). The end is what tells an early
  morning's play from a night played through.
- A bedtime is for the night before a day of its kind: when to go to
  bed follows from when to get up. Friday's night is before a free
  day, Sunday's before a work day. That is the rule; any night of
  the week may instead have a bedtime of its own, or none.
- Every limit is optional. A day kind may have no cap, or no
  bedtime; there may be no weekly cap and no commitments. What is
  not set is not judged and never rings.
- Setup is one screen, laid out as a week: the slots are drawn where
  they fall, the caps stand beside the days.
- No limit is softer or harder by a switch. Who wants a softer limit
  changes the limit.
- Changes are kept. The first limits ever set judge everything
  before them too; each later change judges from the day it was made
  onward, and the days before it keep the verdict they had.

### Being reminded

- A cap rings ahead of its end, when it is reached, and now and then
  while play goes on past it. It is the soft kind.
- A commitment rings when its slot begins with the game running, or
  when the allowance runs out, and keeps ringing, more often than a
  cap does, for as long as the game runs — at the menu too. The
  allowance is spent by playtime only; the ringing does not wait for
  the universe.
- Bedtime rings at its lead, at its time, and then as a commitment.
- Entering the universe says what is left: of today, of the week, and
  how long until the next commitment.
- The bells are sounds, because a full-screen game hides everything
  else. Each kind of bell has its own default sound, and the player
  may put a sound file of their own in its place.
- The sound is what the player is meant to notice; the notification
  is there to be read by who switches away from the game to look.
  Nothing of Eight Bells is drawn over the game.
- The tray menu offers "Silence for 15 min" and "Silence for 30
  min". Silence quiets every bell for that long and changes nothing
  else: a stretched day stays stretched. There is nothing to
  configure about it.
- Entering the universe inside a commitment that still has allowance
  is silent.
- Inside a commitment that has none left (or never had any, bedtime
  included): opening the launcher shows a splash, with no sound. It
  can be dismissed, and dismissing it has no consequence. Once the
  game itself runs, menu or universe, the bell is the sound.
- A cap counts and rings in the universe only.

### Looking back

- The info screen is a chart of playtime by day against a scale of
  hours. A bar says how much was played: the main colour up to the
  day's cap, yellow past it, red past one and a half times the cap.
  When it was played is not the bar's to say: a commitment broken is
  told by its mark above the bar, and a day within its cap keeps the
  main colour whatever was broken.
- A bar says how much, not when, and a commitment is about when. So
  above each bar stands a small stack of marks, one for each
  commitment of that day, bedtime among them: kept, broken, or not
  over yet. A player with no commitments sees only bars.
- The week shows its cap the same way.
- A change of limits is a vertical line on the chart, at its day.
- A week can be opened into its **week view**: the seven days as a
  calendar, the time played drawn where it fell — whether or not any
  commitment is set, so it also shows when in the day the player
  plays. Commitments and bedtime are bands behind it; play inside a
  band is red from the moment its allowance ran out. The caps stand
  under the days, as played against allowed.
- In the week view a day's column runs from turn-over to turn-over,
  so a late night is one piece.
- A commitment belongs to the day its slot begins in. A morning run
  missed because the night before was played through is that
  morning's commitment, broken. "Work days, bed at 01:30" is the
  night that follows a work day.

### Where it runs

- The standalone app reads the game's logs on this machine and
  nothing else. No account, nothing sent anywhere. Limits are kept on
  this machine. It finds the game by itself, and can be pointed at it.
- The judging is one engine that other tools may embed. It is given
  limits, playtime and the time, and answers with what is stretched,
  what is broken and when the next bell is due. It reads no file and
  knows no account — and no game: playtime is handed to it.
- Star Citizen's logs are the first source of playtime, not the only
  one the design allows. Other games, or plainly "this program is
  running — count it", may follow.

## Settled ahead of the plan

- The standalone app is a Tauri app with a React front.
- The engine is Rust, also released as a Python extension and as
  WebAssembly.
- Windows first; the game runs nowhere else officially.

## Later

- A week of the player's own: shifts, four-day weeks, a week that
  does not start on Monday. Day kinds carry most of it already.
- Other sources of playtime.
- Commitments that are not of every week: one for a single day (a
  dinner, a deadline), or one that holds between two dates (an exam
  month). A feature of its own.

## Prior art

- Workrave: escalating break reminders, the model for the tone.
- scplay / timein.space (ckuma): playtime totals from the same logs.
  Counts first-to-last line per log, menu included. Its way of
  finding the install (drive scan, the RSI Launcher's log for custom
  library paths) is worth following.

## Out of scope

Closing or blocking the game. Limits set by someone else (parental
control). Phones. Playtime outside the universe.
