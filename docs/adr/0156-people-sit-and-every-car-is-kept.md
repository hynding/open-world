# 0156: People sit on benches, and every car of a player's is kept

Date: 2026-12-25. Status: accepted.

## Decision

- **One in three of the people on the streets sits down** on a free end of a
  bench they walk past, for 40 seconds to a little over two minutes, and then
  walks on. A fright, a blow or a player who hires them gets them up at once.
- **Players and townspeople share benches**: two sit on one, whoever they are.
- **A saved game keeps every car that is a player's to miss**: the first, as
  before, those by the houses they own, and those within 60 m when it is
  saved, up to 32 more.
- **A kept car is put out once the ground it stands on has come**, so one by a
  house across the map waits until somebody goes there, and stays in the save
  until then.

Saved games stay at version 7, which holds the company of 0154 as well.

## Consequences

- A car taken from the kerb and driven home is there the next day. Its place
  at the kerb is filled again, as the streets are made afresh.
- Cars left elsewhere are not kept. Motorcycles, boats and aircraft are since
  [0157](0157-aircraft-burn-fuel-and-rides-are-kept.md).
- `rest.enabled` set to 0 keeps everyone on their feet.
