# 2004: Crows and gulls fly home at dusk

Date: 2027-01-02. Status: accepted.

## Context

Every evening in a coastal town lines of crows and gulls cross the sky to where they sleep. Ours had an empty
one. So many animals would be too much for a server.

## Decision

- `flyers_near` gives the birds in the air round a place from the place, the clock and the hour: crows inland
  in loose lines, gulls out to sea. It begins an hour before sunset and ends when it is dark.
- Each client draws them (`earth/flyway.rs`), as whole birds within 90 m and as a body and two wings beyond.

## Consequences

They are one mesh that is made anew each frame, 180 birds at most. They cannot be touched, and take no
notice of anybody. Nothing of this is sent.
