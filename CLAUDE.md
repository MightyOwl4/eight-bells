# Eight Bells — playtime keeper for Star Citizen

The name is decided (owner, 2026-12-15). Native speakers asked in
the owner's org read nothing into it, or "eight o'clock"; the
sailors' memorial sense did not come up. So the name does not
explain itself: wherever it is introduced, say what eight bells is
(the stroke that ends a watch).

A light standalone app, and an engine other tools embed, that holds a
player to playtime limits they set themselves. A spin-off of SC Bosun
(a separate project); Bosun depends on
this project, never the other way round: nothing here may assume
Bosun, an account or a server.

Commands, at the repo root: `make test`, `make lint`, `make fmt`
(each is `docker compose run --rm dev …`). After changing what the
engine answers: `docker compose run --rm -e UPDATE_VECTORS=1 dev
cargo test`, then read the diff in `vectors/` before keeping it.

Layout:

- `engine/` — Rust crate: limits + play spans + now → verdicts and
  the next bell. JSON in, JSON out.
- `bindings/python/`, `bindings/wasm/` — the engine as a Python
  extension (PyO3, abi3 wheel) and as WebAssembly (npm package):
  `judge(json) -> json` and nothing more. No rule is ever written in
  a binding. `make bindings` builds both and runs the vectors
  through them.
- `app/` — the standalone app: Tauri shell, React front.
- `docs/` — the site, a Jekyll site that GitHub Pages serves from
  `main`: https://mightyowl4.github.io/eight-bells/. A push that
  changes it must not say `[skip ci]`, or Pages does not build it.
- `specs/` — one folder per feature.

## How we develop (spec-driven, loose)

The speckit *pattern* — specify → clarify → plan → tasks → implement
— without its tooling:

- Each feature gets `specs/NNN-short-name/`, `NNN` sequential, never
  reused. Inside, in order: `spec.md` (what & why, no tech),
  `plan.md` (how), `tasks.md` (dependency-ordered), then the code.
- Clarifying questions are asked before planning; answers are folded
  back into `spec.md`.
- The templates in `.specify/templates/` are starting shapes. Do not
  run speckit scripts or `/speckit-*` skills unless asked.
- The ubiquitous language wins. Playtime = time in the universe; a
  **cap** is a budget (over it = **stretched**, yellow); a
  **commitment** is a slot kept for something else, with an optional
  **allowance** (past it = **broken**, red); **bedtime** is a
  commitment with a warning ahead; a **bell** is one reminder.
- No forced branching, never auto-create branches. Commit only when
  asked.

## Command execution rules

- Host commands go through git-bash for anything git/grep-like.
- Never install or run third-party dependencies on the host: cargo,
  npm and Python tooling run in Docker with the repo mounted.
  Exception that needs an OK each time: running the Tauri app itself
  (it needs the host's WebView2 and screen). Release builds come from
  CI.

## Hard constraints (EULA / anti-cheat posture)

Never: read game memory, inject or hook into the game process, modify
game files, automate game input, or close the game. The app reads the
game's log files and shows its own windows; that is all.

No tracking, no analytics, no monetisation. The standalone app makes
no network requests except a check for its own updates, if that is
ever added and then only with a switch.

## Borrowed material

Anything not made for this project (a sound, an image, a font, a
longer piece of code) gets a line in `CREDITS.md` with its author,
source and licence, in the same commit — also when the licence asks
for no credit. Trace a file to its original before taking it in: a
stock site's copy can carry narrower terms than the original. Only
material that may be redistributed as a file (CC0, CC BY, MIT and the
like) goes in the repo; a stock-site licence that forbids passing the
file on does not qualify.

## Releases

Only when the owner asks for one. The version stands in
`app/src-tauri/tauri.conf.json` (and the five `Cargo.toml`s and
`app/package.json` beside it); `CHANGELOG.md` gets a `## <version> —
<date>` part written for people who use the app. Once CI is green on
`main`, the tag `v<version>` on that commit makes the release
(`.github/workflows/release.yml`).
