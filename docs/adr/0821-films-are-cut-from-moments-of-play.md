# 0821: Films are cut from moments of play that the client keeps

Date: 2026-12-30. Status: accepted.

## Context

A recording of a session holds what every player pressed, and a server plays it again
from the start. That is exact, but it needs the same rules and tiles, it takes as long
as the game did, and nobody can hold still in it or look at it from elsewhere at once. A
player wants the last minute from another side.

## Decision

- **A client keeps what it was shown.** `play::films::Keeper` holds the last 60 seconds
  of snapshots of the world, up to 20 a second and only of what changed, with what the player did, the hour, the weather
  and the sea. One key, or a line of the album, keeps them as a moment.
- **A moment is shown through the client's own scene.** `Client::frame` takes the snapshot
  of the moment in place of the newest one, so bodies, sounds and lights are those of play.
  A single player's world waits for that long. A shared world goes on.
- **A film is a list of shots.** A shot is a piece of a moment with an angle (along with the
  player, going round, from beside the road, through their eyes, or standing where the
  player put it), a lens, a pace and a blur. The same shot gives the same pictures always.
- **A film becomes an AVI of JPEG pictures**, 24 a second, without sound. `films::avi` writes
  it in some hundred lines, and common players and editors open it. A codec would have been
  a large new dependency for the core.
- **Pictures, moments and shots lie in a store of the client's own**, by the storage port:
  up to 60 pictures, 12 moments and 24 shots. A player who has
  that many is told to throw one away first.

## Consequences

- No format of play messages, saves or recordings changed. A moment has its own format, with
  its version at its start; an older or a damaged one is refused and named.
- A moment holds what was near the player only, for that is what the server told them.
- The film is made as fast as pictures come back from the graphics card, and never faster
  than the store and the encoder take them.

## Left out

Sound in the film (since then in [0921](0921-films-have-sound.md)), titles, and moments of longer than a minute.
