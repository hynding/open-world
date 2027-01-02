# 0327: Cabs come along the roads and drive

Date: 2026-12-29. Status: accepted.

## Context

A cab called by phone was a wait of six seconds and then being somewhere else. The feature list
asks for taxis that are ridden.

## Decision

- A called cab is a car in traffic with an errand, as an ambulance is, but without a siren: it
  stops at red lights and waits behind others. It sets out of sight and stops by the player.
- Its doors are those of a carrier, like a bus: whoever called it pays as they get in, and
  whoever gets in with them rides free.
- Only the roads round the players are known, so it goes to the end of the lane that leads best
  towards the place, and looks again before it gets there. Near the place it makes for the road
  beside it.
- E has it pull over. The push key ends the ride at the other end at once, as before. Where no
  road leads to the player, or it makes no headway for two and a half minutes, that happens by
  itself. The rule `cab.drives` at 0 has every ride go that way.
- It is drawn as a car painted yellow. A sign on its roof needs a stand-in of its own and with it
  a new version of the play messages, and is left for a change that needs one anyway.

## Consequences

- A ride takes as long as the drive does.
- The way is not the shortest: it may go into a street that leads nowhere and turn out again.
