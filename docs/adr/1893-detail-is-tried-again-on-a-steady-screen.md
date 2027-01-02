# 1893: Detail is tried again on a screen that waits for its next picture

Date: 2027-01-02. Status: accepted.

## Context

The governor makes detail coarser when frames are slow, and finer when they take less than four
fifths of what they may. A screen of 60 pictures a second never has frames that quick: they wait for
the next picture. So detail that was taken away while a place loaded did not come back.

## Decision

- After 8 seconds of frames on target, detail is made one small step finer.
- If frames then turn slow, it goes back, and the next try waits twice as long, up to 256 s.
- When a step that was once too much holds, the wait is 8 s again: there is less to draw here.

## Consequences

- At worst a slow moment comes every few minutes, and ever more rarely in the same place.
- With detail fixed (`--fixed-detail`), or where nothing was taken away, nothing changes.
