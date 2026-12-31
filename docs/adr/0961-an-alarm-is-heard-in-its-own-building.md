# 0961: An alarm is heard in its own building

Date: 2026-12-31. Status: accepted.

## Context

The alarm of a building hangs outside over its door. Whoever was inside heard it through the
walls, 27 dB quieter: in a clinic whose fire alarm rang it was lost under the wind, while everyone
walked out.

## Decision

An alarm that hangs within a metre of a wall of the building the player is in is heard from just
inside that wall (`Around::sounds_in`). It is louder near the door than at the back. Alarms of
other buildings are heard through the walls as before.

## Consequences

No message changes, as the client works this out from where the box hangs and the outlines it has.
