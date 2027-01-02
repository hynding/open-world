# 2061: Walkers go round large things

Date: 2027-01-02. Status: accepted. Adds to 2060.

## Context

Townspeople follow lines along the pavements and the paths, which know nothing of what stands there. While
things were posts, nobody saw it when somebody brushed one. A bin store that somebody walks through is seen.

## Decision

Somebody who walks looks at the boxes of the large things within 6 m. Where their way goes through one, or
passes within 0.35 m, they leave it on the nearer side, little by little over 3.5 m. Boxes with no room
between them count as one. Where that would take them more than 1.7 m off their way they keep to it, since
that would be into the road or a wall.

## Consequences

- Only things near a player are gone round, because only those are put up.
- Something that closes a whole path is still walked through. The pipeline keeps such things off doors, front
  paths and ramps (earth ADR 1860).
