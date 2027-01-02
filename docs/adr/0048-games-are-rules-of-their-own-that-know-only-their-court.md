# 0048: Games are rules of their own that know only their court

Date: 2026-12-25. Status: accepted.

## Context

Beach volleyball is one of the first region's activities. A game needs a
ball, a score, faults and people who play it whether or not a player has
joined. The physics port could throw the ball, but two engines would then
give two games, and a pass that must come down in a teammate's hands is a
question of aim, not of collisions.

## Decision

- A new core crate, `ow-games`, holds the rules of games played in the world.
  It depends on the maths and rules crates alone and knows its own court in
  metres, not the Earth.
- `Volleyball` is two a side: rally scoring, three touches, no one twice
  running, serves in turn, 11 points and two ahead. The ball flies in a
  parabola and is sent, never pushed: a touch works out the arc that takes it
  where it is meant to go.
- The locals see a ball late, run at their own pace, and err more the faster
  it came, so rallies end.
- The world server lays courts out from a list, on the ground it has, and
  runs one only while a player is near, by day and in the dry. It shows the
  ball, net, lines and people as it does anything else, so clients need no
  new messages.
- A player takes the nearest free place with the use key and plays the ball
  with the push key: a pass while their side has touches left, over the net
  on the last or when they jump, to the side they look to. Leaving the court
  leaves the game.

## Consequences

- `check_volley`: a player joins, plays the ball, scores points with a
  partner, leaves, and is dropped after wandering off; no one plays at night.
- The ball meets only the net and the sand, and players pass through the
  locals, the posts and each other.
- A match begins again when a court is cleared and set up, and is not saved.
- Another game goes beside this one in `ow-games`.
