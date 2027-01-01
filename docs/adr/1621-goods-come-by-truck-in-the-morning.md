# 1621: Goods come to shops by truck in the morning

Status: accepted
Date: 2027-01-01

## Context

Shelves filled by themselves over night. The plans name deliveries as part of a day.

## Decision

- Whether, and when, a truck comes to a shop on a day follows from the shop's number and the day, by
  the rules under `delivery` in the core. It stands there for an hour and a half, before anybody looks
  or after they have gone, and never appears in sight.
- It stands at the kerb as the trucks of those who move house do. Most shops are on busier roads where
  nobody parks, so there it stands in the outer lane (`ow_built::loading_places_near`), and drivers go
  round it as round any car that was left standing.
- Each box the driver puts down fills the emptiest shelf. What is short everywhere stays short.
- A player can carry a box in instead and is paid at the counter. The box is an item like any other.

## Consequences

- Nothing of it is saved: whoever comes back the same morning finds all the boxes again.
- Where no clear way leads from a place for a truck to the door, no goods are seen to come.
