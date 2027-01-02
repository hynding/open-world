# 2152: The net of streets is learnt tile by tile

Date: 2027-01-02. Status: accepted.

## Context

Drivers find their way in a net of all lanes that are held. Whenever a tile came or went, the whole net
was worked out again: what begins at the end of every lane, and which of those may be taken. With 64
players about, tiles come nearly all the time, and each made a step of the server 50 ms longer.

## Decision

- `Journeys::learn` keeps what leads on from a lane as long as none of it has gone and no lane of a
  new tile begins by its end. Lanes only get new numbers.
- A lane keeps how high it begins and ends and the direction it ends in, which were measured along
  its line each time.
- The net is made wholly anew when the rule for turning round changes.

## Consequences

- A test takes tiles in and out at random and compares the net with one learnt at once: they are
  equal, with the places drivers go to and the order these are looked at.
- Whatever else decides where a lane leads has to be the same for as long as its tile is held, or has
  to be compared as the rule for turning round is.
