# 0103: Radio stations are written as they play

Date: 2026-12-25. Status: accepted.

## Context

Cars had no radio. Music and speech that are recorded need a licence for each
piece, files to ship and a way to stream them. The world has no sound files at
all (0100).

## Decision

- `ow_sound::Radio` plays five made-up stations. Songs are composed from the
  station and the song's number: key, speed, chords, a tune for the verse and
  one for the chorus, and a bar at a time for each instrument. Between songs a
  voice made from the shapes of a mouth says the station's name, the hour and
  whether the roads are wet. Nothing is recorded or taken from a recording, so
  there is nothing to license.
- What a station plays follows from the time everyone shares, and every
  instrument is a function of how long ago its note began. So whoever tunes in
  hears what everyone else does, at any moment, and nothing is sent.
- Which station a car is tuned to follows from the car's id. The comma and the
  full stop turn the dial. A driver's choice stays on their own machine.
- The runtime makes a fraction of a second ahead and feeds it to a stream of
  the audio port, on the music bus. No port changed.
- One radio is heard at a time: the player's own, or that of the nearest car
  that goes by with one on, muffled unless its windows are down.

## Consequences

- `--volume music=0` turns radios off.
- Others hear a player's car play the station the car came with, not the one
  its driver chose. Sending the choice would need a change to the play
  messages.
- A new station is a style, a voice and a name. Recorded music with an open
  licence could be played by the same receiver.
- Only the shapes of English and Spanish words that are used are known. A new
  word needs a line in the list of words.
