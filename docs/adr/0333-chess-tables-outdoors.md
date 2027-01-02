# 0333: People play chess at tables outdoors, and so may a player

Date: 2026-12-30. Status: accepted.

## Context

The beach south of Santa Monica Pier has a park of chess tables where strangers play each other.
Nothing in the game was a game of thought, and people on the beach had little to do together.

## Decision

- `ow-games` has the whole of chess, checked against the known numbers of moves of positions that
  hold castling, taking in passing and promotion. A pawn that a player moves to the last row
  becomes a queen. A draw is by stalemate, repetition, fifty moves or too few pieces.
- Whoever is played against looks one to three moves ahead over a bounded number of positions, and
  judges each a little wrong by an amount of their own. So some are easy to beat, and one move
  costs at most a few milliseconds on the server. The rules are under `chess`.
- A map says where tables stand, as it says where telescopes do. They are set up near players. By
  day, when it is dry, two people of the town play at some and one waits at others.
- A player sits down with the use control, or with another player on the other stool, and picks a
  move with four choices: column and row of the piece, then of where it goes. The number keys do
  this on every device, so there is no new control. The panel shows the board in letters for those
  who cannot see the pieces well.
- The pieces of a table are one entity whose appearance holds the 64 squares, two in a byte. One
  entity for each piece would be 320 for a park of ten tables.

## Consequences

- Play messages change with version 77.
- A game is not saved: the pieces stand at their start when a session is taken up again.
- Getting up ends the game, and nobody has lost it.
