# 1502: Things on docks come down and can be moved

Date: 2027-01-01. Status: accepted. Changes 1361.

## Context

What stands on a floating dock followed from the dock, but it was only drawn and run into. Nothing
could knock it over, and whoever built there could not move it.

## Decision

- Each thing is one of the `OutdoorKind`s and has a number of its own among what stands in its tile,
  past those of moored boats. Its foot is given over the sea and not over the ellipsoid.
- The server treats it as any post along a street and adds the height of the sea. When the tide has
  gone 5 cm its body is made again at the new height. It is no longer part of the dock's own shape.
- Players are told that it is down in the same list as of street lights and boats, and do not draw it.
- While building it can be taken away like anything of the map. One that is put down on a floating
  dock belongs to the dock from then on, and floats.
- What lies at the tip of a narrow dock can be stepped through, as people get on and off there.

## Consequences

- No tile and no message got a new field.
- A model of the library that is built on a dock still stays at the height it was given.
