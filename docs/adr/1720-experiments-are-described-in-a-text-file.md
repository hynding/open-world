# 1720: An experiment on the town is a text file, and its results are tables

Status: accepted
Date: 2027-01-01

## Context

The plan promises runs with nothing drawn, over a range of one rule or condition, whose
measurements another program can read: traffic after a closure, people crossing a pier. Until now
only single replays and attempts could be run.

## Decision

- An experiment is a text file of the same kind as a scenario's plot (`ow_scenario::experiment`).
  It says where and when, which rules hold, what happens, what is varied over which values, how
  long it goes on, how many runs each setting gets, and what is counted.
- Counted are what crosses a line (how many, how fast), what is in a circle (how many on average,
  how fast, how many stand), how long it takes from one line to another, and the tallies the
  server keeps anyway.
- Every run of a setting has a seed of its own, and the same seeds are used in every setting. A
  setting is therefore compared with the first one run by run, and the differences carry an
  interval of 95 % (Student's t).
- Results are four files: every stretch of every run, a summary, what the columns mean with their
  units, and what was run. Columns have units in their descriptions, not in their names only.
- `ow_runtime::play::experiment::run_all` runs them on several cores. Each run has adapters and a
  world of its own, so its result depends on neither the number of cores nor the order.

## Consequences

- No message, save, recording or tile format changed: an experiment is never saved, and nothing of
  it goes to a player.
- A rule whose name does not exist is refused before anything runs, or a typing mistake would look
  like a rule without any effect.
- Results are the same on the same build and the same machine type. Between builds they may differ,
  as replays do.
