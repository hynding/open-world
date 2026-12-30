# 0591: Tyres let go, and the car helps

Date: 2026-12-30. Status: accepted.

## Context

A tyre held whatever was asked up to its limit, at any angle, and went on holding the limit
beyond it. A car could not be made to slide, the handbrake only slowed it, all four wheels
were driven alike, and letting go of the gas did nothing.

## Decision

- The hold of a tyre across its way rises to its best at `car.best_slip_rad` and falls to
  `car.sliding_grip` of that beyond, after the shape of Pacejka's curve. The curve is a
  short formula of our own with those two numbers.
- `car.rear_drive` says how much of the pull goes to the rear axle. An engine brakes when
  the gas is let go, and pulls nothing while it changes gear.
- `car.stability` is how much the car helps: the engine and the brakes are held to what the
  tyres have left, and the outer front wheel is braked when the car turns further in than it is steered. The
  front wheels turn into a slide by themselves by `car.steers_into_slide`, because keys
  cannot steer as finely as hands.
- The handbrake with the wheel turned locks the rear wheels and puts the helps off until the
  car is straight again. With the wheel straight it brakes just short of locking, so the car
  stops straight.
- From 20 degrees of slide on, and wholly at 37, a car is caught whatever is pressed, unless
  `car.stability` is 0.

## Consequences

- Cars slide in the wet, on mud, and when a strong one is given all its gas in a bend.
- `car.stability` 0 gives a car without helps, which spins easily.
- Wheels report how much they slide. The sound of skidding and the marks go by it.
- Checks that drive a car straight stop it with either brake as before.
