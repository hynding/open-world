# 2010: Missions ask how earlier ones went

Status: accepted
Date: 2027-01-02

## Context

A mission knew nothing of any other. What was kept of one that was over was its ending, to list it.
So there was no story longer than one mission, and nobody in a second one could be somebody the
player had met.

## Decision

- **A fact** is the name of a mission, which has been done, or that and `/` and the name of an ending
  or of something noted in it. What was noted is kept with the ending, in saves too.
- **`after`** offers a mission only once facts hold: any one of a line, and all of the lines.
- **`need done` and `need not-done`** ask for one in a line, an answer, another way or an event.
- **`story`** names what missions belong to. Whoever has the same word in the casts of two missions
  of a story is the same person, with their looks and what they think of the player.
- **What counts is the last time.** A mission that is done again changes what later ones go by.
- **Friends** go by what whoever took the mission on did before.
- **`supposing`** and the same for a mission that is tried alone take facts to hold that nobody
  brought about, so that one in the middle of a story can be tried.
- **`story_problems`** looks over a set of missions: that what is asked about exists, and that a player
  can come to every mission, line, answer and ending in some order of play.

## Consequences

- A story needs no file of its own. It is there in the missions, and a mod or a player can go on from
  one that ships.
- There is no state of a story beside the missions. What should be remembered is an ending or a note
  of some mission.
- Saves take format 55 until the build branch gives a number. Older ones are read, with no notes.
