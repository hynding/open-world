# 0222: The ground under a car holds it, or holds it back

Date: 2026-12-26. Status: accepted.

## Context

A car drove over sand, grass and mud as it did over asphalt: only the weather changed how
its tyres held. The catalogue gives each kind of ground physical properties (TER-02).

## Decision

- There are three kinds of ground: paved, earth and sand. A place is paved on a road, on
  the pavement beside it, by the wall of a building and on a deck. It is sand low down by
  the sea, and earth everywhere else. Where a map has no roads all of it counts as paved.
- `ground.*` rules say how much of a dry road's grip each has, and what it adds to the
  rolling resistance. Rain turns earth to mud, and makes sand firmer.
- The server looks what is under the cars that players drive ten times a second and says
  it in their status, so that the client's own shadow of the car goes by the same.
- Off the road, tyres are heard on loose ground, do not howl, and shake a gamepad.
- Behind the car a player drives, dry earth and sand rise as dust that goes with the wind.

## Consequences

- Play messages are at version 49.
- `check_off_road` drives the same car over each on every physics adapter.
- The traffic keeps to the roads and is not slowed.
- Motorcycles, bicycles, scooters and skateboards go by the same rules, and so does a
  client's shadow of them. `sinks` in the rules of each says how much soft ground holds it
  back: a bicycle half as much as a car, a skateboard twice, which stops it on sand. A wet
  road now makes them brake later and lean less.
- The map says nothing about squares and car parks without aisles, which count as earth
  away from walls.
