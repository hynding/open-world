# 1131: Stands are part of a landmark, and only what moves in them is sent

Date: 2026-12-31. Status: accepted.

## Context

A stall or a machine stands still but for a few small parts. Sending all of it to every player
would cost many times what the game itself does.

## Decision

- **A landmark says where its games are** (`LandmarkModel::games`, each a `GameSpot`). The stands
  are pieces of the landmark like any other: drawn, solid, lit at night, and broken where the
  landmark can be. `GameSpot::pieces` gives them.
- **The server sets a game up while a player is within 50 m**, with entities only for what moves,
  for the screen, for whoever minds the stall, and for somebody of the town who plays.
- **A screen is an appearance** (`Appearance::Screen`): 20 by 14 cells of 16 colours in 140 bytes,
  sent when it changes, and drawn as light of its own. Any player who looks on sees the same game.
- **A player at a game is held where they stand**, and their view goes to the eyes of whoever
  plays: `PlayerStatus::close_up` says where these are, and whether the view may turn, as it does
  to take aim. A small cross then shows where a throw goes.
- **Somebody of the town makes room** when a player comes near, looks on, and takes their place
  again once nobody is about. While they finish, the player is told to wait.
- **The camera stays in the hall of a landmark with the player**, rather than in its doorway, and
  loose things that the game strews about are put neither in such a hall nor before a stand.

## Consequences

- The format of play messages changes: an appearance, an activity and a part of a player's status.
- Without power the machines are dark and nobody can begin. The stalls go on.
- A stand that something has broken off cannot be played at.

## Left out

Two players in one game, a list of best scores that is kept, and stands that mods put up.
