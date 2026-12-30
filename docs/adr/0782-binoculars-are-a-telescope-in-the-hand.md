# 0782: Binoculars are a telescope in the hand

Status: accepted
Date: 2026-12-30

## Context

The telescopes at the bluffs are looked through for a coin. The feature list has binoculars among
the tools (INT-04).

## Decision

- Raised binoculars set the same flag in a player's status as a telescope, so the client narrows
  the view and draws the round edge without anything new in a message.
- They are lowered by the strike control, a step, a jump, a fall or putting them away.

## Consequences

- They magnify as much as a telescope does.
- Other players do not see somebody hold them to their eyes.
