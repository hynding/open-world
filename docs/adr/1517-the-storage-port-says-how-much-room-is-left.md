# 1517: The storage port says how much room is left

Status: accepted
Date: 2027-01-01

## Context

A full disk was an error like any other, and it was told after a game was lost.

## Decision

- **`StoragePort::space`** gives what is left and what there is in bytes, or nothing where it is not
  known. That is what it does unless an adapter says otherwise.
- **`StorageError::Full`** is told apart from other errors.
- The keeper of saved games looks every half minute. Under 200 MiB or a tenth of the whole,
  whichever is less, it says so, and not again until there was clearly enough. When a save does not fit
  it says that nothing was saved, and the save there was stays as it is.

## Consequences

- The null adapter can be given a size, and the checks every adapter passes fill it up.
