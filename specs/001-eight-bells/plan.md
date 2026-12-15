# 001 — Eight Bells: plan

Status: draft for review (2026-12-15)

Versions of Tauri, PyO3, wasm-bindgen and the crates named here are
pinned when each part is scaffolded, from their current docs — none
is fixed by this plan.

## Shape

One Cargo workspace, one front-end package.

```
engine/            Rust lib: the judging. No file, no clock, no game.
sources/sclog/     Rust lib: Star Citizen logs → play spans.
bindings/python/   PyO3 extension (abi3 wheel): judge(json) -> json
bindings/wasm/     wasm-bindgen package (npm):  judge(json) -> json
app/src-tauri/     the standalone app's Rust side
app/src/           the standalone app's React front
vectors/           golden cases: input json + expected json
docs/              the project's site (GitHub Pages)
```

The engine is the only place a rule is written. Both bindings and
the app call the same one function. `vectors/` is run by the engine's
tests, by both bindings' tests, and later by Bosun against the
packages it installs.

## The engine

`judge(input) -> output`, plain data in and out.

Input:
- `now`: local date-time with its UTC offset.
- `spans`: play spans, each `{ run_started, from, to | null }` —
  local date-times with offset; `run_started` is the game run a span
  belongs to (it decides the day); `to: null` is "playing now".
- `limits`: the history of limit sets, oldest first, each with the
  day it was made and:
  - `day_turns_at`: the turn-over hour, or none (then the earliest
    bedtime `until`, then 06:00),
  - `day_kinds`: name per day of the week,
  - `daily_caps`: minutes per day kind, or none for a kind,
  - `weekly_cap`: minutes or none,
  - `commitments`: `{ id, name, days: kind | weekdays, from, to,
    allowance_minutes }`, a range may cross midnight,
  - `bedtime`: per day kind `{ at, until, lead_minutes }`, or none
    for a kind.

  "None" is Rust's `Option`: the field is absent or `null` in the
  JSON and `None` in the engine. An empty limit set is valid and
  judges every day `ok`.
- `range`: the days to report on.

Output:
- `days`: per day — minutes played, the cap and its state
  (`within | stretched`), each commitment occurrence with minutes
  played inside it, its state (`kept | broken | pending` — pending:
  not over yet and not broken) and, when broken, the moment the
  allowance ran out (`broken_at`); the day's colour
  (`ok | stretched | broken`), and whether limits changed that day.
- `weeks`: per week — minutes, cap, state.
- `left`: minutes left today, this week, in the commitment now
  running, and until the next commitment.
- `bells`: those due now and the time of the next one, so the
  caller sleeps until then and asks again. A bell is a moment that
  can be worked out again from the same facts, so nothing is kept:
  the caller passes `since`, when it last asked, and what fell after
  it is due. Of a bell that repeats only the latest is given. The
  caller also passes `presence` — `away | launcher | game |
  universe` and when that was started — and asks at once when it
  changes or a span opens or closes.

Bell cadence lives in the engine as constants for the first release:
a cap rings 15 minutes ahead, when reached, then every 30 minutes; a
commitment rings when broken, then every 10; bedtime rings at its
lead, at its time, then every 10. Silence (15 or 30 minutes) is
passed in as `silenced_until`: nothing is due before it, and it is
when to ask next.

The engine holds no state between calls. A day's verdict uses the
limit set in force on that day (the last one made on or before it;
the first set also judges everything earlier). A week is judged by
the set in force at its end, or today for the week still running.

One hour rules the day. A day runs from its turn-over hour to the
next. A run belongs to the day it was started in; a commitment,
bedtime included, to the day its slot begins in — a slot time
before the turn-over hour is after midnight, in that day's night.
Each day's verdict carries when the day begins, for the drawing.
The hour is part of the limits, so changing it is a change of
limits like any other.

Time: everything is local date-times carrying their offset, taken
from the machine by the caller. The engine never looks up a time
zone. A clock change shifts one night's arithmetic by an hour; that
is accepted.

## The Star Citizen source

- Finds the install: the usual folders on every drive, then the RSI
  Launcher's own log for custom library paths; LIVE, PTU and the
  other channels. A path can be set by hand.
- Reads `Game.log` and `logbackups/*.log` for four lines only: log
  started, entered the universe, left it, and the clean quit. A run
  without a quit line ended at its last line.
- Follows the live `Game.log` by polling its size once a second.
- Keeps a cache of the spans of each finished log, keyed by name,
  size and modified time, so a start reads only what is new. The
  cache is a convenience: deleting it loses nothing.
- Tells "the game is being started" from the process list (launcher
  or game client present), polled every few seconds. Reading the
  list of running programs touches nothing of the game. The same
  mechanism is the later "this program is running — count it"
  source.

## The standalone app

Rust side: one worker owns the source and the engine; a tray icon;
the bell scheduler (sleep until `due.next`, ask again on any new
span); sound playback; the limits file; two windows.

- **Main window** (React): two screens, Setup and Info.
- **A bell** is a sound and a standard Windows notification with
  the words (the notification plugin). Windows keeps notifications
  quiet while a game is in front and lists them afterwards; that
  suits us, the sound has already rung.
- **Tray**: the tooltip says what is left today; the menu has Open,
  Silence for 15 min, Silence for 30 min, Quit.
