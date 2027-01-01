# 1522: A race takes a whole morning, and a hall's guests come with the traffic

Status: accepted
Date: 2027-01-01

## Context

A race was a stream of runners without a start. And nothing happened in town on the evenings of the
awards season, which fill its streets with cars every winter.

## Decision

- A race follows from the clock (`ow_agents::RaceMorning`): people gather behind the arch, groups
  set out a quarter of an hour apart, slower ones later, and it ends when the last are back. Those
  who wait, set out, hand out water or look on are put out near players only.
- The awards season follows from the calendar and the clock too (`ow_agents::GalaRules`): weekend
  evenings from January to March, with an hour of arrivals, the show, and an hour of leaving.
- Guests come in dark cars of the traffic, which have places of their own in the lanes near the
  hall, as the cars of the school run have, and stop at its kerb. Everything else before the hall is
  put out by `play/server/gala.rs`.
- Which halls there are is a fact of the place: `PlayConfig::halls`, which replays hold too.

## Consequences

- No format changed, and nothing of it is saved: it follows from the hour.
- A world without halls has no such evenings.
- Nobody is named, and no award or company either.
