# 1335: Dust devils are worked out by the server as well

Date: 2027-01-01. Status: accepted.

## Context

Dust devils were drawn by each client from the clock, the weather and the place, and did
nothing.

## Decision

- **`ow_weather::whirls_near` gives those near a place to whoever asks**, so the server finds the
  ones that the clients draw without a message.
- **The server throws loose things of up to 30 kg about** and pushes whoever stands in one, who is
  told so once a minute at most.
- **They carry bits of paper and leaves, and are heard within 60 m**, made of the sound of blown
  sand and that of a gale.

## Consequences

- A change to where they stand has to be made in `ow-weather`, for both at once.
- Rules `dust_devils.*`.

## Left out

Harm, hats that fly off, and parasols that are carried away.
