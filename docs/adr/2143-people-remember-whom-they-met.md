# 2143: People remember whom they met, for longer than what they think of them

Date: 2027-01-02. Status: accepted.

## Context

What people think of a player fades within the hour, as it should: nobody runs from somebody for
days because of a push. But with it went that they had ever met.

## Decision

- Beside what somebody thinks of a player stands whether they have met: how many times, on which
  day last, and the last thing the player did to them that was more than words. That does not
  fade. A player is remembered by the 256 people they met last.
- It is kept in saves, in lasting worlds and when a player goes over to another server.
- Who has met the player says so: by what there was between them, by how long ago it was, and by
  how often. From the third time on they say hello first, and wave.

## Consequences

- Saves and the message between servers have a new version. Older saves are read, with nobody
  met.
- Days are days of the place's own clock. Who sleeps in the game is a day older for them too.
- A new thing done to people needs a place in `Deed`, whose numbers are kept in saves: add at
  the end.
