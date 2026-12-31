# 0942: The render port draws hot air

Date: 2026-12-30. Status: accepted.

## Context

Over ground heated by the sun, far things waver and the road shows the sky. Nothing that
can be spawned in a scene does this: it bends what is behind it.

## Decision

- **`EnvironmentDesc` has an optional `Shimmer`**: how much the air wavers, how much of the
  sky distant ground shows, which way is up, and the time that moves it. The way up is
  given since the world's axes are those of the whole Earth.
- **An adapter bends only what is near the horizon and far off**, by at most a sixth of a
  degree. One that cannot leaves it out; the null adapter draws nothing as ever.
- **How hot the ground is follows from the weather and the sun** (`Weather::wavers`): from
  20 degrees on, the most at 32, less under cloud and in wind, none on wet ground, and
  less the farther the eye is over the ground. Over the sea there is none.

## Consequences

- The port changes; both renderers and the conformance checks know the new field.
- It is `None` on most days, and then costs nothing.

## Left out

Hot air over fires, engines and roofs.
