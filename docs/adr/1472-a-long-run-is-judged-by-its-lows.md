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
- **It has to be growing still:** a quarter of the growth or more has to fall between the third
  quarter and the last. The first run of three hours had 150 more things in the world from its
  second hour on, when more people were about, and no more after that.

## Consequences

- A run shorter than eight minutes says nothing. A slow leak needs hours: a tenth of 900 MB over two
  quarters of four hours is 45 MB an hour.
