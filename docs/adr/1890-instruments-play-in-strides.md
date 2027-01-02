# 1890: Instruments play in strides and turn in whole numbers

Date: 2027-01-02. Status: accepted.

## Context

The music that goes with play is made while it plays. Each instrument worked out where its wave is,
how loud it is and how it dies away again for every sample, with a division, a power and two
looks into a table each. In a browser all of it is done on the one thread of the page.

## Decision

- Instruments work in strides of 64 samples. What changes slowly is worked out once for a stride.
- Where a wave is gets counted in a `u32` that is one turn when it overflows, so no remainder is
  taken.
- What dies away is multiplied by a number each time (`Dying`, as the radio does it).
- The echo of the hall goes in runs in which none of its ways comes round.
- The last step that keeps it from being too loud is a fraction that lies close to `tanh`.

## Consequences

- It costs a third to two thirds of what it did. Measured against how it was, the difference is 90 dB
  or more below the music.
- A new instrument goes by strides too. A test holds that the music is the same however much of it
  is asked for at once.
