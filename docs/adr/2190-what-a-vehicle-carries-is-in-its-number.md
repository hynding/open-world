# 2190: What a vehicle carries is in its number, for everybody alike

Date: 2027-01-02. Status: accepted. Replaces one rule of 2070.

## Context

2070 had each client work out a vehicle's load from its number, and leave bare whatever it first saw
within 25 m, so that a car just bought has no kayak on it. Two friends therefore saw different cars:
one who stood by a pickup saw an empty bed, and the other, who came up the road, saw it full of hay.
Whoever left the game beside a loaded car and came back found it bare.

A car also lost or changed its load when it turned from one kind of thing into another: a parked
car that somebody gets into, and a car put down by a tow truck, each become a new thing with a new number.

## Decision

- **Nothing depends on how far away a vehicle was first seen.** A client draws what the number says.
- **The server picks the number.** A car that is put out for a player, bought, fetched or kept from before, is
  given a number that carries nothing. A parked or towed car that becomes one to drive is given a
  number that carries what it carried before.
- A number is looked for before anybody has been told of the vehicle, in at most 20,000 tries, which is
  more than the rarest load needs.

## Consequences

- Everybody sees the same load, whenever they come.
- No message, save or recording changes.
- A car that was loaded when somebody drove off in it is bare once the world is started again: a kept car
  is put out like any other.
