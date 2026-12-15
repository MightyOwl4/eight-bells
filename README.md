# Eight Bells

On a ship, eight bells ends the watch: you are relieved, go below.

Eight Bells is a playtime keeper for Star Citizen. You set your own
limits while calm — a daily or weekly cap, slots of the week kept for
something else, a bedtime — and it rings when one is near, reached or
broken. It only ever reminds: it never closes the game, blocks input
or touches the game's files.

It reads the game's own log files on your machine. No account, nothing
sent anywhere.

Status: specification. Nothing to install yet. See
`specs/001-eight-bells/spec.md`.

## What is in here

- the **engine** that judges playtime against limits (Rust; also
  built as a Python extension and as WebAssembly, for other tools to
  use),
- the **standalone app** (Tauri + React).

[SC Bosun](https://sc-bosun.space) carries the same engine for its own
users.

## Licence

MIT. Not affiliated with Cloud Imperium Games.

## Credits

Borrowed material and the people it came from: [CREDITS.md](CREDITS.md).
