# 2210: Ladders, races, shots, buses and large things have sounds of their own

Date: 2027-01-02. Status: accepted.

## Context

What was built last was silent or borrowed a sound. The ladder of a fire engine turned, ran out
and came in with the winch of a helicopter, and whoever climbed it made no step. A football was
caught by the gloves of a goalkeeper, a throw in a game of catch was not heard at all, and hundreds
of runners passed a crowd that said nothing away from the line. Talking somebody down, handcuffs
and pepper spray made no sound. Every shot, of a bow, a sling or a net, was the click of a hook.
Whatever stands out of doors rang like aluminium, be it a statue, a bench or a container. Buses
opened no doors, and what cars carry did not knock.

## Decision

Records 1590, 1780, 1920 and 2110 stay the rule: what happens in a moment is told by the server,
and what goes on is worked out by each client from what it is shown.

- **The ladder says what it does**: it turns, its sections run, its pawls drop. Both that go on are
  said anew each second. A ladder that is taken in says the same, the other way round.
- **Words have answers.** Whoever is talked down lets it be with a breath, or argues, after the
  words that were said to them have ended. One of the crew talks to whoever is brought down.
- **What sounds in a bus goes with those in it.** The bell, the next stop and the reader for fares
  are told at a place as all else is, and a client whose player rides near there plays them without
  one, for a bus is thirty metres on before its voice has ended. Who stands beside the bus hears
  them where they were.
- **Many who run are one crowd of feet.** A client counts who runs near by, and from five on hears
  them together, and those along the way clap. So a fun run has the same.
- **What a shot does says how it is fired**, and not which item it is: paint pops, a net is thrown
  by a charge, pepper hisses. So the launchers of mods have sounds too.
- **Something out of doors sounds like what its name says**, in `play/server/heard_of.rs`, by lists
  of words. This is for the ear alone: what it weighs, breaks at and falls apart into is as before.
- **Large things have a sound of their own from a blow of some energy on**: what is empty within
  booms, stone falls without a ring, a frame clatters. Below that it is a knock. It follows from
  what the physics says came together, so a tower that rocks booms as often as it lands.
- **A load is heard by what it is**: what is hard knocks from walking pace on, and what is strapped
  where the wind gets at it hums from nine metres a second on.
- **A timed try ends with a sound of its own**, with a medal or without one.

## Consequences

- Thirty-five kinds of noise are new at the end of the list, so play messages change their version.
  There is room for some fifty more in the byte that they are numbered with.
- A new model for out of doors needs nothing, unless none of the words in its name says what it is
  made of: then it is of light metal.
- The medal is hung by nobody who can be seen.
- No word of the voices on a bus or at a race can be made out, as with everyone who speaks.
- Tennis, basketball and volleyball keep the ball they share.
