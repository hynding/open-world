# 0480: A mod is one text file that the server lays over the world

Status: accepted
Date: 2026-12-29

## Context

The plan (tools, modding and extensibility) wants people to add content without a change to the
program. Rules, items, scenarios, scripts and landmarks made of pieces were all there, each read from
its own text or built by code of ours. Play is on the server, and clients draw what they are sent.

## Decision

- `ow-mods` reads a mod: a name, title, version, the version of the format it was written for, the
  mods it needs, what its script may change, and any of rules, items, models, places and one script.
  It is one text file, so it can be read before it is used, sent, put in a recording and kept in git.
- A model is the pieces landmarks are made of. A place is a landmark whose foot is the height of the
  ground, known once a tile is. So what a mod puts up is solid, casts shadows, lights at night and
  breaks by what it is made of with nothing new. They stand after the world's own landmarks, so the
  numbers damage is kept under stay the same.
- Mods are ordered by what they need, then as given. Rules go: presets, mods, the person's, the
  scenario's. Items of a mod replace those of the same name. Where two mods set the same thing the
  later has its way and the log says so.
- One that cannot be used, for it needs what is not there or there is no room, is left out with a
  reason and the world goes on.
- The server tells each player of the models and places in a message of its own (`Modded`, version 1),
  as the mod's own text, and later how high each foot is. Rules, items and scripts stay on the server.
- A recording (format 6) holds the text of its mods and lays them down again.
- What someone carries that no catalogue knows is kept out of sight and saved again, so that a game
  can be opened once without a mod and lose nothing.

## Consequences

- Nobody who joins installs anything, and a browser plays a modded server as it does any other.
- New meshes, pictures and sounds cannot come with a mod: they are bytes for a decoder, and need a
  package, a size to load by and a check of their own.
- What a mod kept for its players is not saved with a game, and a mod's places cannot take the place
  of the map's buildings.
