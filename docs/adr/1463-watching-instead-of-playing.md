# 1463: Players watch instead of playing

Date: 2027-01-01. Status: accepted.

## Context

Somebody who waits for a friend, or keeps order, could see what another does only by standing
there. Replays show what is past.

## Decision

- **Whoever watches has no body in the world.** They are shown what is round the player they watch
  and told how that player is, from the camera they turn themselves. What they press does nothing.
- **They are not told what is that player's alone**: money, bag and talk, tasks, aim, and how the
  police stand to them.
- **`/watch NAME` takes a player out of the world with their place, health and things kept; `/play`
  puts them back.** `/watch` goes on to the next player. A client may also come only to watch.
- **`session.watching` says whom one may watch**: 0 nobody, 1 those of one's own group (so it is
  unless it is set), 2 anyone. Moderators may watch anyone. Nobody is watched by somebody they
  have blocked, nor by a friend from whom they hide where they are.
- **Those who watch are not counted among the players**; `session.watchers` limits them by
  themselves. To play again there has to be room.
- The status of a player has the name of whom it is of. Play messages have format 121.

## Consequences

- Watching is no way out of trouble: it is as if one had left and come back.
- Somebody who watches cannot speak aloud, having nowhere to speak from, but can write.
- Who is watched is not told so.
- What a watcher is shown is as old as it is for any other player near.
