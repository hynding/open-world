# 0401: Townspeople ride the rides

Status: accepted
Date: 2026-12-29

## Context

Only players ever sat on the pier's rides, so a busy pier had empty trains going round.

## Decision

- A ride can have a way: the points its line of people stands along, from the end to the door.
  `Ride::townspeople` works out who sits where, who waits, who walks up and who walks off, from the
  play time, the ride's run and a salt.
- Which seats are theirs is worked out in the same way by the server, which gives a player none of
  those.
- The client shows them with the figures it has for everybody, from the same words a person on the
  street comes in. They are not sent and the server has no body for them.
- How many there are follows the hour: none at night, and more as the
  morning goes on.

## Consequences

- They cost no messages, and every client sees the same people.
- They cannot be pushed, talked to or hurt, and somebody in the line does not step aside.
- When a ride is broken or without power nobody lines up for it.
- The big wheel is not one of these rides: who sits in it is the server's (1110).
