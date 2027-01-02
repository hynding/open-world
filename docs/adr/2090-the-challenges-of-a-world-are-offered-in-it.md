# 2090: The challenges of a world are offered in it

Date: 2027-01-02. Status: accepted.

## Context

Timed challenges ship with a world as files. Whoever starts the program with a name plays one; in
the game itself only challenges that players made are listed, so most people never met them.

## Decision

- A world gives its challenges to the configuration as `courses`. The list "Challenges and
  missions" has a page for them, "Against the clock, all over": the nearest first, each with how
  far off its start is.
- A course is one that a server would take from any player: timed, without rules of its own and
  without a script. Its text goes the way a player's own challenge goes, so no message was added
  and a server needs to know nothing of it.

## Consequences

- A challenge in the game moves whoever chooses it to its start, wherever that is.
- A world without courses has no such page.
