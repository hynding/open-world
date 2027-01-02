# 2052: The guide names a bus or a tram to a place

Status: accepted
Date: 2027-01-02

## Context

The guide told how long a way takes on foot. Buses and trams run to many of those places, and
nobody was told.

## Options

1. A search through every line with changes between them.
2. One ride without a change, told only where it is quicker than walking.

## Decision

The second. The client knows the lines and stations (`EarthViewerConfig::transit`) and the stops
of the tiles that are there. A ride is a walk to a stop on the right side of the street, a wait,
the ride and a walk from the stop where one gets off. It is named when it saves enough time, and
on board the guide says where to get off.

## Consequences

- Where the tiles at the far end are not there yet, the line is named without the stop.
- Times are guesses from how fast buses and trams usually go, not from where they are now.
