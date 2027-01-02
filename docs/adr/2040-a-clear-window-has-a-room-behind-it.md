# 2040: A clear window has a room behind it

Date: 2027-01-02. Status: accepted.

## Context

From close by the windows of houses were dark pictures on a flat wall, and at night every lit one in town
had the same cream colour. Real rooms for thousands of windows would take meshes and memory that a busy
street in a browser does not have.

## Decision

- `Relief::rooms` (`Rooms`) asks the renderer for a room behind each clear pane: as wide as its cell of the
  picture, as high as a storey and so many metres deep.
- The blue channel of the roughness picture, unused until now, says where a pane is clear: 0 for the wall, a
  blind or a curtain, and from `Rooms::CLEAR` on how well the room is lit at night. The picture grows no
  larger.
- A share of the windows (`Rooms::varies`) is dark in one building and lit in the next that has the same
  cell, and no two rooms have quite the same light.
- The windows of shops keep their real rooms and goods.

## Consequences

A renderer that does not know of rooms draws the picture, as before. The rooms cannot be entered, and the
furniture in them is flat. Where a house stands open, its real rooms are others than those seen through
the glass.
