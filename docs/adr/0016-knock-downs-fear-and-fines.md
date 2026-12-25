# 0016: Knock-downs, fear and fines

Status: accepted, 2026-12-19.

## Context

The plan asks for a conflict system in phase 5 whose default keeps
depiction restrained: no gore, quick recovery, and consequences that
discourage harm to bystanders, with the whole of it adjustable by rule
set or switched off. It also asks for the player to be knocked down by
impacts and falls and to get up again. Until now a car drove through the
people on the street as if they were not there.

## Decision

- **How someone is holding up is a small state** (`ow_agents::Composure`):
  calm, running, down, getting up, walking back. It is plain data and
  time, the same on every machine and with every physics adapter.
- **A car that reaches someone on their feet knocks them down** when it
  is moving at `conflict.knock_least_m_s` or more. They are thrown the
  way the car was going at `conflict.throw_share` times its speed
  (`Thrown`: through the air under gravity, then sliding to a stop), lie
  for `conflict.down_seconds`, take `conflict.rise_seconds` to get up,
  and walk back to their place beside the road. The throw is worked out
  by the server, not by the physics adapter, so it is the same
  everywhere.
- **Nobody is killed and nobody loses health.** People on the street
  have no health to lose. This is the restrained default the plan asks
  for; a harsher rule set would need health for people first.
- **People who see it run**: everyone within `conflict.flee_within_m`
  runs along their road away from the place, at
  `conflict.flee_speed_times` their walking speed, for
  `conflict.flee_seconds`, waiting for nobody.
- **Whoever was driving is fined** `conflict.fine_dollars` at once and
  told so on the screen. The fine is owed whether or not it can be paid:
  money may go below nothing.
- **A player who lands on the ground faster than
  `conflict.fall_knock_m_s`** and lives is knocked down: they lie where
  they are whatever they press, are drawn on their back, get up after
  the same times, and carry on. The status message has a new activity,
  `Down` (play messages version 6).
- **`conflict.enabled 0` switches all of it off.**
- A `ConflictWatch` resource in the server's world tells checks and
  tools how many people are down or running and what has been fined.

## Consequences

- People are still not solid: a car is not slowed by the person it
  strikes, and a player on foot walks through them.
- A knock-down is not kept in a save and is not in the damage book; it
  is over in seconds.
- The fine was the only consequence until decision 0017 added the
  law's attention.

## Not yet done

- Pushes and a first law response came with decision 0017, and strikes,
  blocks, injury by body region and first aid with 0074. Grapples, ranged
  equipment and explosives in the plan's table do not exist.
- Only the player's car knocks people down. Traffic does not, and nor
  do the motorcycle, the boat or the aeroplane.
- A player is knocked down only by a fall, not by a vehicle or a blow.
- Someone down is drawn as the same stiff figure on its back: there is
  no jointed body, so this is not yet the ragdoll of the plan (done since:
  0072).
- People run along their road only; they do not leave it, hide or call
  for help, and their traits do not change what they do.
