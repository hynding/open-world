# 0092: Cars of four kinds, and trees that have clumps and fronds

Date: 2026-12-25. Status: accepted.

## Context

Every car was three boxes on wheels, and every tree two cones on a post. The
model library is not there yet, and both are seen from two metres.

## Decision

- A car is drawn as a saloon, a hatchback, an estate or a pickup. Its paint
  says which, by its shares of red, green and blue, so that no message grows
  and a dented car stays the kind it was. The size it is drawn at says the kind
  to whoever draws it. All of them drive, and are solid, as the one car the
  rules describe; they differ from it by at most 27 cm at each end and in
  height.
- Paint comes in five tints of each of the eight colours.
- Seen from near (0093), a broadleaf tree has four lumpy clumps, a conifer four
  tiers, and a palm twelve fronds that bend and a skirt of dead ones. Its trunk
  leans a little. From further off trees keep the plain solids. The shape comes from
  the tree's place, as before.
- Trees are drawn from both sides, since a frond is one sheet.

## Consequences

- A tree near by has up to 150 vertices instead of 14.
- What stops a car or a bullet is still the trunk alone.
- Models can replace each of these without a change to tiles or messages.
