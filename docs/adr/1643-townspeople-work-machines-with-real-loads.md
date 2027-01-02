# 1643: Townspeople work machines, with real loads

Date: 2027-01-01. Status: accepted.

## Context

People should be seen at work with machines. An arm that swings by the clock would be easy, and would
pass through a player's load.

## Decision

- **A worker asks a machine for the same controls as a player** and lifts by the same means, from the
  hours `machine.works_from_hour` to `works_until_hour` on every day but Sunday, in fair weather.
- A crane takes a load off the highest floor, swings it out and brings it back to where it was. A
  forklift takes a pallet three metres nearer and the next time three metres back. So the town does
  not change while nobody looks.
- **A player who takes the controls is given them at once**: the worker stands aside, and is back
  twelve seconds after the machine was left near where it stood.
- A forklift waits while a player is in its way. A crane never drops what it holds.

## Consequences

- A site whose loads players have taken has a worker with nothing to do until all have left.
- `check_machine_workers` watches both for two and a half minutes on every physics adapter.
