# 0202: Headlights follow from what has moved

Date: 2026-12-26. Status: accepted.

## Context

Cars had painted lamps that were never lit, and streets at night were dark but for the
street lamps. A snapshot says where vehicles are, not whether somebody is in them.

## Decision

- Clients work the lights out themselves. A vehicle that has gone three metres of late
  has its lights on for a minute after, and so has the one the player drives. Parked
  cars stay dark, bumped ones too. Nothing is sent.
- They are on after dark, in a total eclipse and in the rain.
- Tail lights grow brighter, by day too, while a vehicle slows down or waits, as its
  places in the snapshots show.
- All lamps with their glow are one mesh, made anew each frame. The five nearest
  vehicles within 110 m also throw a cone of light, without shadows.

## Consequences

- Light passes through what stands before a car, for these lights cast no shadows.
- There are no turn signals.
