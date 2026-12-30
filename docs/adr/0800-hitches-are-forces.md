# 0800: What is towed is held by forces, and nothing is joined

Date: 2026-12-30. Status: accepted.

## Context

The feature catalogue names trailers and tow trucks. Both need two cars held together. The
physics port has joints, but they were made for bodies that are made together, and the two
engines behind the port treat a joint between two heavy bodies on their own wheels differently.

## Decision

- `ow_vehicles::Hung` says where one kind of car holds another: a trailer by the eye at the end
  of its drawbar, a car on the fork of a tow truck by whichever end is nearer.
- Each tick `draws` gives the force that draws the eye onto the ball: a damped spring, no
  stiffer than the step allows. It acts on both ends, the opposite way on the car ahead. What
  hangs behind only rolls.
- What is hitched is drawn over within `hitch.draws_s` seconds, so nobody has to back up to the
  centimetre. Torn more than `hitch.lets_go_m` apart, the two let go.
- Any car but a sports car or a golf cart has a ball. A tow truck lifts whatever is no truck.
- On foot E at a trailer hitches it to a car that stands near enough, and E lets go of what is
  hitched. At the wheel, standing, 1 does the same. Nobody gets into a trailer, or into a car
  that hangs on a truck.
- A tow truck, a golf cart and a trailer are kinds of car with paints of their own, as vans are
  (0590), so neither the messages nor the saves say anything new of them.
- About one parked vehicle in forty is a trailer. To take one, or a parked car with a tow
  truck, is taking a car: somebody who sees it calls the police.

## Consequences

- Trailers behave alike on every physics adapter, swing out and fold up when they are backed
  the wrong way.
- A hitch is not saved and does not go over to a neighbouring server. What was hitched stands
  where it was, and is hitched again when a saved game goes on (0840).
- The bed of a trailer is solid and takes a load, which nothing ties down.

A light ball under a hung car would jam between its low end and the road, and hold it so fast
that the hitch tears. Whatever loose weighs less than 10 kg under such a car is therefore sent
out at the nearer side of it.
