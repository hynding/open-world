# 1680: Anything in play is looked at and changed by lines

Status: accepted
Date: 2027-01-01

## Context

The plan asks for a debug console and inspectors: inspect and change any entity, port and
budget while the game runs. Until now one could count things on the speed page and change
rules at the start, but not point at one person or car and ask what it is doing and why, nor
change it. It has to work on a shared server, where only those who run it may change the
world, in a browser, and in a recording that is played back. It may cost nothing while it is
closed.

## Options

1. An editor over the entity store, as engines have: every component of an entity as a table
   of numbers. It would show everything, but the numbers say nothing of why, a person of the
   town is not one entity, and trees and buildings are none at all.
2. A panel for each kind of thing, with its own messages for each button.
3. One way to name a thing, one page of words told of it, and one language of lines that
   change things, which buttons and typing share.

## Decision

The third.

- **`ow-inspect`** is a new core crate under `ow-session`. It has the names of things
  (`Subject`), the page that is told (`Readout`: what it is, what it is doing, why, facts, and
  changes that are offered), the lines (`Command::parse`, with help and hints), and the
  rules (`inspect.looks`, `inspect.reach_m`, `inspect.changes`).
- **The client says where its player looks and passes lines on.** The server finds what is
  there, with the shapes it knows, and answers with a page. A choice in the list is a line too:
  the page says which. So there is one way to change the world, and one place that checks it.
- **The server decides who may.** Everybody may look at what is in plain sight within the
  reach, unless the rule is off, and is not told what is private to another player. To see
  what is hidden, to list, and to change, one has to play alone, host, or be a moderator.
  Each change is written to the log with who gave it.
- **Each part of play tells of its own things.** `told()` and `tells_of_…` stand beside the code
  that decides (people, traffic, animals, damage), so that the reasons are those that are in
  force and not guessed from outside.
- **A change uses what play has.** A car runs dry, a tree is felled and a hydrant breaks as
  they do in play. What has no such way is left out, as setting fire to a building is.
- **Rules change while the world runs** where a model reads them as it goes. Those that are
  read once, when a world begins, say so. A test goes through every rule.
- **Recordings hold the lines** that changed something, with what they were about (format
  10). Playing back gives them again at the same tick. A timed run in a world somebody had a
  hand in is on another course from there on.
- **Some lines never leave the device:** to hold a world of one's own, step it, set its pace, and the
  budgets of the map's memory, shadows and frames. A world that is held goes on for
  one tick when something new is asked of the server, which answers in that tick.

## Consequences

- A parked car is no car of its own until somebody wants it. To change one wakes it first, as
  getting into it does.
- What is told is written in English, as the log is. The list, the changes and the keys are
  translated.
- A new kind of thing in play adds its telling beside itself, and is otherwise told of as
  "something", with its size.
- A new rule set has to be added to `have_taken` or to those that are read once, or the test
  fails.
- While nobody looks, the server tests two empty lists a tick and the client one key a frame.
