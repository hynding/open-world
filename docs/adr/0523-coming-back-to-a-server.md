# 0523: The client goes back to a server it lost by itself

Date: 2026-12-29. Status: accepted.

## Context

A server keeps the place of a player who leaves for two minutes. The client did not use it: it
said that the connection had ended and stood still. Some connections never say that they have
died, and a server often hears of it long after the player does. Whoever came back quickly was
let in as a second player beside their own motionless figure.

## Decision

- **`Rejoin` watches the connection for the host**, which gives it a way to make another. It tries
  after 1, 2, 4, 8, 16 and then every 20 seconds, for five minutes.
- **Only a player who was welcomed is brought back.** One who was refused, put out or banned is
  not, and an address that never answered is told of at once.
- **Ten seconds without a word count as a loss.**
- **What was on the screen stays there until the server answers.**
- **A hello from the device of a member who has been silent for a second takes that member's
  place.** The device's number is private to it, so nobody else can. A second player on the same
  device, while the first one plays, is still a player of their own.

## Consequences

- No message changed. A client of an earlier version comes back to its place too, when it is
  started again.
- After the server itself was started again the player joins anew, and is told that their place was
  not kept.
- `check_rejoin` cuts a line, lets one fall silent and puts a player out, on every engine.
