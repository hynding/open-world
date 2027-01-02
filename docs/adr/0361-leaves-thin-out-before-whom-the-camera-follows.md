# 0361. Leaves thin out before whom the camera follows

Date: 2027-01-01. Status: accepted.

## Context

In chaparral, hedges and under low trees the chase camera often has a bush between it and the
player, who is then not seen at all. Walls already bring the camera nearer. Doing the same for
every bush would have it jump back and forth on any overgrown slope.

## Decision

`CameraDesc::follows_m` says how far ahead the head is of whom the camera follows. Renderers
thin out what is before them, pixel by pixel down to a tenth, inside an ellipse about as large as
a person, for the materials that already have `clear_within_m`: leaves and brush, not walls or
things. It is set while a player on foot is seen from behind, and not in first person, in a
vehicle, on the map or while a picture is taken.

It is one number, since the camera looks at their head; over the shoulder the ellipse still takes
in most of them. The renderer that remakes a material to change it only does so when the distance
has changed by 0.3 m.

## Consequences

- The player is seen in thick brush, with the leaves still there around them.
- A material that should make way for the player gets a `clear_within_m`.
- A renderer may ignore it, as it may `clear_within_m`.
