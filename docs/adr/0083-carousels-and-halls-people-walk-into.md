# 0083: Landmarks have carousels, and halls people walk into

Date: 2026-12-25. Status: accepted.

## Context

A landmark (0080) was solid all through, with painted windows. The plan has
buildings people can enter, and the pier's carousel stands inside one. Riders
could only board trains (0081).

## Decision

- **A `Carousel` in `ow-assembly`** is a turning deck with mounts on it, which
  rise and fall on their poles. Like a train, where it is follows from the
  shared play time alone, so nothing about it is sent.
- **A `Ride` is a train or a carousel.** `RideRun` holds either in the station
  while the power is out. The server's berths, the prompts, the rules
  (`train.enabled`, `train.reach_m`) and the camera work on rides.
- **A carousel carries whoever stands on its deck**, as well as those on a
  horse. A horse is mounted and left only while the deck stands.
- **A new activity, `OnCarousel`**, takes play messages to version 23.
- **A landmark lists its `Room`s**: a box with lights in it. What stands round
  the box is ordinary pieces, so its doorways and walls are solid as drawn. In
  a room, sound is indoors, names of the town are not shown, and the three
  nearest room lights are real ones.
- **By day the light in a room comes from the same places**, much stronger, in
  the colour of daylight and in step with the sky. The eye opens some two
  stops on the way in, over about a second, and closes on the way out.

## Consequences

- `check_carousel` rides a small one on every physics adapter: carried on the
  deck, on to a horse, round, and off when it stops.
- Horses that are alike share a mesh, so 44 of them are a few meshes.
- Room lights cast no shadows and pass through walls. Out of doors by day the
  sun hides that; at night a little of it shows on the ground by the walls.
- Rooms are boxes along the landmark's own axes. An L-shaped hall is two.
- The insides of ordinary buildings of the map are not part of this.
