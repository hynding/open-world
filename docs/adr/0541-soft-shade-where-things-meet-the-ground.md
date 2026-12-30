# 0541: Soft shade where walls and things meet the ground

Status: accepted
Date: 2026-12-29

## Context

Light from all around reached every corner alike. In the shade, cars and people seemed to float and
houses to be cut out and laid on the land. The usual cure works out from the finished depth of the
picture how closed in each dot is. It needs every surface drawn once more beforehand and takes the
four samples a dot away, and Bevy does not have it in browsers.

## Decision

- Within 110 m of the camera dark strips that end in nothing lie along the foot of each building, on
  the wall and on the ground. They are laid on the ground as it is drawn, in pieces of 2.5 m, for the
  tiles of the town do not know how high it is. The land is cut into patches of 76 m, and one is made
  in a frame.
- The built tiles have one more mesh when near by, with the shade under cornices.
- What the server sends within 60 m of the eye has a dark patch under it: wide and square under a
  vehicle, small and round under feet. It goes when the thing leaves the ground. All patches are
  one mesh.
- A building with a wall knocked out or a door open has the strip on the ground alone.

## Consequences

- It works the same on every device and in both renderers, for one draw a tile, one a
  patch of land and one for all that moves.
- It takes light from sunlit ground too, where it is meant to take only the light from all around,
  so it is kept faint.
- Corners between a wall and a roof, and the insides of rooms, have none.
