# 0196: Fire engines come to burning trees

Date: 2026-12-26. Status: accepted.

## Context

Ambulances (0187) and police cars (0188) come when they are wanted. A tree that
burnt was left to burn, and could pass its fire on, with nobody taking any notice.

## Decision

- `BrigadeRules` in `ow-destruction` says when a fire is reported, how far the hoses
  reach and how long a tree takes to put out.
- The engine is one more service of the traffic's emergencies: it takes the shortest
  way, others pull over for it, and it hands back to traffic when it is done. It may
  stop farther from what it came for than an ambulance, as far as its hoses reach.
- The crew are the medics' figures with another task. Each goes to the nearest
  burning tree the other is not at. A tree is out when its condition in the damage
  record no longer says it burns, so every client sees it as it does one that rain
  put out.
- `StandIn::Hosing` is a pose. The client draws the water from it, as it draws a
  whale's breath, so none of it is sent. Play messages are version 41.

## Consequences

- Two hoses keep up with a few trees and not with a hillside in a dry wind. Fires
  beyond the reach of a road are left to burn.
- Buildings do not burn, and the brush fire of the Palisades is not part of this:
  both wait for Steve's word.
