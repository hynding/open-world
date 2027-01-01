# 1300: Nobody reaches through a wall to what stands outside

Date: 2027-01-01. Status: accepted. Builds on 1230.

## Context

What a player may get into is found by how far it is and on which level. The wall of a clinic is
thinner than an arm is long, so somebody at its desk was offered the helicopter that stood on the
grass outside, and would have been taken out through the wall by pressing the use control.

## Decision

- **A car or a craft behind a wall is out of reach.** Each tick, for everybody on foot and only for
  what is within a few metres, three lines go from the height of their chest to the vehicle, side
  by side. Where the town itself stops all three, `Player::behind_walls` names the vehicle, and
  whatever offers one to somebody on foot leaves it out.
- **Three lines, not one.** A lamp post or the trunk of a tree stops one of them and is no wall.
- **They go 1.3 m over the feet**, so a garden wall that one can reach over stops nothing.
- **An open door lets them through**, so the fire engine in its bay and the car in a garage are
  reached as before.

## Consequences

- Without a physics engine that knows walls nothing changes.
- It costs three ray casts a tick for each vehicle within a few metres of somebody on foot.
- New code that offers a vehicle to somebody on foot should ask `behind_walls` as well as
  `is_on_a_level`.
