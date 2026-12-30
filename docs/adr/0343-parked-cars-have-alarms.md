# 0343: Some parked cars have an alarm

Date: 2026-12-30. Status: accepted. Amends 0710.

## Context

A car at the kerb could be taken in an empty street without a sound, and one that was
run into stood there as if nothing had been.

## Decision

- **A share of the cars at the kerb have an alarm** (`alarm.share`, 35 %). Which ones
  follows from the car's place, so it is the same each time.
- **It goes off when the car is taken or run into**: the horn sounds every 0.8 s and all
  four signals flash for 20 s.
- **Whoever takes such a car is noticed even where nobody sees it.** Everybody around
  hears it.
- **It uses what there is**: the noise of a horn and the signals a player is told of. No
  message changes.

## Consequences

- Taking a car at night is a gamble.
- Cars a player owns, and those in traffic, have none.

## Left out

Turning one off, telling beforehand which car has one, people who come to look, and
alarms of shops and homes.
