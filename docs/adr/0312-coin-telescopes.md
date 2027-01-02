# 0312: Coin telescopes

Status: accepted

## Context

There is now much to see far out at sea: boats, people on boards, ships and whales. From the
pier and the bluff they are a few pixels large. Such places have coin telescopes.

## Decision

A telescope takes a dollar and is open for two and a half minutes. Whoever looks through one
stands behind it and turns it with the view, which turns more slowly than usual. The server
says in one bit of the player's own state that they look through it, and the client draws the
world with a long lens and a dark round edge. The telescope is a figure like any other and turns
for everybody.

Where telescopes stand is part of the world's set-up, as volleyball courts are, and not of the
map, which has none. One that stands on a deck waits until the deck is there.

A player who starts on a deck now waits for the buildings all round them as well. A deck may
reach over from the next tile, and on a busy machine whoever started on the pier fell through
it.

## Consequences

- Play messages are at version 64.
- Rules `economy.telescope_price` and `economy.telescope_open_s` set the price and the time.
- A telescope comes before casting a line where both can be done.
- The detail of far tiles follows the lens, so the view through one loads for a moment.
- The strength of the lens is fixed.
