# 1201: Arcade machines, school bells and movers are heard

Date: 2026-12-31. Status: accepted.

## Context

The games on the pier, the school run and people who move house came together with the sounds of
decision 1200. Most of a game was heard already. Its machines stood silent until somebody played,
a ball was heard only as it dropped, a school had cars before it and no bell, and boxes were put
down without a sound. A parent's car that stopped before a school hissed like a bus, for whatever
stood at a stop was taken for one.

## Decision

- **Three sounds** are added to `ow-sound`: a tune of an arcade machine, a ball that rolls up a
  lane, and a school bell.
- **An arcade machine plays its tune** every 45 seconds while its screen is lit. That is worked
  out by each client from the shared time and the machine's number, so nothing is sent, and a hall
  of them does not play as one. In a power cut they fall silent.
- **`BallRolls` and `SchoolBell` are said by the server.** The bell rings lessons in and out at the
  hours `school.first_bell_hour` and `school.last_bell_hour`, by the sun's time like the school run,
  on the days there is one. It hangs over the gate, the only place the server knows of a school. It
  does not ring when the clock is put on past it.
- **A box put down** is wood struck on the ground, and needs no kind of its own.
- **Only what has stops of its own has air brakes.** A car before a school is heard by its door.

## Left out

Breaks between lessons, a beekeeper's smoker, and a loudspeaker at the air show.
