# 0037: A session saves itself while it is played

Status: accepted, 2026-12-25.

## Context

The game was saved only when the desktop client closed, to a file named
on the command line (decision 0015). A crash lost everything since the
start, and the browser could not save at all.

## Decision

- **The host hands the simulation a `SaveKeeper`** with a `StoragePort` to
  write to. No new port: a folder and a browser's own storage are both
  blobs by name.
- **Three occasions.** The F9 key, every two minutes of real time, and the
  end of the session. F9 and not F5, which reloads a page.
- **Four saves are kept.** The one asked for has a name of its own, so a
  save nobody asked for never replaces it. Those made by themselves, the
  last of a session included, go round three names.
- **A note names the newest**, and is written only once that save is in.
  If the note is lost or its save does not read, the latest of the others
  is taken, and the player is told.
- **Nobody is saved unasked while down**, or they would come back down.
- **The player is told** through `SessionNews::notice`, on the line that
  also shows the way to a place.

## Consequences

- A session with others is kept by the server, which already remembers its
  players. F9 there says so.
- Loading happens at the start of a session. There is no loading in the
  middle of one, and no list of saves to choose from.
- A tab that is closed runs no last step, so up to two minutes are lost.
- What a save holds has not changed: the player, the first car, the clock,
  the weather and all damage, but not people, traffic or a scenario's
  progress.

## Added later: heights

A save also keeps how high the player and the car stood (format 3; formats
1 and 2 still read). A place on the map is not enough on a pier or a
bridge, where there is room to stand both on the deck and under it. A
start may name such a height too, and it goes into a recording.
