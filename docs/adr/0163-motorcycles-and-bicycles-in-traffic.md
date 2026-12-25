# 0163: Motorcycles and bicycles go along with the traffic

Date: 2026-12-25. Status: accepted.

## Context

Everything on the roads was a car, a bus or a tram. The figure of a motorcycle
or bicycle was a box on two wheels, and whoever sat on it held still.

## Decision

- What a place on a lane holds follows from the place's own number: 4% hold a
  motorcycle and, off motorways, 5% a bicycle. Both shares are rules.
- They are driven as cars are, with three differences. A bicycle goes at
  5.5 m/s, keeps 0.9 m from the edge of the road and passes nobody. Cars pass
  it as they pass anyone slow.
- The rider is an entity of their own, seated as a player is.
- Whoever is run into falls off by the rules for people knocked down, with the
  speed the crash leaves them. They get up, walk back and ride on. If what
  they rode is a wreck they stay by it until it is towed. The driver is fined
  and draws the law as for anyone else they knock down.
- With `conflict.enabled` at 0 nobody falls, and what was run into only stops.
- The client bends arms and legs to the bars and pedals. The pedals turn with
  the way a bicycle has gone. Riders wear helmets. Nothing of this is sent.

## Consequences

- A motorcycle or bicycle costs one entity more than a car.
- Only players' cars run into riders. A player on a motorcycle passes through
  one, as they do through cars in traffic without a physics engine.
- A bicycle's cranks are not drawn: its mesh does not turn, and the feet do.
