# 2120: What gives light outdoors is drawn lit

Date: 2027-01-02. Status: accepted.

## Context

The tenth library of models put signs of motels, lanterns, bulbs on strings and lit stars
along the streets. Each model says which of its faces give light. Inside houses those faces
were drawn bright, but the builder of the outdoor tiles read only their colour. A played
night showed a motel's sign as a grey board beside lit windows, so the things made to be seen
at night were the darkest in the street.

The faces could have been made bright in the mesh they already belong to, by a material of
its own. That would split every mesh of street things in two, and a model without power would
need to change its mesh.

## Decision

- The faces of an outdoor model that give light are drawn a second time, in one mesh for a
  tile's piece, 6 mm before the model and with a material that needs no light to be seen.
- That mesh shows by the same switch as the windows and the street lamps: when it is dark and
  the tile has power. By day the model looks as before.
- A thing that was knocked over or taken away loses its light with it.
- Nothing shines on the street around it. Lamps that do are a fixed few near the camera, and
  signs would take their places.

## Consequences

- A model made from now on glows at night without further work, if its faces say they give
  light.
- A piece with such things costs one more draw at night, and nothing by day.
- Built tiles do not change.
- Only what is near enough to be drawn as its full model glows. Farther off its plain box stays
  dark.
