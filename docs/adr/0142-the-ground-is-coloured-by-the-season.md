# 0142: The ground is coloured by the season

Date: 2026-12-25. Status: accepted.

## Context

The pictures on the terrain were taken on one day in September. Plants alone
could not make a hill green in April while the ground between them stayed
straw.

## Decision

- **The picture is coloured when it is decoded.** `color_ground` moves the
  pixels that look like dry earth or straw toward fresh grass, by as much as
  the grass is green. Grey streets, bright sand, tiled roofs and what was
  green already are left alone.
- **Tiles already drawn are coloured anew one after another**, those in view
  first, beside the frame where the task port allows it, when the grass has
  changed by an eighth or more.

## Consequences

- No new tiles are needed, and a picture from another season would need its
  own rule.
- Pale bare earth next to a house turns green in spring too.
- The colour goes by the pixel's own look, so a brown flat roof of 10 m or
  more can turn a little green where no building model covers it.
