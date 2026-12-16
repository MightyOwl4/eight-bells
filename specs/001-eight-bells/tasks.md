# 001 — Eight Bells: tasks

Spec and plan accepted by the owner 2026-12-15. In order; a task
starts when the ones above it that it needs are done.

## 0. Ground

- [x] T01 Dev image and compose service (Rust, clippy, rustfmt);
      `make test`, `make lint`, `make fmt`.
- [x] T02 Cargo workspace, `engine` crate, the vectors runner.

## 1. Engine

- [x] T03 Input and output types; times as local date-times with
      offset; "HH:MM" times of day.
- [x] T04 The player's day, the limit set in force on a day, day
      kinds.
- [x] T05 Daily and weekly caps: played, cap, `within | stretched`.
- [x] T06 Commitments and bedtime looking back: occurrences, played
      inside, `kept | broken`; the day's colour; `limits_changed`.
- [x] T07 `left`: of today, of the week, of the commitment now
      running, until the next commitment.
- [x] T08 `due`: the bells due now and the time of the next one;
      `launcher | game | universe`; `silenced_until`.
- [x] T09 Vectors for every rule in the spec, one file per rule;
      input validation and its errors.
- [x] T10 Concepts pages of the site, written from the vectors.

## 2. Star Citizen source

- [x] T11 Find the install (drives, the launcher's log, by hand).
- [x] T12 The four lines → runs and spans; a run without a quit
      line; sanitised fixture lines.
- [x] T13 Follow the live log.
- [x] T13a The runs read are kept (`runs.json`, beside the limits):
      a log is read once, a run outlives its log, and a run whose
      log the game has begun anew is kept at once.
- [x] T13b Runs in UTC → the engine's spans in local time.
- [x] T14 Launcher / game running, from the process list.

## 3. App, ringing

- [x] T15 Scaffold Tauri + React in `app/`; Node added to the dev
      image; CI builds the installer on a Windows runner.
- [x] T16 Worker: source + engine + scheduler.
- [x] T17 Tray: tooltip, Open, Silence 15 / 30, Quit; close hides.
- [x] T18 Sounds (rodio), a default per bell kind — a real
      ship's bell (Sojan on Freesound, CC0), `tools/make_bells.sh`.
- [x] T18a The player's own sound file per bell kind; volume —
      `settings.json`, read again when it changes.
- [x] T19 Notifications.
- [x] T19a The launcher splash as a window; the launcher is open
      while it shows a window (its process stays in the tray).
- [x] T20 `limits.json`, read again when it changes; single instance.
- [x] T20a `settings.json`; faults to `eight-bells.log`.
- [x] T20d Autostart, a switch in Setup (off until chosen); started
      so, it keeps to the tray.
- [x] T20b The app's own icon: a crow's nest, `app/icon.svg` (a first
      drawing; `npm run tauri icon icon.svg` makes the set).
- [x] T20e Seen on Windows (2026-12-16): with the app left running,
      the morning's session stayed on the chart when the game was
      started again at noon.
- [x] T20c Run beside the game (2026-12-16): the bells rang in play.
      The app itself holds about 30 MB and a few seconds of processor
      in a quarter of an hour; the window's WebView2 holds some
      hundreds of MB more for as long as the window exists.
- [x] T20f Let the window go when it is closed to the tray, and make
      it anew when asked for: the watch needs none of it.
      Measured 2026-12-16: 20 MB started by Windows and never
      opened, 35 MB with the window closed again, no browser left
      running; about 375 MB while the window shows.

## 4. Screens

- [x] T21 Info, the chart: day bars coloured by verdict, cap marks,
      the stack of commitment marks, change lines, weeks, what is
      left today.
- [x] T22 The week grid component: bands for commitments and
      bedtime, columns from the day's turn-over hour.
- [x] T22a Setup: the week drawn, day kinds, caps, commitments,
      bedtime, the bells; saving appends a dated limit set.
- T22c Setup by hand on the grid — dropped (2026-12-16): a slot
      moved by a slip of the hand would need a lock to guard it;
      the fields say the same and cannot be nudged.
- [x] T22b Info, the week view on the grid: spans at their times,
      red after `broken_at`, the cap strip.
- [x] T23 Manual pages of the site (the owner's screenshots, 2026-12-16).

## 5. Out of the door

- [x] T24 Python binding (PyO3, abi3 wheel) and its vectors run.
- [x] T25 WebAssembly binding (npm package) and its vectors run.
- [x] T26 Release workflow on a tag: the installer (0.1.0).
- [x] T26a The wheels (Windows, Linux) and the npm package in the
      release; first proven by the next tag.
- [ ] T29 The licences of the libraries the installer carries, as a
      notices file made at build time and installed with the app.
- [x] T27 Site: home, contributing, about.
- [x] T27a Pages switched on (main, `/docs`):
      https://mightyowl4.github.io/eight-bells/
- [x] T28 The repository goes public.
