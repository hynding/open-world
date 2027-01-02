# 2011: Missions ring up

Status: accepted
Date: 2027-01-02

## Context

Missions began only by walking up to somebody. What follows from an earlier mission would have left
the player to search the streets for whoever had something more to say.

## Decision

- **`step call`** is a talk held on the phone, with lines and answers as in any other. As the first
  step it is how a mission is offered: some time after the last one is over, the phone rings.
- **The phone key answers.** While it rings, the line on the screen says so. Whoever does not answer
  is told of the missed call, is rung up again, and can ring back from the list of people they know.
- **It rings only where it can be heard out:** with a signal, and with nothing else open. Before a new
  mission it waits until the player is free.
- **`do message`** has somebody write to the player's phone. Messages wait their turn and for a signal.
- The times are rules, `missions.rings_*`.

## Consequences

- A call needs nobody to be near, so it can come in a vehicle, in the air or at sea.
- On a server each player is rung up by themselves. Whoever takes it on brings their group along, as
  with any mission.
- No new message goes between server and client: a call is a page of the phone.
