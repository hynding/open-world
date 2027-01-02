# 0740: First steps are the player's own, and done by doing them

Status: accepted. Builds on 0642.
Date: 2026-12-30

## Context

The plan asks for short prompts on the first use of each mode and a place to practise. There
were hints, a line of controls per mode, and three lessons, scenarios that only the command
line reached. A new player was put on the ground with four controls and nothing that said how
to look around, that there was a menu, or what there was to do. A lesson takes the world over:
it has its own start, cannot run where others play, and is lost when it is left.

## Decision

- `FirstSteps` is an ordered list of fourteen things to try: look, walk, run, jump, drive, get
  out, open the menu and the map, take a picture, swim, go on a ride, fly, buy something and
  take the phone out. One is asked for at a time, where the task of a scenario stands.
- The client watches what the player does, from what the server already says of them. Nothing
  is sent, saved with a game or put into a recording, so no format changes. They work the same
  on a server, with a friend and alone.
- A step is done by doing it, at any time. What was done before it was asked for is not asked
  for. The words name the player's own controls, on keys, buttons or a touch screen.
- What is done is kept with the player's settings: it is theirs, and not the world's. "Set
  everything back" leaves it alone.
- Nothing waits for them. One can be left out, all can be stopped and taken up again, and a
  mission or a challenge has the screen while it lasts.
- Where a step is somewhere else, the way there is drawn as to any place. The host says where
  (`Newcomers`); a shop far from there is the nearest one.

## Consequences

- The narrator reads each step aloud as it reads a task, and the hints on foot keep quiet
  while there is one.
- A new step is an entry of `FirstStep`: its words, how much is enough and what counts as it.
  Its words go into every phrase book, which a test holds.
- The lessons stay for whoever wants to train one thing.
