# 0582: The model and audio ports hold a stranger's file to limits

Status: accepted
Date: 2026-12-30

## Context

The model port was there from the start with a null adapter alone, and its limits were on corners and
the size of a picture. The audio port decoded any file to its end: 100 KiB of Ogg Vorbis can hold an
hour of silence, which is 1.4 GB once decoded.

## Decision

- `ModelLimits` counts textures, materials, nodes and indices as well, of what comes out and not of
  what the file holds: a mesh drawn by a thousand nodes counts a thousand times. An adapter looks at
  each before it makes room.
- `ModelPort` is shared between threads, so that a model is decoded in a job.
- `AudioPort::load_sound_within` refuses a sound that goes on for longer than it is told, and decodes
  no more than that. `load_sound` is the same with ten minutes.
- The conformance checks give every model adapter files that say what is not so, and 3,000 spoiled
  copies of a good one. They must come to an error or to a model within the limits, and never stop
  the program: in a browser there is nothing to catch it.

## Consequences

- The first adapter for glTF was written against these. They found that the library it uses
  stops the program over one kind of broken file (open-world-earth 0380).
