# 0284: Boats under way follow from the shared time

Date: 2026-12-28. Status: accepted.

## Context

The harbour is full of boats (0283) and the bay was empty but for the few that players drive.
On any fine day sails stand along the whole coast. They are seen from kilometres away, so
sending each to every player would cost more than the world's cars do, for things that
nobody steers.

## Decision

- The application gives sea routes as it gives air routes: places with how far to the right
  of each boats keep at most, a speed, how often one leaves, and whether they sail. Boats
  keep to the right, so those that go out and those that come home do not meet.
- Where each boat is follows from the time everybody shares, as with airliners, so nothing is
  sent. They set out between 8 and 17 hours by the sun and are home when their way is done. In
  a strong wind they go home, each at a wind of its own between 13 and 19 m/s.
- The client draws those within 9 km, on the swell that it draws, with foam behind those
  that are near and people aboard within 220 m. A boat that sails has its boom out to the
  lee, more the farther the wind is behind it, and leans away from the wind.
- The server makes the hulls within 250 m of a player solid. They are moved by hand and give
  way to nobody.

## Consequences

- Viewers and servers must be given the same routes, as with the wheels and the landmarks.
- The boats do not tack: one whose way goes straight into the wind sails it all the same.
- They cannot be boarded, and do not see swimmers or other boats.
- They carry no lights, as none is out by night.
