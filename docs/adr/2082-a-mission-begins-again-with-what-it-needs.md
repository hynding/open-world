# 2082: A mission begins again with what it needs

Date: 2027-01-02. Status: accepted.

## Context

Played in one go, the missions of a story got stuck in small ways. A car stood on top of a parked one and fell
over. After a crash the same wreck stood there for the next attempt. Whoever drove off at once left their
passenger behind and failed. Somebody in debt found nobody who would get in, because even what costs nothing
was refused. The person a player spoke with vanished before their eyes as the mission ended.

## Decision

- A vehicle of a mission looks for room along the kerb first. If it is damaged as an attempt begins again, a
  whole one takes its place.
- The step `enter` is done once whoever comes along sits as well (`KnownMember::outside`).
- Somebody who has nothing to pay is not refused for owing money.
- People of a mission are put back where they belong only when nobody is within 60 m of them. Otherwise they
  walk.
- Markers stand over people who walk as well, as nobody knows a stranger in a street.

## Consequences

A mission that wants a player to lose somebody in a crowd cannot do so with a cast member who has a marker:
only what is to be found has none.
