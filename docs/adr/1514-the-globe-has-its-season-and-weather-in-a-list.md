# 1514: The globe has its season and weather in a list

Status: accepted
Date: 2027-01-01

## Context

Hours, days and weather could be changed in the globe by letters alone, a step at a time and told
only in the help. A gamepad and a touch screen had no way to them.

## Decision

- `Y` opens **one list**: season, month, hour, weather, and back to how it was. Each choice goes on
  to the next and comes round. The letters there were go on working.
- The season is named by the month and the place looked at, so it is the other one south of the
  equator. Choosing it goes three months on, to the same day.
- The same list goes with the map. Inside a world that is played the time and the weather belong to
  the server and its rules, and the list is not there.

## Consequences

- Lists in the globe are worked by mouse, gamepad and touch as those in the game are.
