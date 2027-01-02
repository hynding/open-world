# 1492: The score is written as it is played, and follows what happens

Date: 2027-01-01. Status: accepted.

## Context

The plan allows for an optional score, original or openly licensed. Recorded pieces cannot follow
what happens without being cut into many layers, weigh megabytes each, and somebody has to write
them.

## Decision

- `ow_sound::Score` writes its music bar by bar from rules, as the songs of the radios are written,
  with instruments of its own and a small hall to play in. It is a download of nothing.
- There are six moods: calm, wary, a chase, soaring, a task and peril. Each has a tempo, a scale,
  chords and layers that come in as what happens presses harder. One tune of eight bars goes
  through all of them, and all share a keynote, so that any can follow any.
- A mood changes at the end of a bar. A chase or an earthquake breaks in at the next beat. How
  something turns out (won, over, lost, the player is down) is a few bars of its own.
- It is silent most of the time. A calm piece of two minutes comes every few minutes; tasks, wary
  moments and flights have rests. Only a chase and an earthquake go on for as long as they last.
- Which mood it is follows on the client from the player's status, so nothing is sent, and friends
  beside each other may hear different music.
- It gives way to music in the world: a radio in the player's car, a band, a jukebox, an organ, a
  festival. It is lower while somebody near by speaks, and is not in films.
- It is on at first, has its own line under Sound in the settings, and follows the volume of music.
  Captions say when its mood changes.
- `AudioPort::open_wide_stream` plays two channels that are made as they go, without a place.

## Consequences

- It is played at a steady level beside the world and does not pass through the `Ear`, which would
  press it down in a storm and bring it up at night.
- A new thing that should have music is a line in `play/sound/score.rs`.
- Nobody wrote it by ear. Its levels, its width and what small loudspeakers keep of it are held by
  tests; whether it is good music is for a listener to say.
