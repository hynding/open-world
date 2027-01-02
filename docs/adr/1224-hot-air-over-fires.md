# 1224: The air trembles over fires

Date: 2026-12-31. Status: accepted. Goes on from 0942. Extends the render port.

## Context

Hot air was drawn only near the horizon. Over a burning tree or a gas flame, where everybody
looks for it, the air stood still.

## Decision

- **`Shimmer` carries up to four plumes** of hot air: where each begins, where nothing of it is
  left, and how wide it is. The nearest come first, and one of no width is none.
- **It is the pass that is there already.** Air may waver over the ground, over fires, or both.
  Where nothing is hot the pass is not run, as before.
- **They stand over burning trees, gas flames and leaking gas** within 450 m, and lean with the
  wind. Engines that steam have none.

## Consequences

- The conformance checks set plumes, one with a width that is no number. The null renderer takes
  them and draws nothing.
- Only what is behind a plume moves, not what is before it.
- With more than four fires near, the others have none.

## Left out

Hot air behind aeroplanes and over grills, chimneys and campfires.
