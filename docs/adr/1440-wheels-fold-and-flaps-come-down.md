# 1440: A jet, a heavy helicopter, wheels that fold and flaps

Date: 2027-01-01. Status: accepted.

## Context

The plans of vehicles and of controls promise jets, a heavy helicopter, wheels that go up and flaps.
One light aeroplane, the same on floats, and one light helicopter were flown.

## Decision

- **One wing, several makes.** `ow_flight::PlaneMake` and `HelicopterMake` say which craft it is, and
  `Aeroplanes::wing` works out its wing as it is rigged at that moment. The flight models stay as
  they were. The jet is a made-up light one for eight people, and the heavy helicopter a made-up
  one for thirteen, which lifts 3.6 t.
- **Rigging** is how the levers stand and how far what they move has got: flaps take 5 s, wheels 6 s,
  and a jet's engines follow the throttle in 5 s. All are rules (`flaps`, `jet`,
  `heavy_helicopter`). Flaps give lift and drag on every aeroplane. The air pushes them in above
  the speed they bear, and wheels do not come down above theirs.
- **Keys.** In an aeroplane F moves the flaps on by a notch and G folds the wheels or lowers them.
  Both keys are for tools on foot and did nothing there, so no message of what a player presses
  changes. V stays the camera's.
- **Coming down with the wheels up** wrecks the jet, which slides on its belly until the ground has
  stopped it. Nobody is hurt by the slide. It is mended like any wreck. A pilot who comes down low and
  slow with the wheels up is reminded of them.
- **Others see it** by one byte of an aeroplane's figure, which a figure of a car uses for its dented
  sides. The body of an aeroplane is drawn without what moves. Flaps and legs are drawn beside it
  and are moved by the client from where they were to where the byte says, so an aeroplane is not
  made anew each time a lever is moved. A leg that is broken off is drawn with the body as before.
- **The pilot is told** how the craft is rigged in `PlayerStatus::rigging`, which the client's own
  reckoning needs too, for it flies the same wing ahead of the server.
- **They wait in yards**, `YardKind::Jets` and `YardKind::HeavyHelicopters`, which a world places on
  its airfields. What is that large is put out from 600 m away and taken back beyond 800 m.

## Consequences

- Play messages, server messages and saves change their version. Recordings do not.
- Flaps of a light aeroplane are drawn as plates under its wing that turn down, and out of sight
  when they are in.
- There is no reverse thrust, no cabin pressure and no autopilot.
