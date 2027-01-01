# 1472: A run of hours is judged by its lowest values

Status: accepted.

## Context

Memory rises and falls with where somebody is, so its largest value says little. What is never let
go raises the smallest.

## Decision

- **A `SoakLog` has one line for each minute of the world:** memory, the time of a frame, and every
  gauge.
- **The lowest value of the last quarter is held against that of the second.** The first quarter is
  left out, in which everything fills. More than a tenth, and more than an amount named for each
  value, is growth.

## Consequences

- A run shorter than eight minutes says nothing. A slow leak needs hours: a tenth of 900 MB over two
  quarters of four hours is 45 MB an hour.
