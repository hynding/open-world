# 0100: Sounds are made from arithmetic, in the core

Date: 2026-12-25. Status: accepted.

## Context

The client had five sounds, made of a few sine waves each. Measured, the car's
engine was an octave too low for any small speaker, and nothing had a place or
a real loudness. The plan counts on about 3,000 recordings (audio plan). Each
needs a licence we have checked and someone to listen to it, and we have
neither yet.

## Decision

- A core crate, `ow-sound`, makes 91 sounds from tones, noise and filters:
  steps, engines, weather, sea, animals, voices without words, what breaks and
  strikes by material, rides. It needs `ow-math`, `ow-wire` and
  `ow-destruction`, and stands after the last of them in `ci/layers.txt`.
- Each sound says how loud the real thing is a metre away, in decibels, and
  at what speed it was made, so that whoever plays it can work out what is left
  of it at a distance.
- Each sound also says what it should be like: how its power is spread over
  pitch, how long it lasts, whether it goes round without a seam. A test
  measures every one of them against that.
- `Ear` turns decibels into a gain. It gets used to the loudest thing about,
  as an ear does, so that a storm drowns footsteps and a quiet night does not.
  `EarRules::night` brings loud and quiet closer together.
- Sounds are made when they are first wanted. All of them take 0.6 s.
  `cargo run --release -p ow-sound --example sounds -- FOLDER` writes them out.

## Consequences

- No licences, no downloads, and the same sounds in every build.
- They are recognisable, not real. A recording can take the place of any of
  them later: only the recipe changes. Voices would gain the most.
- What a measurement can show has been checked. Whether they please has not:
  nobody has listened yet.
