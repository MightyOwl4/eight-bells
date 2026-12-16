# 002 — Statistics

Status: **clarified** (2026-12-16), plan next. Follows 001 (the
limits, the bells, the chart).

## Why

The chart answers "how did I do against my limits". It does not
answer "how do I play": how much in all, at what hours, in how long
sittings, and whether it is more of late or less. Some want to see
the habit they are changing; some only want the numbers, as the
playtime scripts and sites before gave them.

Eight Bells is a playtime log first: it reads every log the game
keeps, and keeps what it has read. Statistics is where that log is
read as a whole — of use to a player who has set no limit at all.

## What

A third screen beside Playtime and Setup: **Statistics**. It is for
reading, not for acting on — nothing on it rings.

**Nothing on it is about limits.** No cap, no commitment, no verdict
appears here. It is the place for the player who wants the numbers
and the fun of them and cares for no limit at all; how one did
against one's limits is the Playtime screen's to say.

It says, over a span of time the player picks: the last 30 days, 3
months, 6 months, everything there is — or the lifetime of a patch,
below. The spans reach back from today: a week or a month just begun
has too few days in it to say anything.

### How much

- Time in the universe in all, and per day played, per day of the
  calendar, per week.
- The days played and the days not.
- Streaks and pauses, in days: the longest run of days played in a
  row and the usual one; the longest run of days not played and the
  usual one.
- The longest sitting, the usual sitting, how many sittings.

### The trend

Playtime by the day is spiky — nothing on a busy Tuesday, nine hours
on a Saturday — and a change of habit hides in it. So the days are
smoothed into lines, drawn over the bars:

- **the last 7 days**: how you play now;
- **the last 28 days**: your usual.

The line of now above the line of the usual: you are playing more
than you do. Below: you are easing off. The gap says by how much.
Two lines and no more: no third for the long view, and no line for a
cap.

Both are whole weeks on purpose. A week has its rhythm of work days
and free days, and an average over a span that is not whole weeks
rises and falls with how many weekend days happen to be in it — it
would move every Sunday with nothing changed. (The idea is the
trader's chart of fast and slow averages; its usual spans of 3, 5 and
8 days suit a market, which has no weekend.)

One sentence under the chart says the same in words: "This week: 2 h
10 a day. Your usual: 3 h 05."

### When

Two pictures, for two questions.

**The usual week** — at what hours do I play? The week as a grid of
hours, laid out as the week view is: seven days across, the hours
down from the day's turn-over, so a late night is one piece. Each
hour is shaded by how often the player was in the universe in it,
over the span picked, and says so when pointed at: "Saturdays at
22:00: 9 of the last 12." No limit is drawn over it: this screen is about the play,
not about what was meant.

**The year of days** — when did I play a lot? One small square for
each day, the weeks side by side, shaded by how much was played that
day. Over a long span it shows what the usual week averages away:
the runs of days, the breaks, the heavy stretch after a patch. It
always shows the last year at the least, whatever the span: the days
of the span stand out, the rest are dimmed.

Beside them: work days against free days.

### The game's own

Told by the source, not by the engine — they are about Star Citizen:

- Time with the game running against time in the universe (the
  menus, the loading, the queue).
- Runs that ended without the game saying goodbye — crashes and
  kills.
- Each channel (LIVE, PTU, …) on its own, and the share of each in
  the whole, drawn as one bar split in parts: how much of your time
  went to testing. For most it will say all of it was LIVE; that is
  worth seeing too.

A channel is what the game says it ran as, not the folder its log
lies in: players copy one channel's folder to make another, logs and
all. The log says it near its top (`Environment: PUB`).

### By patch (a stretch)

The span of time may be the lifetime of a patch: "4.10", "4.9". Only
so far as the minor version — 4.10 is every 4.10.x together.

- The log names the version each run was of (`Branch:
  sc-alpha-4.10.0`), so nothing is fetched from anywhere: the app
  makes no request to the network, here as everywhere.
- A patch's lifetime, as this player lived it, runs from their first
  run of it on LIVE to their first run of the next. It is a span of
  time like any other: testing the next patch on the PTU in that
  time falls within it, and shows in the share of the channels.
- It is when the player first played a patch, not the day it was
  released; for a player who was away, the two differ, and the first
  is the one their numbers are about.
- The launcher forces the update, so two patches do not overlap on
  LIVE.

## What it is not

- Not a leaderboard, not shared, not sent anywhere. The numbers stay
  on the machine like everything else. Pictures such as the usual
  week and the year of days would be fun to share and to compare —
  and that runs against what Eight Bells is. If it is ever built, it
  is Bosun's to build, for players who chose to share there.
- Not a judge: it uses no limit and gives no verdict.

## For the standalone app

Statistics is the standalone app's. Bosun will not show it: it does
not hold enough of a player's history for the numbers to mean much.
So the sums need not be the engine's. What they take from 001 is the
day: a day here is the player's day, turning over at the same hour as
everywhere else in the app.

## Later

- One span against another: "this month against the last".

## What it stands on

Both done in 001:

- **All of the history on screen** — the chart and the week view
  reach back as far as the logs do.
- **History the game no longer keeps** — what was read once is kept
  by Eight Bells (`runs.json`), so statistics do not shrink when the
  game clears its logs away.

What is kept today is when each run was and when the player was in
the universe. The channel and the version of a run are not kept yet,
nor when the game ran outside the universe; the logs still there will
be read once more for them, and a run whose log is already gone will
have none to show.

## Open questions

None. Next: the plan.
