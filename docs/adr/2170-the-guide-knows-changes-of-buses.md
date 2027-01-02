# 2170: The guide knows changes of buses

- Status: accepted
- Date: 2027-01-02

## Context

Record 2052 has the guide name one bus or tram to a place, without a change. Many places lie off
the line that stops where the player stands, and the guide then said nothing but to walk.

## Options

1. A full search over a timetable: exact, and a second model of the buses that the server runs.
2. One change, between lines whose stops lie a short walk apart, worked out once when the lines
   are given.

## Decision

The second. Where two lines meet is worked out when the lines are made. A ride with a change is
told only if it saves four minutes over the best ride without one, so that nobody changes for
little. The guide names both rides before one gets on, and where to change while one is aboard.

## Consequences

- No ride with two changes is ever told.
- The time at a change is the mean wait, not what the next bus will take.
