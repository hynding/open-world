# 0801: A dirt bike flies when the ground falls away, and a kayak is a board with a hollow

Date: 2026-12-30. Status: accepted.

## Decision

- A dirt bike is moved as every two-wheeler is. Its tyres grip loose ground nearly as well as
  a street, and on a street not quite as well as others do.
- `Flight` follows how fast the ground under it rises. Where the ground falls away faster than
  the springs follow, the bike leaves it, goes on as it went and comes down again. A landing
  harder than `dirt_bike.lands_at_m_s` throws the rider.
- A kayak is moved by the rules of a paddleboard with other numbers: longer, faster, lower and
  harder to tip. Its paddler sits and pulls a paddle with two blades.
- The client leads both as it does everything else a player moves in. Whether a bike is off the
  ground it takes from how high the server says it is.
- Each has a number of its own among what is handed over and saved, so the play messages, the
  saves and the messages between servers have new versions.

## Consequences

- Other bikes still stick to the ground over a crest.
- Nobody rolls a kayak over and up again.
