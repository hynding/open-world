# 0269: Walls drawn for eyes a metre away

Date: 2026-12-28. Status: accepted.

## Context

The picture that every wall with windows is cut from had 64 pixels for a bay, five centimetres
each. On foot beside a house its windows were blurs, and a brick was 40 centimetres long.

## Decision

- A bay has 128 pixels. The whole picture is 2,048 pixels wide, and there are three of it: colour,
  light at night and roughness. Together they take 64 MB of the graphics card's memory with their
  smaller sizes, where they took 16.
- What is drawn follows from that size: panes lie in the shade of the wall round them, blinds have
  slats, some windows have curtains, bricks are 20 by 10 centimetres and each of its own tone,
  boards end somewhere, stucco has a grain, and rain leaves streaks under the ends of sills.
- The wall round the one place that walls without windows are cut from stays plain.

- Behind a lit window something of its room shows: a lamp's light on the far wall, something dark
  that stands there and a picture. The first pane of all stays even, for shop windows are cut
  from it.
- At night the four nearest shops have a real light before their windows, for the pavement and
  whoever passes.

## Consequences

- Making the picture takes about 140 ms once on a desktop, and no more triangles are drawn.
- Twice as many pixels again would take 256 MB, too much for a browser tab.
