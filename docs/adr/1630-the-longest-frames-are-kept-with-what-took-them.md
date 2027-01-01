# 1630: The longest frames are kept with what took them

Date: 2027-01-01. Status: accepted. Adds to 1470.

## Context

The speed record says how long the middle frame and the slowest hundredth take, and how long each
system takes at most. It did not say which systems were slow in the same frame, so nobody could
tell what a hitch was made of.

## Decision

- `ow-speed` keeps the twelve longest frames of a run: when each was, how long it took, and the six
  spans that took the most of it. A span counts only what is not in a span within it.
- A record lists them after its end, as remarks that no reader needs. Records of earlier versions
  are still read, and the format has the same number.
- `--timings` prints them last.

## Consequences

- A hitch can be named from one run on any machine, without a profiler.
- Work outside all spans is counted under the name of whoever runs the frame.
