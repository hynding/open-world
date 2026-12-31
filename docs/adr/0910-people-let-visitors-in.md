# 0910: People answer their doors and let visitors in

Date: 2026-12-30. Status: accepted.

## Context

Every house and flat but a player's own was shut. Homes have rooms, furniture, doors and taps
since 0832, all made from the footprint of the building, but only their buyer saw them.

## Decision

- **Any front door that is drawn has a bell.** The list at the door offers it beside the
  price. Who lives there, who is in at that hour of that day, who is asleep and who opens
  follow from numbers (`ow_agents::VisitRules`, `visits.*`), so every machine finds the same.
- **Whoever opens decides.** A friend and somebody hurt are always let in. Strangers are let in
  by the friendlier ones, and by all when it rains, but not late in the evening. Nobody opens
  to somebody they know for harm, or whom the police look for.
- **People are at home as `Person`s**, with what they do as one more `Music`. So blows, falls,
  talk, memory and fear are those of the street. They walk between the couch, the kitchen and
  the bookcase by ways worked out from the furniture (`ow_built::home_inside`), or lie in bed.
- **A guest is a guest for a while.** They can talk, and have something to drink once, which
  gives back breath and some health. After `visits.stays_s` they are asked to go, and have
  `visits.goes_within_s` for it. A friend may stay three times as long.
- **A home is open only while somebody is near**, and only `visits.most_open` are at once: the
  walls and rooms of an open house are remade as a mesh of about 1 MB.

## Consequences

- No message, save, recording or tile changes. The door is the bit of the building's record that a
  bought house uses. A home that is open when the game is saved is shut again in the save's
  world once nobody is near.
- The people and the rooms are invented. Nothing says who really lives anywhere.
- A house that is bought while its people are in has them walk out of it.

## Left out

Visits to those upstairs in larger buildings, invitations, and people who come to visit a
player. Garages of other people's houses stay shut.
