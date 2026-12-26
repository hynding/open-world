# 0199: Gamepads shake through the platform port

Date: 2026-12-26. Status: accepted.

## Context

The controls plan asks for haptics through a port: rumble for surfaces, impacts and
engines. Input came in through the platform port, and nothing went back out.

## Decision

- `PlatformPort::rumble` takes a `Rumble`: how hard the heavy and the light motor go,
  and for how long. It is not an error where there is no gamepad. `Rumble::felt` keeps
  it within what a motor can do; adapters pass what they get through it.
- The client makes rumbles out of the status it gets already, so nothing more is sent:
  damage to a vehicle and to the player, landing, going into water, the ground in an
  earthquake, an engine at high revolutions and a taut fishing line.
- Only a player who is using a gamepad feels it, and Settings, Controls has a switch.

## Consequences

- An adapter for a new device has one more call to fill in, which may do nothing.
- The kind of ground under a wheel is not in the status and is not felt yet.
- Browsers have their own call for this, which the platform adapter for browsers makes. It does one thing at a time, so the adapter adds up the rumbles that overlap.
