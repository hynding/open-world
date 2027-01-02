# 0063: Echo is taken out by a port that is given both sides

Date: 2026-12-25. Status: accepted. Adds to 0061.

## Context

A player with loudspeakers sent everyone their own voices back. Browsers take
that out themselves. On a desktop nothing did.

## Options

- **Ask the system for a microphone without echo.** Windows, macOS and some
  Linux sound servers have one, each in its own way, and the sound library in
  use offers none of them.
- **An echo canceller inside the microphone's adapter.** It would have to know
  the audio adapter, and adapters do not know each other.
- **A port of its own**, given what was played and what was heard.

## Decision

- `EchoPort` takes a frame of each at a time and gives back what was heard
  without what was played.
- `AudioPort` can keep what goes to the loudspeakers and hand it over.
  It is asked to only while the microphone is open.
- `MicrophonePort` says whether it hears the loudspeakers, so that a browser's
  sound is not cleaned twice.
- The core keeps the two in step. Both come in uneven pieces. What was heard
  waits up to 80 ms for what was played, silence stands in for what is late,
  and what the microphone missed is dropped.
- The conformance check makes an echo in a small room. A real adapter must
  leave less than a hundredth of it, and keep a voice that speaks over it.

## Consequences

- Speech from a desktop is a few milliseconds later than it was.
- Only what the game plays is taken out. Music from another program is not.
