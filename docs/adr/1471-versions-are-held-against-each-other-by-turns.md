# 1471: Two versions are held against each other on one machine, by turns

Status: accepted.

## Context

Times of two machines say nothing of two versions, and nor do times of one machine on two days. A
machine that does something else for a minute makes any single run slow.

## Decision

- **A `SpeedRecord` is what one run on a named way was like:** mean, half, 95 and 99 in a hundred,
  and the most of every span and gauge, as lines of text, with the version and the machine.
- **`compare` takes several runs of each version.** A version is *worse* when its middle run is
  slower by more than a tenth, and by more than 0.15 ms, **and** every one of its runs is slower
  than every run before. Where the runs overlap it says *unsure*, which does not fail.
- **Only the whole frame and the program's memory decide.** Every other span that changed is printed
  to say where a difference comes from.

## Consequences

- Three runs of each are the fewest that can tell. A difference under a tenth is not told.
- A version can become slower by a little each time and never fail: the history that is kept of each
  version is there for that.
