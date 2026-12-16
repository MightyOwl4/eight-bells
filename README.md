# Eight Bells

A playtime log for Star Citizen, and a bell for when you want one.
The manual and the ideas behind it: <https://mightyowl4.github.io/eight-bells/>

Deep in the 'verse it is easy to lose track. Eight Bells is a quiet
companion for that. It does three things, and you decide how far it
goes:

- **It shows you your playtime.** It reads the logs the game already
  keeps and adds them up, day by day and week by week, as far back as
  the logs go. Install it and your history is there.
- **It keeps you aware.** With no limits set at all, it still tells
  you where you stand, and when in the day you tend to play.
- **It helps you keep to your own limits, if you set any.** A cap for
  the day or the week, hours kept for something else, a bedtime. You
  set them yourself, while calm, and it rings when one is near,
  reached or broken. What you do not set is never judged and never rings.

It only ever reminds: it never closes the game, never draws over it,
never touches its files. No account, nothing sent anywhere.

On a ship, eight bells ends the watch: you are relieved, go below.
Or bed-log.

![The Playtime screen](docs/assets/screens/playtime.png)

## Install

Windows 10 or 11. Take the installer from the
[latest release](https://github.com/MightyOwl4/eight-bells/releases/latest)
and run it. It installs for you alone and needs no administrator.

The installer is not signed, so Windows will say it "protected your
PC": choose **More info**, then **Run anyway**. If you would rather
not, the source is here to read and build.

Start Eight Bells from the Start menu. It keeps a small icon by the
clock; closing its window leaves it there, keeping watch. To have it
start with Windows, in the tray, tick the box at the foot of Setup
(from 0.2.0; before that, start it before you play).

## Use

- **Setup**: say which days are work days and which free, give each
  kind a cap and a bedtime, the week a cap, and add the slots you
  keep for something else. Everything is optional.
- **Playtime**: four weeks of bars — how much you played against the
  cap — with a mark above each day for every commitment kept or
  broken, and the week you click drawn hour by hour.
- **The tray icon**: what is left today, silence for 15 or 30
  minutes, and a bell to try.

Bedtime is for the night before a day of its kind: Friday's night
takes the free day's bedtime, Sunday's the work day's. A day is your
day, not the calendar's — it turns over where bedtime ends.

Your limits and settings are two plain files in
`%APPDATA%\io.github.mightyowl4.eightbells\`; beside them
`runs.json` keeps the playtime already read from the game's logs, so
your past stays known when the game clears its logs away. Uninstalling
leaves the folder, unless you tick "Delete the application data" in
the uninstaller.

Good to know:

- A bell is a sound and a Windows notification. Windows hides
  notifications while a game is full screen (its own "do not
  disturb"); the sound still rings.
- Playtime is time in the universe. The menus and the loading do not
  count against a cap, but a commitment or bedtime rings as long as
  the game runs at all.
- It reads the logs the game keeps in its `logbackups` folders, so
  it knows your past from the first start.

## What is in here

- `engine/` — judges playtime against limits. Rust; it knows no game
  and keeps nothing: facts in, verdicts out, the same for every
  caller. `vectors/` holds its rules as worked cases.
- `sources/sclog/` — reads Star Citizen's logs into runs and stays.
- `app/` — the standalone app (Tauri + React).
- `specs/` — what it is to do and why, before how.

- `bindings/` — the engine for other tools: a Python wheel and an
  npm package (WebAssembly), each one function, `judge`, JSON in and
  JSON out. [SC Bosun](https://sc-bosun.space) is to carry the engine
  for its own users through them.

Building needs only Docker: `make front`, `make lint`, `make test`,
`make bindings`.
The Windows app itself is built by CI. See `CLAUDE.md` for the rules
of the house.

## Licence

MIT. Not affiliated with Cloud Imperium Games.

## Credits

Borrowed material and the people it came from: [CREDITS.md](CREDITS.md).
