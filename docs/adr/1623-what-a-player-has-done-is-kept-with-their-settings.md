# 1623: What a player has done is kept with their settings

Status: accepted
Date: 2027-01-01

## Context

Nothing told a player how far they had come over all the time they have played.

## Decision

- The client counts from what the server says of the player: distances by foot, road, water and air,
  the best speed and height, pay, challenges and ways of getting about. Nothing new is sent.
- It is kept with the settings, as the first steps are, so it belongs to the player and not to a world
  or a server. It is stored once a minute and when the menu opens, and is not lost when settings are
  put back.
- Nine milestones of three steps each are worked out from the totals and are not stored.
- Going back to an earlier saved game is no pay, and somebody else who is watched does not count.

## Consequences

- What was done in the last minute before the game is ended by force is lost.
- Nobody else sees the page, and the server cannot vouch for it.
