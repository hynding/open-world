# 1230: Nobody reaches through a deck to what stands under it

Date: 2026-12-31. Status: accepted. Builds on 1130.

## Context

What a player may use was found by how far it is, in a straight line. The pier's deck is a few
metres over the sand, so a player at the balloon stall was offered the motorcycle that stood
under the boards, and took it instead of the darts. The same holds for bridges and roofs.

## Decision

- **A car, a motorcycle or an aircraft is in reach only on the player's own level**: no more
  than `REACH_UP_M` (2.4 m) above or below their feet, as well as near enough. One function,
  `is_on_a_level`, says so, and whatever is offered to somebody on foot should ask it.
- **Boats and aeroplanes on floats are left out of the rule.** They are boarded from a quay, and the tide
  decides how far down they lie.

## Consequences

- A car half way up a steep drive is still in reach: 2.4 m is more than any slope gives over an
  arm's length.
- A tall aeroplane is reached at its wheels, where its place is counted from.
