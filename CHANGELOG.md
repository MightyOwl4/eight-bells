# Changelog

## 0.3.1 — 2026-12-16

- Setup says which version this is, and "See the latest version"
  opens the releases page in your browser. The app still looks for
  nothing itself: it makes no connection to anything.
- Start with Windows outlives an update. Installing a new version
  took the switch away with the old one; the app now remembers that
  you wished for it and puts it back the first time it is started.

## 0.3.0 — 2026-12-16

The log, read as a whole: Statistics.

- Statistics, a third screen: your playtime read as a whole, with no
  limit in sight. How much and how often, sittings, streaks and
  pauses; the trend as two lines, the last 7 days against your usual
  28; a square for every day; the usual week by the hour; and the
  game's own — menus and loading, crashes, LIVE against the PTU. Over
  the last 30 days, 3 months, 6 months, everything, or the lifetime
  of a patch as you played it.
- When something goes wrong: a crash is now written to
  `eight-bells.log`, as is each start with the app's version; a
  screen that cannot be drawn says so instead of staying empty. In
  Setup, "Copy a report" puts the version and the end of the log on
  the clipboard, and "Open the folder" shows the files. Nothing is
  sent anywhere: a report goes only where you paste it.
- The window opens larger, as large as shows each screen whole, or as
  your screen allows; in a high window the week is drawn taller, with
  a line every two hours.
- The app reads the game's logs once more after this update, for the
  channel and the version of each run.

## 0.2.0 — 2026-12-16

A watch that keeps itself: it starts with Windows, remembers what it
has read, and takes next to nothing beside the game.

- Start with Windows: a switch at the foot of Setup, off until you
  choose it. Started so, the app shows only its tray icon.
- Lighter beside the game: closing the window to the tray now lets
  the window go altogether, and with it the few hundred MB its
  browser held. In the tray the app takes 20 to 35 MB. The window is
  made anew when you open it.
- Your playtime stays known when the game clears its logs away, as
  it does when reinstalled: what was read is kept in `runs.json`
  beside your limits. Starting is quicker for it, too.
- Setup reads more easily: a commitment is always two lines, and
  what belongs together stays on one.
- The line under the name: "Eight bells: you are relieved. Go below,
  or bed-log."
- Fixed: with the app left running, a session dropped off the chart
  once the game was started again, until the app was restarted.
- Fixed: with two commitments that allow no play both on, opening
  the launcher showed no splash at all. One splash now names them
  all.
- A manual, and the ideas behind it:
  https://mightyowl4.github.io/eight-bells/
- For other tools: the engine as a Python wheel (Windows and Linux,
  Python 3.11 and later) and as an npm package (WebAssembly), with
  each release.

Updating: run the new installer over the old one. Your limits and
history stay.

## 0.1.0 — 2026-12-16

The first version: a watch is kept.

- Limits you set yourself, each of them optional: a cap for a work
  day and for a free day, a cap for the week, slots of the week kept
  for something else with or without some play allowed in them, and a
  bedtime with a warning ahead. Bedtime is for the night before a day
  of its kind, and any night of the week may have its own.
- Bells: a ship's bell ahead of a cap, at it, and now and then past
  it; a heavy toll when a commitment is broken, again every ten
  minutes; eight bells at bedtime. Each with a Windows notification.
  Opening the launcher with nothing left shows a small window
  instead, and makes no sound.
- A sound of your own for any bell, and for any one commitment; a
  volume; silence for 15 or 30 minutes from the tray.
- Playtime: four weeks of bars against a scale of hours — the main
  colour within the cap, yellow past it, red past one and a half
  times — with a mark above each day for every commitment kept,
  broken or still to come, and the week you choose drawn hour by
  hour. As far back as the game's logs go.
- It reads the game's own logs, finds the game by itself, and counts
  a run once however many channel folders hold a copy of its log.
- Changing your limits leaves the days before as they were judged.

Not yet: starting with Windows, a signed installer, dragging slots on
the week in Setup, statistics.

Windows hides notifications while a game is full screen; the sound
still rings.