- **Splash**: an ordinary small window, no sound, shown when the
  launcher opens inside a commitment with nothing left. The launcher
  is not a game in front, so the window needs no care about focus.
  Once the game client runs, the commitment's bell is the sound,
  menu included; the engine is told `launcher | game | universe` and
  answers which of the two is due.

Nothing is drawn over the game, so its window mode does not matter.

Files, in the app's data folder:
- `limits.json` — the limit history, as the engine takes it.
- `settings.json` — the game path if set by hand, volume, a sound
  file per bell kind if replaced.
- `cache/` — the span cache.

Setup screen: the week as seven columns, each headed by its day
kind; commitments drawn as blocks in time, bedtime as a line, daily
caps as a number under each column, the weekly cap beside them.
Saving appends a limit set dated today; a second save on the same
day replaces that day's set.

Info screen, the chart: days as bars of minutes, coloured by the
engine's verdict; the cap as a mark across each bar; above each bar
one small mark per commitment occurrence of that day (kept, broken,
pending), nothing when there are none; a vertical line where limits
changed; weeks summed beside. Today shows what is left.

Info screen, the week view (opened from a week of the chart): the
Setup screen's week grid, read-only. The spans are drawn at their
times; commitment and bedtime bands lie behind them; the part of a
span inside a band after its `broken_at` is red. A strip under the
grid gives each day's played against its cap. A column runs from
the day's beginning, as the engine gives it, to the next. The grid is one
component, used by Setup (editable bands, no spans) and by the week
view.

Sounds: one default per bell kind (cap ahead, cap reached,
commitment, bedtime ahead, bedtime), shipped with the app and free to
redistribute; each replaceable by a file of the player's own.

## What the research settled (2026-12-15)

Read from the Tauri 2 docs, the tao and wry sources and their open
issues; nothing here was run.

- **Tray**: the `tray-icon` feature and `TrayIconBuilder`; closing
  the main window is answered with `prevent_close()` and `hide()`;
  the app starts with `"visible": false`.
- **No window over the game.** A reminder window that stays on top
  without taking the focus is where Tauri is weakest today (since
  tao 0.37.1 a re-shown window takes the focus; the fix, tao PR
  1358, is not released). The owner's call, 2026-12-15: the bell is
  the sound, the words go in a standard notification. If an
  on-screen bell is ever wanted, that issue is the first thing to
  re-read.
- **Sound** is played from Rust with `rodio`, not from the webview:
  it needs no window, has no autoplay policy, and a file of the
  player's own is a path handed to it. The output handle is kept
  alive on a thread of its own. Its default decoder (Symphonia) is
  MPL-2.0; fine to depend on, named in the credits.
- **Is the launcher or the game running**: the `sysinfo` crate, the
  process list only, on a slow poll.
- **Plugins taken**: single-instance, autostart, notification,
  dialog (to pick a sound file). Not taken: fs, updater (later).
  Notifications work only from the installed app; a development run
  shows them under PowerShell's name.
- **Building**: a Windows installer can be cross-built from Linux,
  but the docs call it a last resort. Checks, tests and the front
  build run in the Docker image; the installer comes from CI on a
  Windows runner with the official `tauri-action`. WebView2 is not
  bundled; Windows 11 has it.

## The site

`docs/` is a Jekyll site served by GitHub Pages straight from the
branch, built the way the Starfield Toolkit's is: the `github-pages`
gem, no theme, handwritten CSS, one layout and a side navigation,
previewed locally with `docker compose up` in `docs/`.

- **Home**: what it is, a screenshot, the download.
- **Manual**: installing, setting limits, the bells, the info
  screen, sounds of your own, where files are kept.
- **Concepts**: playtime and the day, caps, commitments and bedtime,
  how a change of limits is judged.
- **Contributing**: building in Docker, the spec-first way of
  working, the engine's vectors, embedding the engine (Python,
  WebAssembly).
- **About**: changelog, credits, privacy (nothing leaves the
  machine).

Written alongside the steps below: Concepts with the engine, Manual
with each screen, Contributing with the release pipeline.

## Building and running

- One dev image: Rust toolchain, the wasm target, Node, maturin.
  `docker compose run --rm dev …` for every cargo, npm and maturin
  command. The IDE uses the same image as a dev container.
- The engine, the source and both bindings are built and tested in
  that image on Linux.
- The Tauri app is built for Windows by CI (GitHub Actions, Windows
  runner). Running it locally is the host exception in `CLAUDE.md`.
- Releases, on a tag: the app's installer, the wheel (Windows,
  abi3), the npm package. Bosun installs the last two by version.

## Order of work

1. **Engine** with its vectors — the whole of the rules, no UI.
2. **Star Citizen source**, tested on sanitised log lines.
3. **App, ringing**: worker, scheduler, tray, sounds, notifications,
   the splash, limits read from a hand-written `limits.json`. From
   here it is usable by its author.
4. **Info screen.**
5. **Setup screen.**
6. **Bindings and the release pipeline.** Bosun's 063 starts after
   this.

## Risks

- First Rust for the owner: the engine is pure functions over dates,
  the gentlest place to start; the worker's threads are the harder
  part and stay small.
- Log lines change with game patches. Four lines, each behind a
  test; Bosun reads the same four and will notice first.
- A game left running for days puts all of it on one day. That is
  the rule as chosen; the Info screen will show it plainly.
