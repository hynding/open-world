# 0350. A parking officer walks to the car with the ticket

Date: 2026-12-31. Status: accepted.

## Context

A ticket (0347) used to appear on the car from nowhere, even with the player beside it.

## Decision

- When the time at a meter has run out and somebody is near enough to see, an officer comes along the pavement from the end farther from everybody, stands beside the meter, writes, and walks on. The player hears of it when the officer sets out, and can still pay or drive off until the ticket is written.
- There is one officer at a time. The next car waits for them.
- Where nobody sees the car, or no free pavement is found, the ticket is put on at once as before. `meter.officers` at 0 always does so.
- The walk's length, the pace and the time to write are in the `meter` rules.

## Consequences

The officer is an ordinary figure to clients, so messages do not change. A ticket takes about half a minute longer while the player is near.
