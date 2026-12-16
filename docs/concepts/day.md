---
layout: default
title: Playtime and the day
lede: What is counted, and which day it is counted to.
---

## Playtime is time in the universe

Playtime runs from each time you enter the universe to the time you
leave it — or to the end of the game's run, if it closed or crashed
while you were there. The launcher, the menu and the loading screens
count for nothing.

That is what a [cap](caps.html) is spent by. A commitment is a little
different: its allowance is spent by playtime too, but once it is
broken it rings as long as the game runs at all.

## A day is your day

A day in Eight Bells is the player's day, not the calendar's. It turns
over at one hour, and that hour is, in order:

1. the hour you set yourself (`day_turns_at` in `limits.json` — there
   is no field for it in Setup yet);
2. failing that, the hour your bedtime ends — the earliest, where
   nights differ;
3. failing that, 06:00.

So with a bedtime that ends at 07:30, Tuesday runs from 07:30 on
Tuesday to 07:30 on Wednesday. That one hour rules everything: what
is counted, what is judged, and how the week is drawn.

## A session belongs to the day it began in

A run of the game is counted to the day it was started in. A late
night counts against the evening it began — and so does a session
started at one in the morning, before the day has turned over.

The same holds for limits: "work days, bed at 01:30" is the night that
follows a work day, though the clock already says the next date.

## The week

A week runs Monday to Sunday, of your days: Sunday's late night is
still last week's.
