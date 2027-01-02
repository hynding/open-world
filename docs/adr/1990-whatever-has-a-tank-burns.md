# 1990: Motorcycles, boats and aircraft burn as cars do

Status: accepted
Date: 2027-01-02

## Context

Cars lose fuel and burn by a case each (ADR 1822). Motorcycles, boats and aircraft took the same
blows and never burned.

## Decision

- The same case and the same rules (`car_fire`) hold for every craft with fuel in it. What has no
  tank, such as a bicycle or a sailing boat, never burns.
- A boat on fire burns out and sinks. An aircraft on fire loses its engine, and whoever flies it is
  told to land. Water and crews put out a craft as they put out a car.
- A burnt craft is mended at a garage as a wreck of a car is.

## Consequences

- A fire of a craft is not kept in a save, as with cars.
- It never lights trees or buildings.
