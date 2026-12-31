# 1031: The people of a mission look at the player, walk briskly and are kept apart from failures

Date: 2026-12-31. Status: accepted.

## Context

People of missions stood with their backs to whoever talked to them. One who was followed walked
at 1.3 m/s while a player walks at 3.6, so that following meant standing about for three minutes.
Being seen by him was reported as having lost him, because the next tick still measured the
distance to where he had been.

## Decision

- Whoever stands and is talked to, or offers a mission and has a player within 9 m, turns to them.
- Somebody a mission sends somewhere walks at `missions.sent_walks_m_s`, 2.4 m/s, at the least.
- After a failure the runner is told at once where everybody has been put back to.
- `thing ID LAT LON like ITEM | name` has something look like an item, such as a first aid kit.
  Without it the thing is still a small ball that glitters.
- What somebody called out is no longer shown once they are answered.

## Consequences

Missions without `like` read as before.
