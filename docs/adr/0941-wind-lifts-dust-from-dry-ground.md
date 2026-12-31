# 0941: Wind lifts dust from dry ground

Date: 2026-12-30. Status: accepted.

## Context

The hot dry winds from the desert blew at 20 m/s through air as clear as after rain.

## Decision

- **How much dust is in the air follows from the gusts, how wet the ground is and how dry
  the air is** (`Weather::dust`). Nothing is stored or sent for it.
- **Dust shortens how far one sees**, down to 2.5 km, and tints haze and sky brown.
- **Sand streams along the beach and dust along dry ground**, drawn by each client alone:
  at most 140 low streaks and puffs within some 40 m of an eye that is less than 30 m up, that go
  with the wind as it is bent there by hills and buildings.

## Consequences

- Animals, drivers and pilots who go by how far one sees act on dust as they do on fog.
- Sand is not moved from one place to another.

## Left out

Dust devils, dust that settles on cars, coughing, and a warning of dust on the phone.
