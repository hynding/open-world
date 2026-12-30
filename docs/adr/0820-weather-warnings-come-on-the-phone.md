# 0820: Warnings of the weather come on the phone

Date: 2026-12-30. Status: accepted.

## Context

The phone told the weather of the next hours to whoever asked. Nobody was told of a storm
or a strong wind that could hurt them before it was there.

## Decision

- **The weather model says what is to come.** `WarningRules` in `ow-weather` looks through
  the next three hours at the player's place for five dangers: lightning, heavy rain, strong
  wind, dense fog and great heat. Each has its own limit in the `warnings` rules.
- **A player is told of each danger once**, with when it comes, when it ends and what to do
  about it. It is news again after the danger has been gone for three hours.
- **What is dangerous now or soon stands on the phone** as well: the worst above its list,
  two of them on its weather page.
- Without a signal no warning comes. It comes once there is one.

## Consequences

- The server looks once a minute for each player, and at once after the clock was moved on.
- Nothing new is sent or saved: a warning is a line of what the player is told. After a
  loaded game a warning may be told again.
- `warnings.enabled 0` keeps phones quiet.

## Left out

Warnings of what is not weather, such as high surf and earthquakes.
