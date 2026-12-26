# 0188: Police cars come after those who drive

Date: 2026-12-26. Status: accepted.

## Context

The law's answer was an officer on foot (decision 0017). A player in a car was
out of their reach at once, so harm done with a car cost nothing. Decision 0187
gave the traffic cars with an errand, a siren, and drivers who make way.

## Decision

- A player who is sought while they drive is followed by a police car. It is a car
  of the traffic with an errand, as an ambulance is, and once a second it is told
  the way to where the player is now. It keeps to the roads.
- Whoever pulls over near it is stopped, with the penalty of decision 0017. When
  the player gets out, the officer gets out as well and runs. When the player
  drives off from an officer on foot, a car takes over.
- It does not ram anybody or drive off the road, and nobody is arrested or hurt. A
  player who stays 300 m away for a minute has got away, as before.
- A player on foot is still answered by an officer on foot.
- The distances and times are `law` rules; `law.cars` 0 has every officer come on
  foot. The siren, the hurry and the making way are the `emergency` rules.

## Consequences

- Play messages go to version 38: three figures more.
- One car comes for one player. There are no road blocks and no helicopter.
- A police car loses sight of a player who leaves the roads, and its officer goes
  on by foot from the nearest road if the player gets out there.
