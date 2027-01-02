# 0296: Pigeons on the pavements are drawn by each client

Date: 2026-12-28. Status: accepted.

## Context

The birds there are, gulls, pelicans, crows and hawks, are sent by the server and fly. On a city
pavement the animals people see are pigeons, a dozen at a time, and they are gone from a place the
moment somebody runs at them. Sent, a few flocks would take more of a client's budget than all
the people near it.

## Decision

- Nothing of them is sent, as with insects and lizards. A quarter of the benches, litter bins and
  picnic tables have a flock of 5 to 13 on the side away from the road. Which ones have follows
  from where they stand.
- `ow_wildlife::pigeon` says where each bird is from its number and the clock: it walks from crumb
  to crumb with its head nodding, and pecks. So players side by side see the same birds.
- A flock flies up when something comes at it: a stroller has to walk into it, a runner or a car
  frightens it from some metres off. It circles over the road for 9 to 14 s and comes down again.
  Each client works this out from the figures it is shown, so for a moment two clients may differ.
- A bird on the ground steps aside for whoever stands there.
- They are in at night and in the rain. At most six flocks within 80 m are drawn, in one mesh.

## Consequences

- They cannot be caught, fed or hurt, and no server knows of them.
- They make no sound yet.
