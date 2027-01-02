# 0058: People go on along the next road

Date: 2026-12-25. Status: accepted. Adds to 0042.

## Context

Everyone on foot walked beside one road for as long as they were out. At its
end they crossed it and came back. Nobody turned a corner, nobody crossed a
main road, and where a road was cut between two tiles they turned round for no
reason a player could see.

## Decision

- At the end of a road someone goes straight on over the road across, turns
  the corner on their own side, or crosses their own road and comes back.
  Straight on is twice as likely as either of the others. The choice is drawn
  from the person's own number, so it is the same every time.
- Going straight on follows the rules of 0042 for the road across: its lights
  and a gap in its cars. Drivers see the walker as they see anyone crossing.
- The pavement round a corner is no road, so nobody waits there and no driver
  stops for them.
- Where a road is only cut between tiles they walk on.
- Whoever walks out of sight is taken away as before. The next person from
  the place they first came from is not put out within 60 m of a player.

## Consequences

- The side streets where cars drive all end at a junction in the map's data,
  so whoever used to walk past the mouth of one now crosses it, and drivers
  look for them. That closes both points left open in 0042.
- The mouths of alleys and driveways are still walked past, as no traffic
  uses them.
- Nobody has anywhere to go: they wander.
