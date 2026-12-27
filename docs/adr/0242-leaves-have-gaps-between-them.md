# 0242: Leaves have gaps between them

Date: 2026-12-27. Status: accepted.

## Context

A crown seen from near was a few lumps with flat faces and straight edges. Streets are lined
with trees now, so they are the first thing that is seen of many of them.

## Decision

- `MaterialDesc::alpha_cutoff` leaves out every place whose alpha is below it, as glTF's
  mask mode does. What is left is drawn whole, hides what is behind, and throws a shadow
  with the same gaps. A renderer that cannot do it draws the gaps as well.
- `ow_built::leaf_picture` draws one picture of leaves and of a palm's frond, the same on
  every machine. The trees near the camera have texture coordinates for it. Those far off
  have none and are as they were.

## Consequences

- A tree up close takes 8 bytes a vertex more and no more triangles.
- Wild plants are drawn without it still.
