# 1431: What dies away in a note is multiplied on

Date: 2027-01-01. Status: accepted.

## Context

The songs of radios, bands and street players are made as they are played, note by note and sample
by sample. Each part of a note dies away on its own, which was an exponential for each part of each
sample. At a street festival this took 1.5 ms of each frame on the desktop, more than any other
single thing. That an instrument is a function of time alone must stay so: whoever joins a song
late hears what the others do.

## Decision

`Dying` works out what is left of a part at every 64th sample of a note, counted from its start, and
multiplies it on between. One who joins in the middle starts from the same 64th sample. A stretch of
a note of which nothing is let go yet does not ask how much is.

## Consequences

- Notes take about half the time. They are within 0.0002 of full loudness of what they were, which
  is 74 dB below it.
- Songs joined late are still the same; the test for it holds unchanged.
- A new instrument takes its parts from `dying(seconds)` and asks each for its next value once a
  sample.
