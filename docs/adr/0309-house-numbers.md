# 0309: Houses have numbers that grow along their street

Status: accepted

## Context

Houses looked alike, and there was no way to say which one was meant. The map data has
addresses for some buildings, but a person's real address on a made-up house front would be
both wrong and somebody's own.

## Decision

`ow-built` works a number out for each house from where it is: how far along its street it
stands, from a place off the coast. Three numbers go to four metres. The way they grow is one of
the eight chief points of the compass, chosen for each piece of a street, so that numbers go on
from one piece to the next even where the houses stand at slightly different angles. Numbers are
even on the left of that way and odd on the right.

The number is on a plate over the front door, or on the edge of the porch's roof where there is
one. Two in five of the houses that put bins out at the kerb have a letter box on a post beside
that place, with the same number on both sides. It is drawn in the near look only.

## Consequences

- Tiles and messages stay as they are. Everybody sees the same numbers.
- They are not real addresses, and nothing in the game says that they are.
- On a street that winds a lot, numbers of two pieces may overlap.
- A letter box is not solid, and there is nothing in it yet.
