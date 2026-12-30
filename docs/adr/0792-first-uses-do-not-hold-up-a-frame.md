# 0792: The first use of a thing does not hold up a frame

Status: accepted.

## Context

Sounds, and the meshes of people, are made by the program itself the first time each is needed, and
kept. A breaking window took 15 ms to make the first time one broke, and the first people in sight
up to 90 ms, in the frame that showed them.

## Decision

- **Where jobs run beside the frames, a sound that is heard before it was made is made there** and
  played as soon as it is ready, unless that takes more than 0.3 s. It is usually a frame or two
  late, which nobody hears. Where there is no such place it is made in the frame as before.
- **What most people are made of is made ahead**, on another thread, while the world loads. Nothing
  is made while the store of meshes is locked, so a frame never waits for it. A page in a browser has
  no other thread for this and goes on as before.
- **The coarser copies of meshes are made with sorted lists** in place of trees, to the same result.
- **The land of wild plants is looked over for at most two cells a frame.**

## Consequences

- Captions come at once, also when their sound is late.
- Timings with the null audio adapter overstate radios about ten times: it never has anything
  waiting, so each frame makes as much as the longest frame would need.
