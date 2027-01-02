# 0306: Steering wheels and flight sticks are learned, not looked up

Date: 2026-12-29. Status: accepted.

## Context

The controls plan names steering wheels, pedals and flight sticks. Every make numbers its axes
its own way. Many pedals rest at one end of their axis, and some pairs share one. A table of
makes would be long, out of date and untested, for there is no such device here.

## Decision

- The platform port gains two events. `DeviceAxis` is any axis of any game device, by the
  device's own count and with a number for its make. `DeviceGone` says that one was unplugged.
  Gamepads go on as before.
- The settings ask for one thing at a time: turn right, press the pedal to go faster, press the
  brake; or push the stick right, pull it back, push the throttle up. The axis that goes at
  least a quarter of its way and is held there for 0.6 s is that part. Where it was first seen
  is its rest. A part a device does not have is passed over.
- One wheel for the road and one stick for the air are kept with the settings, and known again
  by their make. Either serves for both while there is no other. On foot they do nothing.
- The axes of a device that was learned no longer count as a gamepad's. Its buttons do, as far
  as the platform knows them, but for the triggers.
- An aeroplane's throttle is opened and closed bit by bit in the play messages, which stay as
  they are. The client follows how far it is open and asks until it is where the lever is. At
  both ends it goes on asking, so that the two agree again there.

## Consequences

- It works for any make whose axes the platform reports. It has been tried with made-up devices
  only, in tests and by a scripted client, never with a real wheel or stick.
- There is no force feedback.
