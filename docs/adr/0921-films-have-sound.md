# 0921: Films have sound

Date: 2026-12-30. Status: accepted.

## Context

Decision 0821 left films without sound. A film is drawn one frame after another, each as
soon as the place is there and the renderer has given back the last ones. That can take
longer or shorter than the frame lasts, so what goes to the loudspeakers meanwhile is of
no use.

## Decision

- **The audio port opens tapes.** `AudioPort::open_tape` gives a second engine with the
  sounds that are loaded already. It plays on only as it is wound, by as many moments as it
  is asked for. An adapter may answer that it has none, and the film is silent then.
- **Each frame of a film is heard as it is asked for**: its scene goes to a `WorldSound` of
  the film's own and the tape is wound by a twenty-fourth of a second. That one waits for
  every sound to be made, because nothing comes late on a tape.
- **The ear is where the camera is**, for a film that is watched as well. Whoever is filmed
  is one among those who are heard there.
- **A moment keeps the noises** the server told of, each with its time. Its format goes to
  version 2, and version 1 is read still, without noises.
- **At another pace** all sounds are as much lower or higher as the picture is slower or
  faster, and radios are left out.
- **The file** gets a second stream: 48,000 moments a second of two channels in 16 bits, a
  piece beside each picture. Every player that shows the pictures plays it.

## Consequences

- A film is larger by 11 MB for each minute.
- While a film is written the game is silent.
- A film sounds as it would to anybody: the player's own volumes, captions and mono do not
  go into it.

## Left out

Music laid under a film, voices of other players, sounds that the scripts of mods had
played, and which station the player's own radio was tuned to.
