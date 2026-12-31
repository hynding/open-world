# 0920: What came after the sixteen sounds is heard too

Date: 2026-12-30. Status: accepted.

## Context

Decision 0680 gave a sound to what was new then. Trailers, tow trucks, dirt bikes,
kayaks, rescues, road blocks, mudflows, crabs, the phone's camera and pets came after it.
Some took a sound that was there already: garages, taps, alarms, an axe, cover. The rest
was silent, or sounded like something else, as a pet parrot did like an owl by night.

## Decision

- **Fourteen sounds** are added to `ow-sound`, made and measured like the others: a dirt
  bike, a paddle, a hitch, a winch, mud, a call for help, a police radio, a doorbell, a
  camera, a phone that shakes, a crab, a cat that purrs, a parrot, and something crisp
  being eaten.
- **From what is shown**, as before: the engine of a dirt bike, the strokes of a paddle by
  the way that was gone, the mud while its figure grows, a swimmer in trouble, a police car
  that stands with its lights on, a parrot by its colours, and the bed of a trailer. A
  trailer is no car with a radio any more. Rain that runs along the kerbs is a small creek.
- **Said by the server** are seven kinds of noise that no client could work out: `Clank`,
  `Winch`, `DoorBell`, `Buzz`, `Help`, `Purr` and `Crunch`. Somebody stuck on a cliff
  climbs like any player who rests there, so the server says who calls.
- **A winch is said anew each second** for as long as it turns. Each of its sounds is a
  quarter of a second longer, with soft ends, so that it goes on without a gap. Nothing has
  to be sent when it stops.
- A lifeguard who sets out blows the whistle.

## Consequences

- The version of the play messages goes up, as with every new kind of noise.
- A winch whose message is lost has a gap of a second.

## Left out

The jet of an octopus, a rabbit, the catch of a pet carrier, and a dog that is stroked.
