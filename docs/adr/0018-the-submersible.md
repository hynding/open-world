# 0018: The submersible

Status: accepted, 2026-12-19.

## Context

The roadmap puts submersibles in phase 5. The sea has a floor (modelled
where it was not measured), a player can swim and dive on a breath, and
the boat stays on the surface. Nothing could stay under.

## Decision

- **A fourth craft moved by its own arithmetic** (`ow_vehicles::Sub`,
  rules under `submersible`), like the boat and the motorcycle, so it
  behaves the same on every physics adapter. The defaults are a
  two-seat electric craft of 2.8 t: about 1.7 m/s flat out, 0.8 m/s
  down or up, able to turn on the spot.
- **It trims rather than flies.** The dive control sets a rate of going
  down or up that it takes up gently; hands off, it hangs where it is.
- **Three limits it cannot be driven past:** it comes no higher than
  floating with `submersible.freeboard_m` of hull out of the water; its
  skids stop `submersible.floor_clearance_m` above the sea floor, where
  they drag and it crawls; and it goes no deeper than
  `submersible.rated_depth_m` (300 m), where it hangs. Nothing crushes
  or floods: the restrained default is a craft that refuses.
- **The hatch opens only at the surface**, at a crawl. The pilot keeps
  their breath and health inside.
- **Controls** are the ones already there: forward and back for the
  thrusters, left and right for the helm, jump to come up and crouch to
  go down, use to get in and out.
- **It is moored** in the nearest water at least 3.5 m deep, found the
  way the boat's mooring is and clear of the boat, so the same world
  always puts it in the same place.
- The status message has a new activity, `Submerged`, and the height
  above the ground it already carries is negative for a pilot: the
  depth. There is a new stand-in figure, `Submersible`. Both are in
  play messages version 7.

## Consequences

- The sea is drawn as a flat sheet with nothing under it but the floor,
  so a dive shows the sea floor and no water around the craft.
- It is not solid to anything else: the boat, swimmers and dolphins
  pass through it, as with the other craft.

## Not yet done

- No battery, no air supply, no lights, no ballast tanks to hear, no
  pressure damage and no leak. No arm or sampling gear.
- Currents and waves do not move it.
- It looks at the floor under its middle and its nose, not its stern:
  backing into a steep slope it can touch the floor before it is lifted.
- It is not kept in a saved game: after a load it is back at its mooring.
