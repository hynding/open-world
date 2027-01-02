# 2053: A large race closes a street for a morning

Status: accepted
Date: 2027-01-02

## Context

Races were run on paths without cars. A large race goes through streets, which are closed.

## Options

1. Walkers of the town who run along the street.
2. Runners whose place follows from the time alone, shown only near players.

## Decision

The second, for there are thousands of them. Whoever makes a world gives the streets
(`PlayConfig::street_courses`). One Sunday in four (`street_race.*`) each is closed from seven
to eleven: `Traffic::close_street` shuts it place by place, as tape does, so cars turn back and
crews still pass. Barriers stand wherever a lane leads in. From eight to ten somebody sets out
every few seconds, the fast ones first, goes down one side of the street and back on the other.
A player joins at the line once a day, is clocked and is told their place.

## Consequences

- Nothing of it is kept: a session that is loaded again finds the same runners.
- Whoever runs is a figure and no person of the town: nobody can talk to them or stop them.
- Buses turn back at the barriers as cars do.
