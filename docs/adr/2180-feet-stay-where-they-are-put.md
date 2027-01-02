# 2180: Feet stay where they are put

Status: accepted, 2027-01-02

## Context

Legs were swung by a sine of the way gone. The feet of somebody who turned, went aside or
stopped slid on the ground, and on stairs and slopes they were in it or over it. Animals had
the same fault. The town tells only where a body is and which way it faces.

## Options

1. Blend more swings of the legs: still nothing that holds a foot.
2. Recorded movements from an animation library: needs data for every body and animal, and
   its feet slide as soon as the speed is another.
3. Plan the places of the feet in the world, and let knees and hips follow from them.

## Decision

The third. `gait.rs` plans feet for any number of legs: a foot is put down ahead, stays there
until the body has gone over it, and is then carried to the next place. Whoever stands takes
short steps only when a foot has strayed too far. `body/feet.rs` adds what belongs to people
(the sole rolls from heel to toes, the hips go up, down and over the foot that stands), and
`beasts/paces.rs` what belongs to animals on four legs. A jump or a fall lifts the feet.

All of it is worked out where it is drawn. The server, recordings, saves and messages know
nothing of it.

## Consequences

- A new way to go about on foot has to be named in `is_afoot`, or its legs swing as before.
- Checks in `body/people/afoot.rs` measure how far a foot slides and how well it meets the
  ground. A change of stride, speed or pose has to keep to them.
- Somebody who is far off is drawn as before.
