---
layout: default
title: Where things are kept
lede: Three plain files in one folder on your machine. Nothing is kept anywhere else.
---

Everything of yours is in

```
%APPDATA%\io.github.mightyowl4.eightbells\
```

(paste that into Explorer's address bar). The Setup screen shows the
full paths at its foot.

| File | What it holds |
|---|---|
| `limits.json` | Your limits, and every earlier set of them with the day it was made. This is the history that [a change of limits](../concepts/changes.html) relies on. |
| `settings.json` | The volume and the sounds of your own. |
| `runs.json` | The playtime already read from the game's logs — times only. It keeps your past known when the game clears its logs away, as it does when reinstalled. |
| `eight-bells.log` | Faults, if there were any. |

They are plain text: yours to read, to copy as a backup, to carry to
another machine.

## Editing them by hand

You can; the app reads `limits.json` and `settings.json` again when
they change. Two cautions:

- A file the app cannot make sense of is not used, and the status bar
  says so; your limits stay as they last were.
- Removing or changing an earlier entry in `limits.json` rewrites how
  the past is judged.

## The game's own files

Eight Bells reads the game's `Game.log` and the `logbackups` folder of
each channel it finds (LIVE, PTU and the rest). It only reads them.
Where channel folders are copies of each other, a session is counted
once.

## Removing everything

The uninstaller's **Delete the application data** removes the folder
above. Without it, the folder stays, and a later install picks up
where you left off.
