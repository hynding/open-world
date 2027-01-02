# 1780: Bars, quarters and machines are heard by what is seen of them

Date: 2027-01-01. Status: accepted.

## Context

Nights out, deliveries, quarters that lose their supplies, gardens, lifting balloons, working
machines and directed junctions came without sounds of their own, or borrowed some that were made
for other things: a limb fell as a breaking plank, and seeds were sown with a spade.

## Decision

Record 1590 stays the rule: what happens in a moment is told by the server, and what goes on is
worked out by each client from what it is shown.

- **A bar is open while its jukebox stands there.** Its glasses are as loud as its guests are many,
  its dance floor as loud as those who dance, and a laugh comes from one of them at a time that
  follows from the shared clock, so that everybody near by hears the same one.
- **A truck cools its goods** while boxes stand beside it.
- **A quarter winds down and up** for each player as their own status says that the power went or came
  back, and only if they stayed in the same quarter: nobody hears a fuse by crossing a street.
- **A fault is heard where it is** until somebody is at work on it: sparks every four seconds, and
  water each second. That leads a player to what there is to mend.
- **A generator of a mission runs while it stands up straight**, as it leans over while it is broken.
  No word of its state is sent.
- **A crane warns** as it takes up a load on its line, whoever works it.
- **Whoever directs a junction whistles** each time they begin to hold a street.

## Consequences

- Fourteen kinds of noise are new at the end of the list, so play messages change their version.
- `NoiseKind::is_spoken` says which are voices. Each is played as high as whoever stands there speaks,
  and the world's own music makes way for it.
- A bar whose jukebox found no room is silent.
