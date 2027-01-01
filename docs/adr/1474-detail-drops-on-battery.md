# 1474: Detail drops while a battery is run down

Status: accepted.

## Context

The `Governor` draws more coarsely when frames take too long. A laptop that keeps up does all the
work it can and is empty soon.

## Decision

- **A `Saver` beside the governor** multiplies the error that is allowed: 1.6 times on battery, 2.4
  times when it is nearly empty, and back to 1 when it is plugged in. It eases, so nothing jumps.
- **It changes what the governor changes:** how finely ground and buildings are, and how many dots
  are drawn. Shadows go by the governor alone: they are not taken away to save.
- **On by default**, with a line in the settings. Off where detail is fixed.

## Consequences

- The frame rate is left as it is. Holding it to 30 on battery would save more and be felt more; it
  can be added if somebody asks.
- A device that does not say what it lives on is taken as plugged in.
