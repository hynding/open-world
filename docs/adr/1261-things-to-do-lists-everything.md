# 1261: "Things to do" lists everything there is

Date: 2026-12-31. Status: accepted.

## Context

The list held six outings, those nearest. Trams, tide pools and flats that let you in were on it
for nobody, and a player could not learn from the game that they exist.

## Decision

- **The list has pages.** The first keeps five outings: the four nearest and one that is farther
  away. "More things to do" turns to eight more at a time, and 0 goes back a page.
- **A prompt says what the key does now.** In a tram that stands with open doors it says "Press E to
  get off here", and between stops which stop you get off at.
- **The nearest of a kind.** Outings with the same name are listed once, the nearest of them.
- **A stall keeps telling how to throw.** Only games against the clock leave it out once known.
- **One way up is offered at a time.** At a door with a hall behind it the lift outside is not
  offered while the building is open, as the lift inside goes on to the roof.

## Consequences

- An adapter may name as many outings as it likes, in any order.
- A new feature that a player has to travel to should be added to the outings.
