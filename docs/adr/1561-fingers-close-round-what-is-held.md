# 1561: Fingers bend, and close round what is held

Date: 2027-01-01. Status: accepted.

## Context

Hands had straight fingers whatever they did. A bat or an umbrella went through a flat hand.

## Decision

- A hand is straight, loose or closed (`body/hand.rs`). It is a mesh for each, made when somebody
  close by first needs it, and the left one is the right one in a mirror. No bones are added.
- A closed hand leaves room for a handle 2.8 cm thick through the middle of the hand, which is where
  everything held is put already. Whoever holds something has the right hand closed, and whoever
  rides, paddles, climbs a ladder or carries a sign has both.
- From 18 m on all hands are straight, so a crowd needs no more meshes than before.
- Both halves of a trouser leg are as wide as each other, and a forearm goes over into its hand.

## Consequences

Taking something in hand draws that person afresh once, as an umbrella did already. Something much
thicker than a handle still goes into the fingers.
