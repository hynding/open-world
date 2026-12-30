# 0347. Parking meters take money, and cars get tickets

Date: 2026-12-30. Status: accepted.

## Context

Parking meters stand along the main streets of the map, but only as things to run into.

## Decision

- A car that a player leaves within 4.5 m of a meter counts as parked at it. The player is told what an hour costs, and pays with E at the meter.
- Meters take money from 9 to 18. A car that is not paid for gets a ticket after five minutes, one for each time it is parked. The ticket is paid when somebody drives the car off, as far as their money goes.
- E at the meter of one's own car comes before the car, and only while somebody has to pay.
- Prices, hours and the time until a ticket are in the `meter` rules. At a price of 0 parking is free and there are no tickets.
- The town's own parked cars are taken to have paid. What stands at meters is not kept in saved games.

## Consequences

Nothing new is sent to clients: the words use what already tells a player things. Whoever leaves a car standing for good pays nothing.
