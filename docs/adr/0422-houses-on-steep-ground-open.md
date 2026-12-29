# 0422: Houses on steep ground open

Status: accepted. Changes 0159.

## Context

A front door opened at most seven steps higher than the shut one, over rooms 8 m deep, and only
where the ground before it fell less than 0.7 m. Three in ten of the region's 64,659 house doors
stayed shut.

## Decision

- **The door may be up to fifteen steps higher**, 2.55 m, where its wall is high enough.
- **Where the ground climbs behind the door the rooms are less deep**, down to 3 m, until the floor
  lies over it. The deepest rooms that fit are taken.
- **The steps go down as far as the ground does**, up to twelve more than the door was raised.
- **Whoever stands where the steps come is put at their foot**, so that nobody is shut in them.
- The building's damage record grows from 38 bits to 42: three for how much less deep, and one for
  eight more steps. A record from before reads as it did.

## Consequences

- 84 % of the doors open now, and 70 % did.
- Most of the rest are sheds and garages too low for a door over the ground. About 1.8 % stand where
  the ground is still too steep.
- `check_indoors` buys such a house on every physics adapter, climbs its stairs, breaks a window and
  carries on from both.
