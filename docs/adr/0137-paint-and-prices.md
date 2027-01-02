# 0137: Cars can be painted and prices move

Date: 2026-12-25. Status: accepted.

## Context

A car could not be changed, and shops had the same prices and as good as endless
shelves. How a car is drawn follows from the colour it was made in.

## Decision

- Paint is an item with a colour in the catalogue, sold where fuel and
  hardware are. Using it by a car paints the car.
- A car keeps the colour it was made in beside the colour it has now, in saves
  and between servers, so a painted car stays the kind it was.
- Every pack a shop sells makes the next one dearer and every one it buys makes
  it cheaper, by a share and up to a limit. Time brings the price back and
  fills the shelves. All of it is `economy` rules, and 0 switches it off.

## Consequences

- A shop's prices are not in saves: they are the usual ones again on the next
  day of play.
- With the buy-back share as it is, nobody earns by buying and selling back.
- A painted car that has not moved is not marked on the small map after a save
  is loaded, as the map knows the player's car by its first colour.
