---
layout: default
title: Building and the way of working
lede: Everything builds in Docker. A feature starts as a spec, and a rule starts as a worked case.
---

The source is at [{{ site.repo | remove: "https://" }}]({{ site.repo }}),
under the MIT licence.

## Building

You need Docker and nothing else: no Rust, Node or Python on your own
machine.

```sh
make front      # the app's front, built once
make lint       # rustfmt and clippy
make test       # the engine's vectors, the log reader, the app's own tests
make bindings   # the Python wheel and the npm package, run against the vectors
```

The Windows app itself is built by CI: every push to `main` leaves an
installer among the run's artifacts.

## What is where

| Folder | What it is |
|---|---|
| `engine/` | Judges playtime against limits. It reads no file and knows no game: facts in, verdicts out. |
| `vectors/` | The engine's rules as worked cases: what goes in, what must come out. |
| `sources/sclog/` | Reads Star Citizen's logs into sessions and stays in the universe. |
| `app/` | The standalone app: a Tauri shell, a React front. |
| `bindings/` | The engine as a Python extension and as WebAssembly. |
| `specs/` | What each feature is to do and why, before how. |
| `docs/` | This site. `docker compose up` in it previews at `localhost:4000`. |

## Spec first

Each feature has a folder in `specs/`: `spec.md` says what and why
without any technology, `plan.md` how, `tasks.md` in what order. Open
questions are asked before planning and their answers written back
into the spec.

The words of the spec are the words of the code. Playtime, cap,
stretched, commitment, allowance, broken, bell, day kind: each means
one thing everywhere.

## A rule starts as a vector

No rule is written anywhere but in the engine, and each has a file in
`vectors/` that shows it at work. To change how something is judged:

1. write or change the vector — the facts, and the verdict you expect,
   worked out by hand;
2. change the engine until it agrees;
3. `UPDATE_VECTORS=1 cargo test` rewrites the expected output of all
   vectors — read that diff before keeping it.

The bindings run the same files, so a rule cannot come out differently
in Python or in the browser.

## What will not be accepted

Anything that reads the game's memory, hooks into or injects into its
process, changes its files, automates input, or closes the game.
Anything that tracks the player or sends data off the machine.
Borrowed material — a sound, an icon, code — without a licence that
allows passing it on and a line in `CREDITS.md`.
