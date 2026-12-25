# 0151: Cars take better parts

Date: 2026-12-25. Status: accepted.

## Decision

- **Three parts can be made better, up to three stages each**: the engine
  pulls 15 per cent harder with a stage, the brakes bite 20 per cent harder
  and the tyres hold 8 per cent better (`tune.*`).
- **A stage is an item, used by a car**, as paint is: an engine tuning kit,
  sport brakes and sport tyres, from hardware shops and filling stations.
- **A tuned car is the same car with other rules.** `TuneRules::tuned` gives
  the rules it goes by, on the server and on the driver's own screen, which
  hears the stages with the state of the player.
- Stages are kept in saved games and go along between servers.

## Consequences

- An engine that pulls harder burns more.
- Nothing shows on the outside of a car that it has been tuned.
- A part cannot be taken off again.
