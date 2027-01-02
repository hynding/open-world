# 0266: Piers have boards and an open railing

Date: 2026-12-27. Status: accepted.

## Context

The deck of Santa Monica Pier was one flat brown, and its railing a closed fence of boards that
hid the sea from whoever stood on it.

## Decision

- `Slabs` of the render port gets `boards_m`. Where the first texture coordinate is at least twice
  that of slabs, the surface is laid of boards so wide. Renderers draw them near the camera as they
  draw slabs, with more difference in tone; one that draws no grain leaves them out.
- The streets' mesh of a tile has the top of every deck in the colour of a pier once more, with
  those coordinates running along its longest side. It lies 12 mm over the deck and is not solid.
- A fence no higher than 1.25 m is drawn as a railing: posts, three rails and a board on top. It
  keeps its numbers, its strength and its solid panels.

## Consequences

- Low garden fences are open as well.
- Platforms of trams are decks of another colour and stay concrete.
