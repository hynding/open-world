# 2095: Places that are written down are laid on the ground

Date: 2027-01-02. Status: accepted.

## Context

Whoever makes a world writes down stables, yards, telescopes, chess tables and rings as a latitude
and a longitude. How near a player is was measured from there at the level of the sea. On a hill
of more than 250 m nothing was ever set out, and nobody was told why.

## Decision

The server gives each of these places the height of the ground as soon as the ground is there, and
looks again twice a second (`play/server/on_the_ground.rs`). What stands on a deck still finds that
deck itself.

## Consequences

- A world needs to give no heights, and a wrong one does no harm: the check of the yards says that
  they lie 400 m under the ground.
- A new kind of place that is set out near players is added to that file.
