# 1481: Events and panels are lines of a mod, and what comes of them is its script's

Date: 2027-01-01. Status: accepted.

## Context

A script could only be called each second, and talk in lines that pass. Anything that begins and
ends, or asks something, had to be built from that by every mod anew.

## Decision

- When an event begins, for how long and for whom is said in lines, `event NAME`. The server keeps
  the time and calls `event_began` and `event_ended` for each player who is part of it. A script can
  begin and end one too.
- A `panel NAME` is lines too: a title, two texts and eight buttons. The script shows it and puts
  other words on it, and is called with what was chosen.
- Panels go through the page that shops and desks use, and the line that stays in sight through the
  place of a mission's task. No new message is needed, and both work with every way of playing.
- The title of the mod is always over its panel, so that none can pass for the game.
- A panel opens only when nothing else is open, hands are free and nobody drives.
- Mods tell each other things with `raise` and `heard`. They cannot call each other.
- What the world does by itself is told with `happened`, by a fixed list of words.

## Consequences

- A panel has no pictures and no field to type in.
- The chances of events come from the seed of the world, so a recording has the same ones.
- An event needs no permission, for by itself it does nothing but tell of itself.
