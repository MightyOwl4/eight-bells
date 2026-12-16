# 002 — Statistics: plan

How the spec is built. Nothing here changes a rule of 001.

## Where things go

```
sources/sclog/     a run also says its channel and its version
app/src-tauri/
  src/kept.rs      runs.json is read anew once, for those two
  src/stats.rs     the sums: runs + a span of days -> Statistics
  src/lib.rs       one command, `statistics(from, to)`
app/src/
  Statistics.tsx   the third screen
  stats/           its pictures: Trend, YearOfDays, UsualWeek, Share
docs/manual/       a page for the screen
```

The engine is not asked for anything but the hour the day turns
over. No limit, cap or verdict enters `stats.rs`: it is given runs
and nothing else of 001's.

## The facts

A run, as the log reader gives it, gains two things read from the
head of its log:

- `channel` — from `[Trace] Environment:   PUB`. Kept as the game
  writes it; shown as the player knows it (PUB is LIVE).
- `version` — from `Branch: sc-alpha-4.10.0`: the first two numbers,
  "4.10". What follows them (`.0`, `-hotfix`) is dropped.

Both are optional. A run kept from a log that is gone has neither.
`runs.json` carries a number for how logs are read; counting it up
makes the app read once more every log still there, and what the log
says replaces what was kept. Runs of logs long gone stay as they are.

Time with the game running is `ended - started`, already there.

## The day

A day is the player's day. Statistics uses the hour the day turns
over **as it is now**, for the whole of the past: the limits' history
may hold other hours for older days, but one picture of "the usual
week" needs one hour to be drawn from. A run counts to the day it
was started in, as in 001.

Times are this machine's local time.

## The sums

`stats::statistics(runs, span, turn, kinds, zone) -> Statistics`, a
pure function, tested with made-up runs:

- **How much**: time in the universe; days in the span, days played;
  the mean per day played, per day, per week; sittings — a sitting is
  a run of the game in which the universe was entered — how many, the
  longest, the usual (the median).
- **Streaks and pauses**: runs of days played and of days not, each
  with its longest and its usual (the median). A streak or pause cut
  by the edge of the span counts as far as the span shows it.
- **The days**: for every day of the span, the time played, and the
  two averages — over the 7 and over the 28 days ending with it. The
  averages reach back before the span for what they need, so the
  lines do not begin with a dip.
- **The usual week**: 7 × 24 cells from the turn-over hour. A cell
  counts the days of that weekday on which any play fell in that
  hour, beside how many such weekdays the span holds.
- **Kinds of day**: per kind in the week as set now ("work day",
  "free day" — Monday to Friday and the weekend where nothing is
  set): days, days played, time.
- **The game's own**: time with the game running, runs that ended
  without a goodbye, and the time in the universe per channel.
- **Patches**: for the picker, each version with the day of its first
  run on LIVE; its lifetime ends where the next begins.

"The usual" is the median, not the mean: one marathon does not move
it.

## The screen

A third tab, **Statistics**. At its head, the span: This week, This
month, Three months, Everything, and — where the logs name versions
— a patch. Then, top to bottom:

1. The numbers: time in the universe, days played of days, per day
   played, sittings (longest, usual), streaks and pauses.
2. **The trend**: the bars of the days with the two lines over them,
   and the sentence under it.
3. **The year of days**: a square a day, weeks side by side. Shown
   for spans of three months and more.
4. **The usual week**: the grid of hours, shaded.
5. Kinds of day, side by side.
6. **The game's own**: the menus and the loading as a share of the
   time the game ran; crashes; the channels as one split bar.

The pictures are drawn as the app's other charts are: plain elements
and SVG, no charting library. One colour, in steps of strength, for
both heatmaps; the trend's two lines in the gold and a light tone so
they part from the bars.

The sums are asked for when the tab is opened and when the span
changes, and again when the history changes while it is open. They
are not kept: 400 runs sum in well under a millisecond.

## Order of work

1. The facts: channel and version in the reader, the re-read.
2. The sums, with their tests.
3. The screen: the numbers and the span first, then each picture.
4. Patches in the picker.
5. The manual page, the changelog.
