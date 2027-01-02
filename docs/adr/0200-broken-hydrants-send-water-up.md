# 0200: Broken hydrants send water up

Date: 2026-12-26. Status: accepted.

## Context

Hydrants stand along the streets and cars knock them off like any other street thing.
Nothing came out of the pipe. The catalogue asks for hydrants as water that does things
(TER-15), and for water mains among what can fail (STR-10).

## Decision

- A hydrant that is knocked off becomes a jet, which the server keeps for
  `hydrant.runs_s` seconds. It is one figure in the snapshot (`StandIn::BrokenHydrant`,
  play messages 43), whose height is that of the water. Clients draw the drops
  themselves, as they do those of fire hoses.
- Players who walk into it are thrown off their feet and hardly hurt. Loose pieces of up
  to about 90 kg that lie over it go up. Trees that burn beside it go out.
- The rules are `hydrant.*`. The water does not wet the ground or slow cars.

## Consequences

- A jet is not saved: in a game that is carried on the hydrant is gone and the pipe dry.
- Townspeople do not walk round it yet.
