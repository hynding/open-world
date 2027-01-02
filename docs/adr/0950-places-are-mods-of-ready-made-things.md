# 0950: Places are mods made of ready things

Date: 2026-12-31. Status: accepted. Goes on from 0480.

## Context

A mod could put models at places, but each model had to be written piece by piece, and
nobody could stand there. A place that players build in the game should be kept and passed on
in the format there is.

## Decision

- A place is a mod that holds only `model`, `place`, `person` and `says` lines. It can be
  used wherever a mod can.
- `ow-mods` has a kit of 71 models in eight groups, written as mods are, in `kit.things`. A
  `place` line may name one of them, and a mod's own model of the same name goes first.
- A `place` line may end with `sized TIMES` and `coloured RED GREEN BLUE`, which takes the
  place of the first colour of the model.
- `person NAME LATITUDE LONGITUDE FACING` puts somebody there who stands, sits, dances or
  plays, with looks that follow from a number. `says NAME WORDS` gives them up to four lines.
  They are not townspeople: they stay, and need nothing.
- `Layout` in `ow-mods` is such a mod as it is worked on: what is put down, steps back and
  forth, and its text again. It knows the limits, so that no editor makes a mod that is
  refused.
- A mod may have 200 places, not 64, as a fence or a hedge takes many.

## Consequences

- The interface version of mods stays 1. A mod written before reads as it did; one with the
  new lines is refused, with the line, by a game from before.
- A word of the kit can never be taken out again, or change its size by much: places name it.
