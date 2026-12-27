# 0251: Bees come to what is in flower

Date: 2026-12-27. Status: accepted.

## Context

The catalogue lists bees among the insects (LIF-08). ADR 0197 drew butterflies, dragonflies,
moths and lizards on the client alone.

## Decision

- One in four of the low wild plants that are at least three tenths in flower has four honey
  bees. Each keeps to a flower of its own: it sits there for half of every seven seconds and
  flies round it for the rest.
- `PlantKind::nectar` says how much a kind is in flower for them. Berries and dried heads do
  not count.
- They are out in sun and little wind from about 12 degrees Celsius up, and stay in at night
  and in rain. They are drawn as the other small animals are, and nobody is stung.

## Consequences

- The plants of a street are part of its tiles or drawn along houses, and have no bees yet.
