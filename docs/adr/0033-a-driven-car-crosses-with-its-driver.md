# 0033: A driven car crosses with its driver

Status: accepted, 2026-12-19. Decided by Claude on Steve's behalf; he can
reverse it.

## Context

Decision 0032 handed over players on foot only. A player at the wheel
drove out of their server's area and stayed with that server, which went
on simulating them over ground that was another server's to look after.

## Decision

- **A player driving a car is handed over like one on foot**, 5 m past
  the edge, and the handover carries the car: the way it faces, how fast
  it goes forwards (negative in reverse) and the share of its strength it
  has left. It stands where the player is. Play messages are version 11.
- **The car goes with them.** The server they leave takes the car out of
  its world. Its place in that server's list of cars is kept and marked
  gone, so that the numbers other cars are known by stay good; the next
  car to arrive takes it.
- **The server they join puts the car down under them** as soon as it has
  ground there, going as fast as it went, and seats them. It loads the
  ground where a handed player is about to arrive when it is told of
  them, not when they say hello. Being put down moving is not taken for
  a crash.
- A handover naming a car faster than 150 m/s, with strength outside 0 to
  1 or a heading that is not a number is refused.

`check_handover` drives the first server's car east over the edge,
stops, and reverses it back: four handovers in all with the two on foot.
The car arrives with its speed (0.999 of it, measured without real
physics), the driver is away 0.38 s, the server left has no car and the
one joined has two, and the reverse holds on the way back.

## Consequences and what is owed

- A car and its driver cross, and so does a motorcycle or a bicycle
  with its rider (added 2026-12-20): the handover carries what it is,
  the way it points and its speed, the server left takes it out of its
  world and the server reached puts it under the rider. Its lean is not
  carried. A boat, a submersible and an aeroplane cross the same way
  (added 2026-12-20), with their height, how fast they rise and, for
  the aeroplane, its throttle and whether its wheels are down; an
  aeroplane in the air does not wait for the ground under it to load.
  Its bank and a boat's sideways drift are not carried, and a wrecked
  aeroplane stays. The headless check flies one over the edge; the boat
  and the submersible are checked only as a message there and back. A
  player falling, gliding, under a canopy or on a board, a dog that
  follows, traffic and loose things stay with their server.
- The car's turning, its gear and engine speed are not carried: it
  arrives going straight ahead at its speed.
- A car left parked across the edge stays with the server that had it.
- What the car had broken on the way (walls, trees) stays broken on the
  server it left only.
