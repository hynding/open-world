# 1701: A waterspout is told once and worked out by everybody

Date: 2027-01-01. Status: accepted.

## Context

A waterspout is seen from kilometres away, moves all the time, and pulls at boats, aircraft and
swimmers. Each of these is moved by the server and ahead of it by the player's own client.

## Decision

- **A `Spout`** says where and when one began, how it goes, how wide and how high it is and when it
  came ashore. Where it is, how far it has come down and what it does to the air and the sea follow
  from that and the clock of play. It is in each player's status, and no entity moves.
- **The air** round it is a part of the weather of a place, `Weather::swirl`, which aircraft,
  parachutes, sails and wings ask already. **The sea** round it is a part of the current that carries
  boats, swimmers and what is adrift. Neither needed a rule of its own in any craft.
- **Its middle** turns a boat round and batters it, throws the rider off a light craft and throws a
  swimmer up out of the sea. Loose things and cars near it are pulled along by the wind.
- **Storms and showers make them**, by `waterspouts.an_hour`, over deep enough water some way out from
  a player by the sea. Everybody within 6 km is warned with its distance and direction, and again when
  it comes close. Scripts, scenarios and missions that players make can ask for one.
- **Over land** it has nothing to feed on and comes apart within 14 s.

## Consequences

- Play messages change their version. Saves do not hold a waterspout.
- One that stands at sea does not harm buildings or people on the shore. There are no tornadoes.
- At most three are there at once.
