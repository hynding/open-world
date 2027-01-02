# 2174: Strong wind pushes cars aside

- Status: accepted
- Date: 2027-01-02

## Context

The weather plan has the wind push tall vehicles. Aircraft, boats, balls and smoke went by the
wind; cars, vans and trucks drove through a storm as on a calm day.

## Options

1. Take the whole drag of a car against the air that moves: every drive on every day changes a
   little, also with the sea breeze of each afternoon.
2. Push from the side alone, and only by what is more than a breeze.

## Decision

The second. The wind at half the height of the car counts, with what hills and houses do to it.
What is over 7 m/s from the side pushes on the length times the height of the car, over its
balance point and a little ahead of it: a van goes farther aside than a saloon, and a box truck
leans.
A car that stands is held by its tyres. The client that leads its own car works out the same.
`car.side_wind` scales it, and 0 turns it off.

## Consequences

- On ordinary days nothing changes, to the bit.
- Traffic that drives itself keeps its lane in any wind.
