# 1200: Trains, lifts and the rooms of a house are heard

Date: 2026-12-31. Status: accepted.

## Context

Decisions 0920 and 1080 gave a sound to what was new then. Trains and trams, halls with lifts and
flats on every storey, officers who come indoors, and moving what the map has came after them.
Some of it was silent. Some of it sounded wrong: a tram rolled on rubber tyres, a lift arrived
with the beep of a metal detector, the door of a flat was the door of a car, a step indoors
splashed after rain, somebody two storeys up was as clear as somebody in the same room, and
a house was put down with the sound of a chair.

## Decision

- **Fourteen sounds** are added to `ow-sound`, made and measured like the others.
- **Eight new kinds of noise** are said by the server, as no client could tell: `TrainDoors`,
  `TramBell`, `LiftRuns`, `LiftDoors`, `LiftBell`, `LiftAlarm`, `RoomDoor` and `Shout`. `LiftRuns`
  is said anew each second, as a winch is. Whoever rides stays on the storey they got in on until
  the lift arrives, so with somebody in it the motor is heard there, and otherwise where the
  cabin is on its way.
- **Brakes and couplings are worked out, not sent.** A client sees how fast a car on rails goes.
  One that loses speed squeals below five metres a second, one that comes to a stand lets its air
  go, and the slack of a freight train runs out car by car as it sets off, by how far each has
  gone.
- **A floor is a ground of its own.** Indoors `Underfoot` is `Floor`, on every storey and however
  wet it is outside. The halls of a pier keep the boards of its deck.
- **A floor between takes 16 dB** and the high notes from what sounds on another storey of the
  building the player is in. A hall of a landmark is one room and takes nothing. The rain on the
  roof is quieter with every storey over the ear.
- **An officer shouts** as they come in after somebody, and when they see them from nearer than
  18 m, at most every nine seconds each.
- **Frogs and bats are heard where they are drawn.** What they let hear follows from the same
  numbers as how they look: a frog calls as its throat swells and drops into the water as it
  leaps away.
- **What stands in a flat hums too.** `ow_built::machines` looks into the flats that stand open.
  A washing machine is at work three tenths of the time, by its place and the shared time. A fire
  in a fireplace needs no power. A jukebox plays one station of the radio, chosen by its place.

## Consequences

- The version of the play messages goes up, as with every new kind of noise.
- A new kind of car on rails squeals and hisses by itself if `StandIn::is_of_train` has it, and
  has slack if `is_freight_car` names it.

## Left out

Announcements in stations and trains, the ring of the rails before a train, footsteps through the
ceiling as steps of somebody and not only quieter, and officers' radios indoors.
