# 0750: Offices, clinics, churches and other public buildings are walked into

Status: accepted. Builds on 0159 and 0420.

## Context

Only shops and houses somebody owned had an inside. Every office, church, school and hotel was a
solid block with a picture of a door.

## Decision

- **Ten kinds of hall**: office, bank, clinic, church, library, gallery, gym, hotel, school and hair
  salon. A hall is a `Place` of its tile, as a shop is, whose kind has the top bit set. The low four
  bits say which hall and the three between them how large its room is, in eight steps. The layout
  of tiles is as it was; tiles have to be made again to have halls in them.
- **Everything else is worked out from the tile**: the doorway, up to three storeys with stairs, the
  windows, what stands where, the seats, and an invented name. Server and client reach the same
  result, and nothing is sent. `ow_built::halls` says cheaply where they are, `hall_inside` lays one
  out, and `hall_looks` makes what is drawn of it from near by.
- **Things in halls are models of the shared library** (0620): 16 were added at its end, so that the
  numbers of the others stay. They are solid as blocks.
- **A hall is always open to walk into.** Whoever works there comes only during opening hours.
- **A church goes up to its roof**, with coloured light in its windows.
- Names are invented, never those of the real business or congregation.

## Consequences

- A client from before this draws a hall as the front of a shop.
- Only buildings with room for the smallest size get one, and the pipeline decides which
  (open-world-earth 0550). The room still ends at a wall: a large building is not hollow throughout.
- Laying out a hall with 140 seats takes up to 12 ms, so the server does one at a time, when a
  player first comes near.
- Buildings burning would have to reach what stands inside. That is left until fire is built.
