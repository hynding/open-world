# 2153: A towering cloud is painted a few rows a frame

Date: 2027-01-02. Status: accepted.

## Context

The picture of a towering cloud is painted over several frames, ball by ball. Its last part, the light
and the rim of every pixel, was done in one frame and took 4 to 8 ms on a desktop and longer in
a page, just when somebody looked up at it.

## Decision

- The last part is done `ROWS_A_FRAME` rows at a time like the rest, and a picture is shown only when it
  is done. The noise of the rim is worked out once for a pixel and kept.

## Consequences

- The long frame at the end is gone, and the whole takes less time than before.
- The picture is the same to the bit, whichever number of rows is done in a frame: a test compares them.
