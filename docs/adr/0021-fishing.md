# 0021: Fishing

Status: accepted, 2026-12-19.

## Context

The decision log puts activities in phase 5, fishing among them. The
sea has a floor and a level, players carry gear, and animals so far are
seen and never caught.

## Decision

- **A cast is a line with one fish already on its way**
  (`ow_wildlife::Line`, rules under `fishing`): which fish, how long it
  is and when it bites are drawn from the session's seed when the line
  goes out, the same on every machine.
- **Five kinds of fish of Santa Monica Bay**, each with the depths it
  is caught in and the lengths it comes at: barred surfperch and
  California corbina in the surf; Pacific chub mackerel, jacksmelt and
  California halibut in deeper water. Small fish are commoner than big
  ones.
- **Fish bite sooner at dawn and dusk** by `fishing.twilight_times`,
  between `fishing.bite_after_s` and `fishing.bite_within_s` at midday.
- **The rod is gear** (`GearKind::Rod`, a `fishing-rod` item sold by
  sport, general and hardware shops, and part of the starting gear).
- **The use control casts** when a player on foot with a rod faces
  water at least `fishing.least_depth_m` deep within `fishing.cast_m`.
  It is offered after a shop, a person, a craft, a car and the dog.
  With a line out it strikes: a fish if one is on, an empty line if
  not. A fish left for `fishing.strike_s` gets off. Stepping more than
  `fishing.stay_within_m` from where the cast was made reels in.
- **Catch and release by default** (`fishing.keep 0`).
- A `FishingWatch` resource tells checks and tools how it has gone.

## Consequences

- Nothing is drawn: no rod in the hand, no line, no float and no fish.
  The player is told in words.
- A line is not kept in a saved game.
- Where the sea floor is not known a cast is not offered.

## Not yet done

- Piers and boats as places to fish from: a pier is not yet something
  to stand on.
- Bait and tackle, a fight on the line, a licence, size and bag limits,
  seasons, and fish that are kept, weighed, cooked or sold.
- Fish that are where the schools the wildlife model draws are.
- People on the street who fish.
