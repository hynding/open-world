# 0771: Friends do a mission together

Date: 2026-12-30. Status: accepted. Follows 0600.

## Context

A mission was one player's. A friend beside them was not told what there was to do, could not
talk to its people or pick up its things, and was not paid.

## Decision

- **A friend within `missions.joins_within_m` (60 m) of whoever took a mission on is on it as
  well**, unless they are on something else. From farther away they join on the phone's page of
  jobs. Whoever gives it up is not taken into it again until it is over.
- **It stands with whoever took it on, who leads.** The others look at it there, so nobody can
  be at another step than their friends.
- **Any of them can do what is asked.** One goes to a place, picks a thing up or gives an
  answer, and it is done for all. How far or how long somebody goes is counted for the lead.
- **What it pays goes to each in full**, and the ending is each one's. What is handed over goes
  to and comes from whoever gave the answer, and then the others.
- **Whoever is told to come along goes with the one who asked them to.** They are lost once all
  are far away.
- **It passes to a friend when the lead gives it up or leaves the session.** Going to a
  neighbouring server, the lead takes it along.

## Consequences

- `Runner::see_friends` tells a mission what the others do, and `Runner::talk_with` which
  answers somebody with other money can give.
- When it goes wrong, each is put back to where they were at the last checkpoint.
- A save holds the mission of its lead only.

## Left out

Missions that need more than one player, and parts of a mission for each.
