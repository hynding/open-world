# 1464: Places where nobody can be harmed

Date: 2027-01-01. Status: accepted.

## Context

On a server with strangers, whoever arrives may be run over or struck where everybody starts.
Turning harm off everywhere takes much of the game away.

## Decision

- **A safe place is round, and has a middle, a reach of 5 to 5,000 m and a name.** Moderators make
  one where they stand with `/safe METRES NAME`; whoever runs the server types `safe LAT LON METRES
  NAME` or writes it in a file. `session.safe_everywhere=1` makes one of the whole world.
- **Whoever is in one keeps the health and the limbs they came with, whatever befalls them.** What
  they lose in a tick is given back before anybody looks whether they are badly hurt.
- **Nobody strikes, pushes, holds or shoots at anybody from or into one**, and no vehicle in one
  knocks anybody down, townspeople and animals included.
- **Players are told when they come to one and when they leave it.**

## Consequences

- There is one place in the code that keeps players from harm, and a new danger needs none of its
  own. A new way to harm townspeople asks `safety.covers`.
- Things still break there, and townspeople can still be caught by fire or a falling building.
- Nothing is safe unless somebody says so, and a game for one is as it was.
- A recording does not hold the safe places, so one made on a server with some plays back otherwise.
