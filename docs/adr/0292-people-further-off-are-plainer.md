# 0292: People further off are plainer

Date: 2026-12-28. Status: accepted.

## Context

Since people have fingers, eyes and ears, a body is made of about 18,000
triangles, and it was drawn with all of them at any distance. In a busy street
250 people were drawn, most of them hundreds of metres away: 5 million of the
7.8 million triangles of the picture, and most of what the sun's shadows were
drawn from. A browser that draws with the processor took 40% longer over each
frame. Each figure in one piece also had a mesh of its own, about half a
megabyte, that was never let go.

## Decision

- People are drawn at one of three finenesses by how far they are from the
  eye: whole up to 18 m, `Middle` up to 50 m and `Far` beyond. They become
  finer again a tenth nearer, so that nobody flickers at the edge.
- The plainer ones are not modelled by hand. Every part of a body is put
  through a grid of 3 cm or 6 cm cells and all of a cell becomes one point.
  Heads and what is on them use cells of six tenths of that, or hair shows
  through caps. A body has about 6,000 and 2,000 triangles then.
- Each part is made once at each fineness and kept: there are a few dozen.
- The mesh of somebody in one piece is let go when nobody is drawn with it.
- People on the beach, on boats and at the wheel of a bus are part of larger
  meshes that do not change with distance. They are `Middle` always.

## Consequences

- The street start is drawn with 3.3 million triangles in place of 7.8, and
  its shadows from 0.8 million in place of 3.4.
- When a street full of people comes into sight, making their figures takes
  30 ms at most, where it took 400.
- A new part of a body needs nothing done for it to be drawn from afar.
