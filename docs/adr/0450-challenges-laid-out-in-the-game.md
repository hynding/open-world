# 0450: A challenge is laid out by going where it leads

Date: 2026-12-29. Status: accepted. Builds on 0110 and 0410.

## Context

Challenges are scenario files (0110) that somebody writes with coordinates in
an editor. Players of a browser or a gamepad have neither.

## Decision

- **Whoever makes one goes there.** They put the start line down where they
  stand and then each place where they are, on foot, at the wheel, in the air or
  on the roof of a building. There is no map editor and no free camera: what
  they could reach, others can.
- **The result is a scenario file like any other**, of the kinds of step that
  were there before. The format gained three lines for it: who made it
  (`author`), the time its maker finished it in (`tried`), and how high a start
  or a vehicle stands where there are several storeys (`on HEIGHT`).
- **Players begin a little way behind the start line**, on the way the maker
  came by and facing along it, so that the clock runs once they set off.
- **Medals come from a time.** Until the maker finishes it that is an estimate
  from the distance and the vehicle; afterwards it is their own best, with a
  little to spare. They can give more or less time by hand, and silver, bronze
  and the limit follow in fixed proportions.
- **It is shared only once its maker has finished it**, so that nobody passes
  on what cannot be done. Changing the course takes that back; changing its name
  or its medals does not.
- **Everything stands in one list** on the key that opened the runs before (U),
  as numbered lines like the other lists, so that gamepads, touch screens,
  larger text and reading aloud work as they do there.
- **Challenges are kept by the client beside its runs**, each a file of its
  own, 60 at the most.

## Consequences

- A course is places in order, with one vehicle or none. Presents, shops, rules
  and scripts are still for files written by hand, which can be played but not
  changed in the game.
- What a run is measured against is the course alone. Title, author and medals
  no longer count, so runs of the challenges that ship, kept before this, do not
  match any more and are made anew.
