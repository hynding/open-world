# 0197: Small animals are drawn by each client, and rattlesnakes are played

Date: 2026-12-26. Status: accepted.

## Context

The catalogue asks for reptiles and insects (LIF-08). There are thousands of them
within sight of anyone in the hills, each a few centimetres long. Sending them to
every player would cost more than everything else that is sent.

## Decision

- **Butterflies, monarchs, dragonflies, moths and fence lizards** are drawn by each
  client and never sent. Which plant, town tree or lit street lamp has one follows
  from its number, and where it is follows from the world's clock
  (`ow_wildlife::flight`), so that players side by side see the same ones. Each kind
  has its own weather (`Small::about`), and monarchs are there from October to March.
  A lizard runs from whoever comes within 2.6 m; that is worked out by each client.
- **Rattlesnakes** can hurt somebody, so the server has them (`snakes.*`). One lies
  beside a footpath in some squares of wild land when the air is between 17 and 36
  degrees. It rattles at whoever is within 5 m, bites whoever stays within 1 m for
  1.2 s, and crawls off. A bite takes a quarter of a player's health and never the
  last of it.

## Consequences

- Bees and flies are too small to see and are left out.
- A replay does not hold the small ones, and shows them wherever the clock puts them.
- Play messages stay at version 41, which has not been published before this.
