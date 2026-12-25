# 0160: A jet ski steers by its jet

Date: 2026-12-25. Status: accepted.

## Context

The vehicles plan has jet skis beside speedboats and sailing boats. They are
the size and quickness of a motorcycle on a boat's water.

## Decision

- `ow_vehicles::JetSki` is a `Boat` hull of 450 kg with its rider, driven by
  3,600 N. It reaches 26 m/s, most of it within four seconds.
- What turns it is the jet. With the throttle let go it keeps an eighth of its
  turn, so whoever lets go to avoid something runs into it, as in life. The
  arcade preset keeps two fifths.
- It leans into turns as far as a rider holds on, 0.45 radians at the most.
- W and S work the throttle and A and D the bars, as on a boat. It has a tank
  of 60 litres, is paddled once that is dry, and takes one along behind.
- One is moored to port of the motor boat, as the dinghy is to starboard.
  Scenarios can put one out as `jet-ski`. Its numbers are the rule set
  `jet_ski`.

## Consequences

- `check_jet_ski` rides it, and finds that it turns under power and hardly
  without.
- It does not jump waves: like the boat, it lies on the water.
