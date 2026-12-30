# 0551: Street things and walls come apart by hand

Date: 2026-12-30. Status: accepted.

## Context

A bench or a bin that was run over fell as one plain box. Hands could cut a fence and nothing
else, and nobody could make the holes that ADR 0550 lets bring a building down.

## Decision

- `FittingKind::parts` gives the pieces that a street fitting is made of. What is knocked down
  comes apart into them, as loose bodies.
- A wrench takes a bench, a bin or a sign off its bolts, and puts it together again when used
  at the same place.
- A sledgehammer breaks the wall section that its holder faces, up to 1.9 m away, one blow in
  three seconds. The rest is the work of ADR 0550. A house that a player owns holds.
- Breaking a wall draws the attention of the law, as much as pushing somebody does.

## Consequences

- The pieces are debris and are cleared away with it. Putting the thing together does not need
  them to be there, because nothing remembers which pieces were whose.
- Pieces are boxes of the right size and colour, not the finished shape.
- No message, save or tile version changes. The two tools are items of the catalogue.
- `check_apart` holds an engine to this.
