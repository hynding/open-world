# 0071: What living bodies are made of is a crate of its own

Date: 2026-12-25. Status: accepted.

## Context

People, players and animals fall, are hurt and mend by the same measures.
The parts of a body belong neither to how people behave (`ow-agents`) nor to
how a player moves (`ow-character`) nor to animals (`ow-wildlife`), and none
of those may depend on another.

## Decision

- A new core crate, `ow-bodies`, on the maths and rules crates alone.
- `BodyPlan` lists a body's parts, their share of its weight and the joints
  between them, for a person, a four-legged animal and a bird. It also works
  out how the parts move from lying to standing with every joint held.
- `Injuries` says how sore each of four regions is, and `Bout` times blows.
- Nothing in it can kill. Soreness has an upper bound and always mends.

## Consequences

- The runtime turns a plan into bodies and joints; the crate knows no port.
