# 1742: Graves keep clear of whatever stands among them

Date: 2027-01-01. Status: accepted.

## Context

Headstones are laid out in rows over the whole of a cemetery when it is drawn. Tombs, benches and
walls of urns now stand there too, and stones went through them.

## Decision

`Burials` leaves out each stone that is less than 0.7 m from the reach of anything standing in the
tile.

## Consequences

Everybody who holds the tile still comes to the same stones.
