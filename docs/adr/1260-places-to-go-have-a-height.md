# 1260: Places to go have a height, and ways know what is over them

Date: 2026-12-31. Status: accepted.

## Context

"Things to do" sent new players to the games on the pier. The way shown ended on the sand under the
deck, and the game said that they had arrived. Ways were worked out on the flat: two streets that
pass over and under one another were joined, and a goal on a deck was whatever lay below it.

## Decision

- **A goal may say how high it is.** `RouteGraph::route_at` takes a height with each end, and the
  nearest way is looked for in height too: a metre up counts as much as 20 m along.
- **Ends of ways join only when they are within 2.5 m of height**, so nobody is led from a street
  under a bridge onto the bridge.
- **A place is reached only on its own level**, within 2.5 m up or down.
- **Of a deck, the slab is met by the view**, from above and from below. The camera of somebody who
  walks under a pier stays under it.

## Consequences

- Goals without a height (a tap on the map) work as before.
- The map tiles must have a way up for a goal on a deck to be reached: see earth ADR 1060.
- No message, save or recording changes.

## Considered

Moving the goals to the foot of the pier: shorter, but the next goal on a deck would go wrong again.
