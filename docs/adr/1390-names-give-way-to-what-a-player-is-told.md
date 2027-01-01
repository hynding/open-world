# 1390: The names of streets and shops give way to what a player is told

Date: 2027-01-01. Status: accepted.

## Context

Names of streets, places and shops are written where they stand in the picture. A player's speed,
money, small map and the buttons of a phone have fixed places at the sides of the same picture. In
a street full of shops, and most of all on a small screen, one was often written over the other
and neither could be read.

## Decision

- **While somebody plays, a name of the town that would touch anything told at the sides is left
  out** for that frame (`clear_of_told` in `earth/pins.rs`). It comes back as soon as it stands free.
- **Names that matter to the player stay:** the pin and the marks they set, their friends and other
  players. They are told apart by their colour.
- **What the player is told never moves** for the sake of a name.

## Consequences

- Near a wall of shops fewer names are shown than before, at the edges of the screen only.
- Each frame compares each name with each text and picture at the sides, a few dozen in all.
- What is told low in the middle, such as prompts, counts too, and so does the view from above,
  where names of countries and seas stood under the words that say how to move the globe.
- A new sort of name that a player must not lose gets a colour of its own, and that colour a place
  in the list of those that stay.
