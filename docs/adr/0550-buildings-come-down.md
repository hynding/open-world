# 0550: Buildings come down

Date: 2026-12-30. Status: accepted. ADR 0930 changes what it says of large
buildings.

## Context

A wall could be holed by a car or an earthquake, section by section (ADR 0095), and the
building stood over the hole whatever was gone. The plan for assemblies asks that things
which carry weight fall when what held them goes.

## Decision

- Each of the 32 wall sections bears its own share. What a lost section bore passes to the
  nearest three standing on each side. A section with more than its material bears gives way a
  moment later, and so on. This is `ow_destruction::overborne`, plain arithmetic, so every
  server gets the same answer.
- A small building (up to 10 m high over 700 m2) that has lost 45% of its walls falls whole
  into a heap. A higher or larger one has a frame, and loses only the ground floor bay behind
  the lost walls.
- Neither is stored in a new form. A bay follows from the lost sections. A fallen building is
  one whose integrity is destroyed, which the damage book could already say. The client and
  the server work out the same heap from the building's number, so it is solid where it is seen.
- A blast breaks walls by its pressure, and an earthquake brings small buildings down by the
  speed of the ground, masonry sooner than timber. How firm each is differs by its number.
- Whoever stands by a building that falls is thrown clear, and nobody is left inside a heap.
  Cars by it are damaged. People run from it.
- A heap is built again after twenty minutes with nobody within 300 m.
- All of it is in the `structure` rules. `structure.enabled` 0 has every building stand.

## Consequences

- No message, save or tile version changes. An older client shows a building with holes
  where a newer one shows a heap.
- A house whose door a player has opened by buying it never falls, and neither do decks.
- Boards, signs, wall lamps and entrances of what fell go with it.
- Tiles far away, which have fewer details, show a fallen building standing.
- A large building never falls whole, and its upper floors stand over a lost bay.
- `check_collapse` and `check_quake` hold an engine to this.
