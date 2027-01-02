# 0310: Mail carriers walk the streets of houses

Status: accepted

## Context

Houses have numbers and some have letter boxes (0309), but nobody used either. By day the
streets of houses are quiet, and people on them only walk through.

## Decision

From Monday to Saturday, 9:30 to 16:00, somebody brings the mail on foot. `ow-built` lists the
stops of a tile: road by road, up one side the way the numbers grow and down the other, each at
the front door or at the letter box at the kerb. Which stop the mail has come to follows from
the hour, so whoever comes to a street meets the carrier where they would be by then. A tile
begins its list again when it is through, for a real round would pass each house only once a day
and few players would ever see it.

Carriers are people like any other: they can be talked to, hired and pushed, and run from
trouble. Whoever does run, or is hired, drops the round. They wear a blue shirt and hat and
carry a satchel, which are existing shapes, so messages stay as they are.

Rain does not keep them in. A storm that empties the streets does.

## Consequences

- Rules `street.mail*` set the days, the hours and the pace.
- A carrier walks straight from the pavement to the door, over the grass where the path bends.
- Nothing is in the letter boxes, and the player cannot send mail yet.
