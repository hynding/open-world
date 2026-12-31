# 1040: A piece of a model can be a model of the library

Date: 2026-12-31. Status: accepted. Goes on from 0950 and 0970.

## Context

The place editor puts down models made of simple solids. The library, `ow-props`, holds 298
models of things made in code, and none of them could be put into a place.

## Decision

- `PieceShape` gets `Prop`: a piece may be a model of the library, in its own size and with a
  colour of its own. What works for pieces then works for it: placing, sizing, colouring,
  running into it, breaking it, the ghost at the hand, one mesh for all that are alike.
- A mod says `prop WORD X Y Z RED GREEN BLUE` in a model, with its foot at the place given.
  `turn`, `tilt`, `lean` and `lit` may follow, as with `piece`. Every word of the library works.
- `lit` lights only what glows: a shade, a glass or a flame (`Prop::shines`), warm, at night.
  The four such lamps nearest the eye have a real light, from the middle of what glows
  (`Piece::lamp`), and a broken one is dark.
- To physics it is its box, which is mostly air (`LIBRARY_FILLS`). It stands free: a slow car
  knocks it over (`LIBRARY_GIVES`), whatever its size, and it stays whole and lies about. Rugs
  are walked over. None hides the player from the camera.
- What is held stands on what it is aimed at, by the faces of the model and not its box, so a
  cup stands on a table and not in the air above the back of a chair. Things under half a metre
  keep to a grid of a tenth of a metre.
- Far off it is drawn as a box, and farther off not at all, both by its size.
- Play messages get a new version, 106, as both sides must know the words.

## Consequences

- The interface version of mods stays 1. A mod with a `prop` line is refused, with the line, by a
  game from before.
- A word of the library can never be taken away, as mods name it.
- What stands on a table stays in the air when the table breaks.
- What is knocked over does not knock over what stands behind it, so a car that pushes one
  thing against another stops there.
