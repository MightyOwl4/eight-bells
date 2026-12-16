---
layout: default
title: The engine in your own tool
lede: The judging is one small library with one function. It comes as a Rust crate, a Python wheel and an npm package.
---

The engine is given limits, playtime and the time, and answers with
what is stretched, what is broken, what is left and when the next bell
is due. It reads no file, keeps nothing between calls, and knows no
game: playtime is handed to it as spans of time. Star Citizen's logs
are the first source of such spans, not the only one the design
allows.

## One function

Everywhere it is `judge`: JSON in, JSON out.

**Python** (3.11 and later; a wheel for Windows and one for Linux with
each [release]({{ site.download }})):

```python
import eight_bells

verdicts = eight_bells.judge(facts)   # str -> str; ValueError for facts it cannot use
```

**JavaScript** (browser and Node; `eight-bells-wasm-….tgz` with each
release):

```js
import init, { judge } from "eight-bells-wasm";

await init();                  // once
const verdicts = judge(facts); // string -> string; throws an Error
```

**Rust**: the crate `eight-bells-engine` in `engine/`, with typed
`judge(&Input) -> Result<Output, String>` beside `judge_json`.

## The facts and the verdicts

The files in
[`vectors/`]({{ site.repo }}/tree/main/vectors) are the reference:
each holds an `input` exactly as `judge` takes it and the `expected`
answer. In short, the input is:

| Field | What it is |
|---|---|
| `now` | The time, with its offset. The engine never looks at a clock. |
| `spans` | The playtime: each stay, with the start of the session it was part of. |
| `limits` | Every set of limits, each with the day it was made. |
| `range` | The days to report on. |
| `presence` | What is running now: nothing, the launcher, the game, or the universe. |
| `since`, `silenced_until` | When you last asked — bells due since then are returned — and until when they are silenced. |

and the answer holds a verdict for each day and week in the range,
what is left now, and the bells: those due, and when the next is.

## What a host does

The engine judges; the host does the rest:

- gathers the playtime and says what is running;
- keeps the limits, and appends a set when they change;
- asks again every few seconds, or at the time of the next bell;
- rings.

Keep the rules where they are. A host that works out "is this over
the cap" by itself will one day disagree with the engine; ask it
instead.
