# 0713: Lifeguards stand at their posts by day

Date: 2026-12-30. Status: accepted. Follows 0193.

## Context

A lifeguard came running along an empty beach from wherever there was room. The
towers on the sand had nobody at them.

## Decision

- **A lifeguard stands before each tower by day**, facing the sea, while a player is
  within 350 m of it.
- **The one of the nearest post goes when a swimmer calls**, if it is within
  `rescue.post_within_m` (260 m), and jogs back afterwards. Their post is empty for
  so long. Where no post is near, one comes along the beach as before.

## Consequences

- A world gives its posts in `PlayConfig::lifeguard_posts`.
- A swimmer near a tower is reached sooner than one between two.

## Left out

Lifeguards up on the deck of the tower, their boats and trucks, and flags for how
rough the sea is.
