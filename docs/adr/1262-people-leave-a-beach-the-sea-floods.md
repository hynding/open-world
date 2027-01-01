# 1262: People leave a beach the sea floods

Date: 2026-12-31. Status: accepted.

## Context

A storm surge or a tsunami lifted the sea over the sand while bathers lay on their towels under
it, and the flag on the lifeguard tower told of a calm day.

## Decision

- **The sea is judged against its own day.** `TideRules::beyond_m` tells how far the sea stands
  above or below everything the tide did in the last 24 hours and 50 minutes. The tide alone, a king
  tide too, is never beyond itself.
- **The beach empties little by little.** From 0.3 m beyond the tide the first bathers leave, and at
  1.0 m nobody is left. A sea that draws back, as before a tsunami, empties the beach the same way.
- **The flag is red** as soon as the first of them leave.

## Consequences

- Whatever lifts or lowers the sea is noticed, without naming it to the beach.
- Bathers are not seen running: fewer of them are drawn, as at the end of a day.
