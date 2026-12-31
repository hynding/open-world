# 1151: The school run is traffic

Date: 2026-12-31. Status: accepted.

## Context

The behaviour plan says of children: "Not simulated as individuals in the first release. Schools and
school-run traffic still appear as buildings and patterns." The map has the schools.

## Decision

- **The gate of a school** is where the nearest street with room for a line of cars runs past its
  buildings, with the school on the right.
- On weekdays in term, by the sun's time, in the hours of `SchoolRules`, **more cars** come to the
  streets round a gate, all cars go slower there, and a share of them stop in line before the gate
  for some seconds, as buses do at a stop.
- **Grown-up people wait at the gate** in two groups and talk. No child is drawn.
- Holidays are the summer weeks and those round New Year.

## Consequences

- The stop of a car is the stop of a bus (`Ride::Car` has a `BusRun`), so drivers behind it act as they
  do behind a bus.
- Colleges count as schools, since the map does not tell them apart.

## Left out

School buses, crossing guards, and streets where the school is on the left for want of a lane.
