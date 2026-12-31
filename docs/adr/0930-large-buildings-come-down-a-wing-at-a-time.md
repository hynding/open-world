# 0930: Large buildings come down a wing at a time

Date: 2026-12-30. Status: accepted. Changes what 0550 says of large buildings.

## Context

A building of more than 10 m or 700 m2 lost only the ground floor bay behind its lost walls
(ADR 0550). However much of it was gone, the rest stood, so a tower could stand on nothing. A
large building in the world comes down in part first: the corner that lost its columns goes and
what is beside it stays, until too little is left.

## Decision

- A large building stands on a grid of two to eight wings, each at least 12 m long and wide
  and each on its own share, three or more, of the 32 wall sections (`ow_built::wings_of`).
  The grid follows the longest wall. A building too narrow for two wings that each have their
  own walls has none, and falls whole by the same rule.
- A wing gives way when it has lost 60% of its sections, and sooner, by 12% of them, for each
  wing beside it that is down. When 60% of the wings are down the rest follow, one after
  another. A wing holds for 1.8 s first and is heard to creak, so that people can run.
- A wing is down exactly when all its sections are lost. Its fall takes the last of them, and
  nothing else may: a blow that would is held back until the wing's time has come. The last
  wing makes the building a heap, as a small one's fall does.
- So no record says which wing is down. Whoever has the building and its lost sections works
  out the same heap, the same torn sides of the wings beside it, with the ends of the floors
  and the rooms open, and the same solid shape.
- The heap of a high building is higher, up to 14 m, and is strewn wider.
- The torn sides show the rooms behind them, 3.2 m deep, which can be climbed into from the
  heap.
- Damaged buildings of a save are looked at once when their tiles are here, so what was about to
  fall when the game was saved falls then. This goes for small buildings too.
- A strong earthquake brings a wing of a large building down at 1.5 times the ground speed at
  which half the small timber ones fall.
- Shops and halls in or by a wing that is down are shut. Whoever is under it is thrown clear,
  cars there are damaged and people run, as when a small building falls.
- All of it is in the `structure` rules. `structure.frames_fall` 0 has large buildings stand.

## Consequences

- No message, save or tile version changes. An older client shows a wing that is down as a
  row of holes with the building standing over them.
- A falling tower does not strike the building beside it, and what burns does not fall.
- `check_large_collapse` holds an engine to this, on a building of six wings.
