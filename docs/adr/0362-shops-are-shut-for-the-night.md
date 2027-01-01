# 0362. Shops are shut for the night

Date: 2027-01-01. Status: accepted.

## Context

A shop that was closed looked like one that was open. Its doorway stood open
and its keeper behind the counter at three in the morning, and said only that
it was closed. The burglar alarm of such a shop went off with the keeper
looking on.

## Decision

Outside its hours a shop near a player has a shutter in its doorway and nobody
behind its counter. The shutter is a leaf like the door of a garage: it is
drawn, heard and solid in the same way. It is worked out from the hour alone,
so nothing about it is saved or sent besides the leaf itself.

- A shop that players saw open shuts before their eyes. One they come to by
  night is shut already.
- While a player is within eight metres of the counter as it shuts, the keeper
  stays and the shop with them.
- A shutter never comes down on anybody, and goes up for whoever comes to it
  from within: after a break-in, or from a saved game.
- A shop too narrow for a counter keeps its keeper in the doorway, as before.

What says whether a shop is there is no longer whether its keeper is.

## Consequences

A street at night looks shut. Whoever wants in by night has to break a window
or a wall, which the alarm answers. Shops that are always open, such as fuel
stations, have no shutter.
