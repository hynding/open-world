# 0315: People hold the ice cream they bought

Status: accepted
Date: 2026-12-29

## Context

People come to an ice cream truck, stand in line and buy (0300, 0305), but walked home with empty
hands.

## Decision

- Whoever buys at the window has an ice cream in their right hand, held up before the chest, for
  `street.ice_cream_lasts_s`. It comes in five colours; which one follows from who they are.
- It is a thing carried by somebody, as a satchel is, with a new place, `CarriedAt::Raised`, and a
  new shape, `PrimitiveShape::IceCream`. The arm that holds it is bent and does not swing.
- Whoever is frightened or knocked down has it no more, and whoever goes indoors takes it along.

## Consequences

- Play messages are at 65: older clients do not know the place and the shape.
- `check_ice_cream` also asks that somebody holds one.
- What a player buys is eaten at once, as before.
