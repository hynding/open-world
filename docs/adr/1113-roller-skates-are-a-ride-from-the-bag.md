# 1113: Roller skates are a ride that comes out of the bag

Date: 2026-12-31. Status: accepted.

## Context

The library has a model of roller skates that nobody could wear.

## Decision

- They are a craft of their own (`Craft::Skates`) that rides as the skateboard does, with rules of
  their own under `skates`, and are put on and taken off from the bag.
- They stay with whoever takes them off, and are not left lying as a board is.
- They are sold for $64 where sports things are.

## Consequences

- What works for the skateboard works for them: falls, kerbs, slopes, sound and saves.
- Nobody of the town skates.
