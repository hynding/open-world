# 1080: Caves, storms, great falls and work on cars are heard

Date: 2026-12-31. Status: accepted.

## Context

Decision 0920 gave a sound to what was new then. Caves, storm fronts with dust and heat, large
buildings that fall, traffic that fills up and breaks down, the place editor and two hundred
models came after it. Most of it was silent. Some of it sounded wrong: rain was as loud deep in
a cave as in the open, a step on its rock was a step on grass, a wing of a tower fell with the
sound of a small house, and spikes under a tyre sounded like the brakes of a bus.

## Decision

- **Twenty-one sounds** are added to `ow-sound`, made and measured like the others.
- **A cave shuts the open air out by how far in somebody is.** The terrain tile says where the
  nearest mouth is, where the cave ends and how far in a place lies (`TerrainTile::cave_near`).
  What is all around loses up to 20 dB and what sounds at a place outside up to 13 dB and its
  high notes; what is in the cave as well loses nothing. Drops fall at places of their own, more
  of them after rain, wind moans over the mouth, and the sea slams in caves without a floor.
- **Rain that is not here yet** is heard from the side it comes from, out of the same horizon of
  weather that draws it. Dust hisses with what the air carries of it, and cicadas call by trees
  on hot days.
- **A building groans when it stands on a frame that gives**, every two and a half seconds until
  a wing falls. `Noise::energy_j` of a `Creak` now says how much would come down, so no new kind
  is needed, and what falls with more than 50 MJ has a sound of its own.
- **Five new kinds of noise** are said by the server, as no client could tell: `Burst`, `Jack`,
  `Pump`, `Pours` and `Charges`. The last three are said anew each second, as a winch is.
  Steam and a starter that turns in vain come from the hood that stands open, and a flat tyre
  from the state of the player's own car.
- **Machines are found, not sent.** `ow_built::machines` lists what hums in the shops, halls and
  open homes of a tile, worked out as the tile is made. What stands on the street and what
  players have put down are added to it. The five nearest within 18 m are heard while there is
  power.
- **Whoever builds a place hears from the camera**, as with a film, and hears what they put down
  and take away.
- **What lies at its mooring has its engine off.** A seaplane that the waves lifted and the wind
  pushed about was taken for one that moves, and its propeller was heard along the whole beach. It
  is heard now once it goes faster over the water than it drifts.

## Consequences

- The version of the play messages goes up, as with every new kind of noise.
- Every new kind of ground underfoot has to be given a step in three places, which the compiler
  asks for.

## Left out

Bats, the engine of a car in traffic whose tyres are flat, a jukebox with songs, a fire in a
fireplace, and a washing machine that runs.
