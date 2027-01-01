# 1450: A mission is made in the game, sheet by sheet

Date: 2027-01-01. Status: accepted. Builds on 0450 and 0600.

## Context

Players could lay out timed courses (0450), but a mission with people, talks and
several endings (0600) had to be written by hand, with coordinates.

## Decision

- **The maker of challenges makes missions too.** Both stand in the same list
  on the same key, are kept in the same folder, passed on as the same files and
  shared on a server in the same way. What is made is a scenario file like those
  that ship, so what is made in the game can be gone on with by hand.
- **Whoever makes one goes there**, as with a challenge. A person, a thing or a
  vehicle is put down before the player, and a place is where they stand. What
  has been placed is shown in the world while it is made.
- **It is one numbered list after another**: scenes, people and things, weather
  and events, endings. Each has a line for what it says now, and choosing the
  line changes it. Gamepads, touch screens, larger text and reading aloud need
  nothing of their own, and no sheet has more lines than a telephone shows.
- **The rules of a mission are kept by a draft in the core** (`MissionDraft`).
  Each change leaves it well formed or is refused with the reason in plain
  words: a talk always has an answer that anybody can give, and nobody is taken
  out while a scene is about them. What is only unfinished, such as an ending
  that nothing leads to, is told when it is tried or shared and not before.
- **Any scene can be tried from.** What was done by then is done, so that the
  end of a long mission is not an hour away from being seen.
- **It is shared once its maker has come to one of its endings.** Changing what
  happens in it takes that back.

## Consequences

- A script and rules of its own stay for files written by hand, which the world
  is started with.
- There is no list of what leads where beyond the line of each scene. Forty
  scenes, which is the most, are a lot to hold in mind.
