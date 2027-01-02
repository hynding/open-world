# 0213: Gas leaks out of the road until the fire brigade shuts it off

Date: 2026-12-26. Status: accepted.

## Context

The events plan lists a gas leak among the failures of the town's networks, and the
plan of the built environment has gas mains with fires and leaks. Water mains already
burst (0205), trees burn, and a fire engine comes to them (0196).

## Decision

- A main leaks at the edge of a road near a player: rarely by itself (`gas.a_day`), in a
  very strong earthquake (`gas.quake_m_s`), and when a script's `leak_gas()` or a tool
  asks for it.
- It hisses, the air trembles over it, and whoever comes near is told that they smell
  it. People walk round it and drivers go round it, as with water.
- A fire beside it lights it, a script can, and it may catch fire by itself. It burns as
  a flame out of the road. There is no explosion.
- The flame hurts whoever stands in it and never takes the last of their health.
- The fire brigade is called to it as to a burning tree. Its crew wets it from a few
  metres off until it has been shut off. Without them it ends after a quarter of an hour.

## Consequences

- Two new figures are sent, for gas that leaks and gas that burns, so play messages have a
  new version. Everything seen and heard of them is made by the client.
- The map has no pipes, so any road can have one, and houses near by keep their gas.
- Nobody is moved out of the houses around it.
