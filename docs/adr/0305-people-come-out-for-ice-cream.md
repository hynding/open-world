# 0305: People come out of their houses for an ice cream

Date: 2026-12-29. Status: accepted.

## Context

Ice cream trucks (0300) sold to players only. Streets of houses have few people on them, so a
truck stood there by itself.

## Decision

- A truck that sells is one more thing people on the street stop for, as a stall or a fire is.
  Of those who walk by on the side it sells to, within 30 m, six in ten buy.
- When it begins to sell, somebody comes out of three in ten of the houses within 45 m on that
  side. They come down the path from the front door, buy, and go back in. The houses and doors
  are those that are drawn, so nobody appears in the open.
- At most four stand in line, along the truck from its window to its back. The place before the
  window is left for a player.
- The truck stays while somebody buys or is on the way, up to the 90 s it stands at most.
- A truck comes out only about two seconds after the last roads have arrived, and at the place
  nearest to a player from which it is on its way to them. Before, it was the first place found,
  often streets away, and another one when the map came in another order.
- A truck keeps by the kerb, and goes on past somebody who stands beside it there: drivers
  otherwise stop short of whoever is near their way, which left its window metres from them.
- The numbers are in the `street` rules, all beginning with `ice_cream`.

## Consequences

- `check_ice_cream` also asks that somebody came out of a house and that somebody bought.
- Coming out of a house and going back in is kept apart from what they come for
  (`town/homes.rs`), so that other things can call people out later.
- They walk straight from the path to the truck and do not go round parked cars: only the places in
  line are kept clear of those.
