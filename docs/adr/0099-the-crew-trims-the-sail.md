# 0099: The crew trims the sail, the player steers

Date: 2026-12-25. Status: accepted.

## Context

The plan has sailing boats, and the bay off Santa Monica is full of them. The
world has a wind that changes with the hour and the weather, and nothing but
flags and flight made use of it. Sailing a real dinghy is three things at
once: steering, letting the sail in and out, and leaning against the heel.

## Decision

- `ow_vehicles::Dinghy` is a boat of 4.2 m with a sail of 9 square metres. The
  wind over the moving boat lifts the sail and drags on it, a centreboard
  holds it from sliding away, and hull, mast and crew hold the wind up.
- The sail is always set as well as can be for that wind, and eased when the
  crew could not hold the boat up. So it never turns over.
- W hauls the sail in, letting go lets it fly, and A and D steer. The rudder
  can be worked to turn a boat that lies still, so nobody is stuck with the
  bow in the wind.
- In a breeze of 6 m/s it makes 2.4 m/s at 50 degrees off the wind, 3.5 across
  it and 2.3 before it. Nearer than some 25 degrees it stops, and has to tack.
- It is moored beside the motor boat. An empty one lies to its anchor.
- The mast and sail are drawn apart from the hull, as a rotor is. The client
  sets the boom by the wind it is told of and the way the boat lies.
- Whoever sails is seen on the high edge, facing in. The same goes for all
  that is open to view: people sit at the helm of the boat, behind its screen
  and on the saddles of motorcycles and bicycles, as figures of their own in
  the poses `Riding` and `Sitting`. A bike that nobody rides has no rider. The
  seats are in `ow-runtime`'s `seats` module, which both sides use: over a
  slow line the client moves whoever sits along with what it draws ahead.
- Scenarios can put one out as `dinghy`, and it crosses between servers with
  whoever sails it. Its numbers are the rule set `dinghy`.

## Consequences

- `check_sail` sails across the wind, gains ground to windward on both sides
  and stops with the bow in the wind.
- On a calm morning it hardly moves, as it should.
- It carries one, does not turn over, and nobody else sails yet.
