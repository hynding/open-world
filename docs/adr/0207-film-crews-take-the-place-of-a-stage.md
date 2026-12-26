# 0207: Film crews take the place of a stage

Date: 2026-12-26. Status: accepted.

## Context

The events plan lists film shoots among the social events. Concerts already find room for
a stage in streets that have markets, put it up unseen and bring a crowd.

## Decision

- A film crew sets up where a band's stage would stand, by day on Mondays and Tuesdays
  (`street.film_*`), and never while a market or a concert is held. One place holds one
  of the two at a time, and one is taken down before the other comes.
- What the crew brings is one new figure, `StandIn::FilmSet`; those who play and the crew
  are people as any others. Play messages are at version 45 for it.
- Those who walk by may stop to watch, as at a concert, and do not dance.
- A player who steps onto the set can be in the scene: they stay on it to the end of the
  take and are paid, once a day at each place.

## Consequences

- The scene itself stands still: the two who play hold a pose.
- Traffic is not stopped for a shoot, which stays off the road.
