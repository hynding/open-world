# 0168: Scooters are hired by the minute

Date: 2026-12-26. Status: accepted.

## Context

Hire scooters are a common way about Santa Monica. The world had one bicycle
near each start and nothing to ride for who is far from a car.

## Decision

- Up to three electric scooters wait by half of the bicycle stands on the map.
  Which stands is worked out from where they are, so everybody finds the same
  ones. They stand clear of roads for cars and of buildings.
- Unlocking one costs 1 dollar and each minute begun 40 cents. Whoever cannot
  pay for the next minute is told so and the motor stops. All of it is in the
  `scooter` rules, and `scooter.present` 0 leaves scooters out.
- A scooter moves as a bicycle does, with a motor that stops pushing at 6.7
  metres per second (24 km/h). Downhill it may go faster.
- It is left wherever its rider likes and is collected once nobody is within
  200 metres. At most 24 are out at once.
- It is drawn as the other two-wheelers are and told from them by its size, on
  the wire too. Its rider stands on the deck.

## Consequences

- A server hands a ridden scooter over to its neighbour as a new kind of ride,
  so messages between servers go to version 8. The meter goes on there, and the
  ride is not unlocked again.
- Saves do not keep scooters, because they belong to nobody.
- Places without mapped bicycle stands have no scooters.
