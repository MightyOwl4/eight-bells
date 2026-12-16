# 002 — Statistics

Status: **draft, being clarified** (2026-12-16: standalone only, the
game's own numbers wanted, both pictures of "when", nothing shared;
three questions open). Follows 001 (the
limits, the bells, the chart).

## Why

The chart answers "how did I do against my limits". It does not
answer "how do I play": how much in all, at what hours, in how long
sittings, and whether it is getting better. A player who is trying to
change a habit wants to see the habit.

Eight Bells is a playtime log first: it reads every log the game
keeps, and keeps what it has read. Statistics is where that log is
read as a whole — of use to a player who has set no limit at all.

## What

A third screen beside Playtime and Setup: **Statistics**. It is for
reading, not for acting on — nothing on it rings, and nothing on it
is judged anew.

It says, over a span of time the player picks (this week, this
month, the last three months, everything there is):

### How much

- Time in the universe in all, and per day played, per day of the
  calendar, per week.
- The days played and the days not.
- The longest sitting, the usual sitting, how many sittings.

### The trend

Playtime by the day is spiky — nothing on a busy Tuesday, nine hours
on a Saturday — and a change of habit hides in it. So the days are
smoothed into lines, drawn over the bars:

- **the last 7 days**: how you play now;
- **the last 28 days**: your usual.

The line of now above the line of the usual: you are playing more
than you do. Below: you are easing off. The gap says by how much.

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
22:00: 9 of the last 12." The commitments and bedtime now in force
are outlined over it, as the bands of the week view — so it shows
whether the habit lies within the hours meant to be kept.

**The year of days** — when did I play a lot? One small square for
each day, the weeks side by side, shaded by how much was played that
day. Over a long span it shows what the usual week averages away:
the runs of days, the breaks, the heavy stretch after a patch. It
stands with the trend, and is for spans of three months and more.

Beside them: work days against free days.

### Against the limits

- Of the days with a cap: how many within it, past it, far past it.
- Each commitment, bedtime among them: kept how often, broken how
  often, and by how much when broken.
- The longest run of days in a row with nothing stretched or broken,
  and the run going now.

### The game's own

Told by the source, not by the engine — they are about Star Citizen:

- Time with the game running against time in the universe (the
  menus, the loading, the queue).
- Runs that ended without the game saying goodbye — crashes and
  kills.
- Each channel (LIVE, PTU, …) on its own, and the share of each in
  the whole: how much of your time went to testing. For most it will
  say all of it was LIVE; that is worth seeing too.

A channel is what the game says it ran as, not the folder its log
lies in: players copy one channel's folder to make another, logs and
all.

## What it is not

- Not a leaderboard, not shared, not sent anywhere. The numbers stay
  on the machine like everything else. Pictures such as the usual
  week and the year of days would be fun to share and to compare —
  and that runs against what Eight Bells is. If it is ever built, it
  is Bosun's to build, for players who chose to share there.
- Not a judge. Looking back uses the verdicts 001 already gives; a
  limit changed today does not rewrite what an old day was.

## For the standalone app

Statistics is the standalone app's. Bosun will not show it: it does
not hold enough of a player's history for the numbers to mean much.
So the sums need not be the engine's; what they take from 001 is its
verdicts, as given.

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
the universe. The channel of a run is not kept yet; the logs still
there will be read once more for it, and a run whose log is already
gone will have none to show.

## Open questions

1. Which of the above matter to you, and what is missing? The list
   is a first guess.
2. The trend: a third line for the long view (the last 13 weeks), so
   that a strong trend shows as three lines fanning out? And the
   weekly cap as a level line across the chart, as so much a day?
3. The share of the channels: a pie was the first thought. A single
   bar split in parts reads better when one part is nearly all of it
   — which it will be for most. Either?
