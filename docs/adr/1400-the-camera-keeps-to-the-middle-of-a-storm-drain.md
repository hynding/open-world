# 1400: The camera keeps to the middle of a storm drain

Date: 2027-01-01. Status: accepted. Adds to 1330.

## Context

In a storm drain the camera stood by a wall, met the vault, and came so near that the player saw the
back of a head or, through the wall, the street. The drain itself was nearly black, and slits of
daylight showed where its pieces met.

## Decision

- The camera follows a point in the middle of the drain, or of the chamber where there is none, and
  eases over to it. It starts lower and looks down by at most 0.04 rad, so that it stays under the
  vault, behind the player.
- What is seen of a drain goes a little into the chambers at its ends, and a sill lies under each
  floor, so that nothing shows between the pieces.
- Whoever walks there carries a light, which is at the camera: 16 m far, and a little stronger than a
  street lamp's share.

## Consequences

- A player at a wall of a drain is seen to one side of the picture.
- Only what is drawn changed. Where one can walk is as it was.
