# 1140: A lost walker, a march, bees, an aeroplane in trouble and an air show

Date: 2026-12-31. Status: accepted.

## Context

The event catalogue of the plan named six things that were not built: a walker who is missing, a
protest march, an aeroplane that has to come down, an air show, a swarm of bees and a sinkhole.
The last has a record of its own, 1141.

## Decision

- **One of each at the most, and any player can take part.** `play/server/surprises` holds the
  walker, the bees, the aeroplane and the hole. Each looks once a second whether it is due where a
  player is: the walker in the hills, the bees in spring by a tree, the aeroplane by a beach. None
  comes in a scenario that brings its own events. A tool or a check has one happen by putting a
  `Surprise` in the server's world.
- **Everything has an end without a player.** After fifteen minutes a crew fetches the walker,
  through the same rescue as from a cliff. What nobody is near is taken away.
- **The walker is found by ear.** They call every eleven seconds, and the text says from which
  side, for those who do not hear it. Whoever waits on the trail says roughly how far off they
  were seen last.
- **A march is a parade with a cause.** It goes by the code of the parade (0570) with other people
  in it. The causes are about the town alone: clean water, trees, slow streets, a library that is
  open longer. None is about a party, a person or a people. A market, a concert and a film wait
  while one is on.
- **Bees go by what somebody does.** They let people pass, grow restless next to whoever stays,
  come after them, and settle. A sting never takes the last of anyone's health. Water, a vehicle
  or a building keeps them off. The ninety that fly are worked out by each client from the clock.
- **An aeroplane comes down where there is room.** The server looks along the beach, and just off
  it, for a strip that is level, free of people, trees and houses, with nothing under the way in.
  Without one, none comes. It knocks people over like a vehicle does, is solid once it stands, and
  floats for 45 s in the water. Nobody dies in it.
- **An air show is worked out from the time alone** (`ow_flight::show_pose`), like fireworks, so
  that the server sends one bit. Where it is flown is the application's to say.

## Consequences

- The version of the play messages goes up to 106 for nine new figures, two kinds of noise and that
  bit.
- A check or a script that counts on the market on a Sunday around noon sets `march.enabled` to 0.

## Left out

Burning buildings and wildfire, which wait for Steve. Police and traffic control at a march, a dog
that searches for a walker, and hives that are kept.
