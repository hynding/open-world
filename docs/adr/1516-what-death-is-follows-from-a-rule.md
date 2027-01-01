# 1516: What death is follows from a rule

Status: accepted
Date: 2027-01-01

## Context

Nobody died: whoever was not helped in time woke in a hospital. Some want more to be at stake.

## Decision

- **Rule `emergency.death`**: 0 wakes in a hospital (as before, and what there is without choosing),
  1 goes on as somebody else, 2 is for good. It is set for a world on a page "life and death", by
  `--rule`, and by whoever may change rules on a server.
- **Somebody else** is a townsperson near by: their look and name, what is in their pocket
  (`emergency.somebody_dollars`), and nothing of what the dead one carried, owned or was known for.
  With nobody about it is somebody who has just come to where the game begins. The world stays as
  it was.
- **For good**: the player lies there and may watch, until they begin another life from the start.
  On a server only that player begins anew, as what others built is theirs too. Played alone, the
  saved games of the ended life are **neither listed nor read**; the files are not deleted.
- The player can let go sooner by the key for it; nobody has to wait for the time to run out.

## Consequences

- Saved games become version 24: who a player has become, whether it is over, the number of the life
  and which lives have ended.
- Whoever copies the files away can cheat, and that is their matter.
