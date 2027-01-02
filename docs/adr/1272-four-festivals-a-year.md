# 1272: Four festivals a year

Date: 2026-12-31. Status: accepted.

## Context

The feature list asks for festivals (EVT-09). Markets, concerts, holidays and a parade were there.

## Decision

- **A festival is held from Friday to Sunday in each season:** lanterns in February, blossom in
  April, the seaside in August and the harvest in September, from 11 in the morning until 10 at
  night. The names are made up.
- **It uses what is there.** The streets without cars that have markets on other days get their
  stalls and the stage of their concert at the same time, and more people are out. No stall stands
  where the band plays or its crowd does. A parade or a march goes first.
- **The street is decked:** garlands of lanterns and flags hang over the footpath on poles between
  the stalls, with a gate at either end that has the festival's name on it. They are two new
  figures, `Garland` and `FestivalGate`, whose colour says which festival it is. Play messages are
  version 110.
- **Lanterns shine at night.** That is worked out by each client, as holiday lights are.
- People speak of a festival in the days before it and while it is on, and the phone tells of it.
- The rules are `festival`, with `festival.every_day` to try each one.

## Left out

Games, food or clothes that only a festival has, fireworks at its end, and festivals in streets
that cars use.
