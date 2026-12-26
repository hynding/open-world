# 0193: Lifeguards fetch swimmers in trouble

Date: 2026-12-26. Status: accepted.

## Context

The catalogue owes ocean rescues (EVT-04). Ambulances (0187) already show how a
call near a player is told, answered and ended.

## Decision

- `ow_ocean::RescueRules` says how often it happens and how fast a lifeguard is.
  The server looks for water 1.9 m to 7 m deep near a player with dry sand 24 m to
  90 m away and no pier between, by asking the ground for its heights.
- One at a time, and only in daylight. A lifeguard runs along the beach to the
  nearest sand, swims out, tows the swimmer in and looks after them. Both then walk
  off along the sand and are gone once out of sight.
- A player beside the swimmer takes hold with the use control and brings them in.
- They are moved over the ground and the water by themselves and are not solid.
- `StandIn::Struggling` and `StandIn::Floating` are new, in play messages 40.
- Nobody drowns. A swimmer everybody leaves behind is no longer simulated.

## Consequences

- There are no rescue boats, and the lifeguard towers have nobody in them.
- `check_rescue` runs on all three physics engines.
- Breakers are told to have grown in steps of 4 cm and not at every tick. The tide
  brought more of them near the shore, and eight players together were sent more
  than `check_together` allows.
