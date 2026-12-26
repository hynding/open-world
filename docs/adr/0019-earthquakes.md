# 0019: Earthquakes

Status: accepted, 2026-12-19.

## Context

The roadmap puts what-if events in phase 5, a moderate earthquake first
among them. Walls can already come down in sections, people can lose
their footing and run, and damage is kept in the damage book and in a
saved game. Nothing moved the ground.

## Decision

- **An earthquake is a magnitude and a depth** (`ow_destruction::Quake`,
  rules under `quake`). It starts straight below the players, so
  everything loaded is taken to be the same distance from it.
- **How fast the ground moves** comes from an attenuation of the usual
  form, with constants chosen so that a magnitude 6.7 at 10 km gives
  about 0.5 m/s and a magnitude 5 about 0.03 m/s. **How long** grows
  with magnitude: about 5 s at 5, 16 s at 6.7, 40 s at 8. The shaking
  swells over the first quarter of that time and dies away.
- **Walls give way by chance.** The share of wall sections of one kind
  that fail at a ground speed is a single curve per kind
  (`share_failing`): half of masonry sections at
  `quake.masonry_half_m_s` (2.5), half of timber at
  `quake.timber_half_m_s` (4.0). At magnitude 6.7 that is about one
  masonry building in nine losing a section and under one timber
  building in a hundred. Which ones is drawn from the session's seed,
  the building and the count of earthquakes so far, so it is the same
  every time. A section that goes is written in the damage book like a
  hole knocked by a car; near a player it comes down as rubble, up to
  ten sections an earthquake.
- **People**: ground faster than `quake.throws_people_m_s` (0.8) throws
  everyone on their feet down, players on foot among them; they get up
  as after any fall and nobody is hurt. Slower ground that is still
  faster than `quake.frightens_m_s` (0.1) sets people running.
- **The player is told** when it starts and stops, the status carries
  the ground's speed (`PlayerStatus::shaking_m_s`, play messages
  version 7), and the viewer moves the view up and down by about what
  ground moving that fast travels.
- **How one is started**: a script's `quake(magnitude)`, a `Shake`
  resource put in the server's world by a tool or a check, or
  `PlayServer::start_quake`. `quake.enabled 0` refuses them all.
- A `QuakeWatch` resource tells checks and tools what happened.

## Consequences

- The numbers are of the right size and are not a hazard model. The
  attenuation is not a published relation, soil and basin effects are
  left out, and the fragility ignores a building's age, height and
  shape beyond the timber or masonry guess of decision 0015.
- An earthquake's damage is in a saved game; an earthquake in progress
  is not, and nor is the count that seeds the next one.

## Not yet done

- Only walls give way. No building falls, no roof, chimney or window
  goes, nothing inside a shop moves, no tree or pole comes down, no
  road cracks, no landslide, no fire follows and no wave.
- Vehicles are not moved, and a driver feels nothing but the view.
- People only fall or run: nobody shelters, nobody is hurt, and no
  help comes.
- No sound.

## Addition, 2026-12-26

At magnitude 6.7 few walls fall, and a player could walk a whole street after it
and see nothing broken. The large windows of shops go long before the walls:
half of them at 0.7 m/s (`quake.glass_half_m_s`), which is some three in ten at
that magnitude. They break as they do under a thrown ball, stay broken in the
save, and nobody is blamed.

Aftershocks follow an earthquake by themselves, each an earthquake of its own.
How many comes from the relation of Gutenberg and Richter, with the largest
about `quake.aftershock_below` (1.2) magnitudes under the earthquake, and only
those of `quake.aftershock_least` (4.6) and more are counted: about eight after a
magnitude 6.7. They grow rarer with time as Omori found, within half an hour of
play where nature takes weeks (`quake.aftershocks_over_s`). They are not saved,
and another earthquake that is asked for ends those still to come.
