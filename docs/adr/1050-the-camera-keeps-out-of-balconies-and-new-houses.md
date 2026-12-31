# 1050: The camera keeps out of balconies and of what was just built

Date: 2026-12-31. Status: accepted. Goes on from 0301 and 0952.

## Context

The newest features were played in a browser. In an alley the floor of a balcony lay between the
camera and the player and filled the picture: balconies are drawn and can be stood on, but a look
went through them. In the place editor a house put down near by stood round the camera, and
nothing but the inside of its roof was to be seen.

## Decision

- `ow_built::balconies` gives the boxes of a tile's balconies. They come from the same place as
  their meshes, so none is there that is not drawn, and they are kept with the boxes of the shop
  awnings, which looks and throws already meet.
- What a look begins in is not in its way, so whoever stands on a balcony is seen as before.
- When something is put down round the camera, the camera goes back the way it does not look,
  until it is out of it by 1.2 times its longest side. It stays wherever it goes next, so that a
  room can be furnished from within.
- A line of the display is not ended between a number and its unit.

## Consequences

- A throw planned through a balcony now ends at it, as the thing thrown does.
- Balconies are looked for once for each tile near by, in a step of their own.
- Balconies that were lost with a piece of wall are still in the way of the camera, unless the
  building has come down there.
