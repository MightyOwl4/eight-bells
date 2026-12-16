---
layout: default
title: Statistics
lede: Your playtime read as a whole — how much, how often, at what hours — with no limit in sight.
---

<a class="shot" href="{{ '/assets/screens/statistics.png' | relative_url }}"><img src="{{ '/assets/screens/statistics.png' | relative_url }}" alt="The Statistics screen"></a>

The Statistics screen is for reading. Nothing on it rings, and
nothing on it is about limits: no cap, no commitment, no verdict. It
is as much use with no limit set at all. How you did against your
limits is the [Playtime screen](playtime.html)'s to say.

## The span

At the top you pick what is added up: the last **30 days**, **3
months**, **6 months**, **everything** there is, or **a patch**.

A patch is the game's version as far as its second number — 4.10 is
every 4.10.x together — and its span is the patch as *you* lived it:
from your first session on it to your first on the next. The app
reads the version from the game's own logs; it asks no one.

## The numbers

- **In the 'verse**: the time in all, and what that makes a week.
- **Days played**, of the days in the span, and the time on a day
  played.
- **Sittings**: how many times you sat down to it, the longest, and
  the usual one.
- **Longest streak** and **longest pause**: days played in a row, and
  days not, each with its usual length.

"Usual" is the middle one of them all, not the average: one marathon
does not move it.

## The trend

A bar for every day, and two lines over them:

- the **last 7 days**, a day: how you play now;
- the **last 28 days**, a day: your usual.

The first above the second: you are playing more than you do. Below
it: you are easing off. The gap says by how much, and the sentence
under the chart says it in words.

Both lines cover whole weeks on purpose. A week has its work days and
its weekend, and an average over five days or ten would rise every
Sunday with nothing changed.

Point at a day for its numbers.

## The days

A square for every day, the weeks side by side, the brighter the more
was played. It always shows the last year, whatever the span: the days
of the span stand out and the rest are dimmed. It shows what the
averages hide — the runs of days, the breaks, the heavy stretch after
a patch.

## The usual week

The week as a grid of hours, from the hour [your day turns
over](../concepts/day.html). Each hour is shaded by how often you
were in the 'verse in it: point at one and it says "Saturdays at
22:00: 9 of 12". An hour played less than one time in eight is only
hinted at — now and then is not a habit.

## Kinds of day

Work days against free days: how many of each you played on, the time
in all, and the time on a day played. The kinds are the ones in your
week in Setup; with nothing set, Monday to Friday and the weekend.

## The game's own

- **With the game running**: how much of it was in the 'verse and how
  much went to menus, loading and the queue.
- **Where you played**: LIVE against the PTU, as one bar. It goes by
  what the game ran as, not by the folder — a PTU folder copied from
  LIVE is still told apart.
- How many times the game was started, and how many of those ended
  without a goodbye: a crash, or a kill.

## How far back it goes

As far back as the logs the game still had when Eight Bells first
read them. From then on nothing is lost: what was read is
[kept](files.html). Sessions read before version 0.3.0 whose logs are
gone have no channel and no patch, and show as "not known".
