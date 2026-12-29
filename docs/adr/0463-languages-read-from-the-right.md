# 0463: In a language read from the right the screen is a mirror of the usual

Date: 2026-12-29. Status: accepted. Builds on 0224.

## Context

0224 gave the game other languages, all read from the left. Arabic, Hebrew, Persian and Urdu
readers begin at the right, and look there first.

## Decision

- **The finished interface is turned round once, in one place** (`Hud::mirror`). What stood
  at the left edge stands as far from the right one, and so on. No widget knows of it.
- **A language says whether it is read from the right.** Everything else follows from that.
- **On a touch screen the buttons go by the hand and not by the language**, because the thumbs
  do not change sides.
- **The order of letters within a line is the renderer's work.** The core sends a line in the
  order it is read in, and what is drawn first is for the adapter to say.
- **Arabic is the first**: a book as complete as the Spanish one. A test holds every book to
  the others and to every line of the settings.
- Numbers keep the digits 0 to 9, which are also the keys that choose from a list.

## Consequences

- The Arabic was written without a native speaker reading it. One should.
- Things in the world are not mirrored: maps, signs and the compass are as they are.
- A long task is broken into lines, by an estimate of how wide letters are, before the
  screen is turned round.
