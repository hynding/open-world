# 0316: The mail comes in a truck

Status: accepted
Date: 2026-12-29

## Context

Mail carriers walk from house to house (0309 and later), but came from nowhere.

## Decision

- For each road that has its mail brought, a mail truck stands at the kerb, facing the way traffic
  goes, at the place to park nearest to the middle of the round and within 45 m of it. The map
  does not say where trucks stop, so the place follows from the tile and is always the same.
- It stands there while the carrier of that road is out, and comes and goes while no player can
  see it. No car is parked where it stops.
- It is a stand-in of its own (`StandIn::MailTruck`) and solid. It does not drive.

## Consequences

- `check_mail` also asks for one truck at the kerb in the morning and none in the evening.
- Roads without a free place at the kerb have their mail brought without a truck.
- Older clients do not know the stand-in: play messages go to 66.
