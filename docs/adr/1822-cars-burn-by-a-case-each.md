# 1822: Cars that lose fuel and burn

Status: accepted
Date: 2027-01-01

## Context

Trees and gas burnt, and cars never did, whatever was done to them. A car is either one that
players drive, with a body of its own, or one of the traffic.

## Decision

- A blow is only noted where it is dealt (`CarFires::struck`). Once a tick it is looked at what
  came of it: a tank that opens, mostly from behind, or a fire, when little is left of the car.
  The chances and times are the rules `car_fire`.
- A car that smokes or burns is a case beside the list of cars, with the car's number. Both kinds
  of car go through the same case by way of `Hull`.
- First there is smoke for twelve seconds, and a driver who pulls over and gets out. Then flames
  that grow, take all strength and blacken the paint. When the tank gives way they stand higher for
  a moment. It does not blow up: real cars seldom do.
- A fire lights fuel on the road and cars that stand less than about a metre away. It never lights
  trees or buildings.
- A fire crew, a broken hydrant and water from a helicopter put it out. It hurts whoever stays
  near and takes nobody's last.
- What is shown are figures: `CarFire`, whose height is that of the flames, and `FuelPool`.

## Consequences

- A fire is not kept in a save: the car is there again as black and broken as it was.
- Motorcycles, boats and aircraft of the players do not burn yet.
- Play messages have a new version, as there are new kinds of figure.
