# 0173: Spikes let a car's tyres down

Date: 2026-12-25. Status: accepted. Builds on 0130, 0132 and 0151.

## Decision

- **A spike strip is an item.** Using it lays it across the way its owner
  faces, where it lies and can be picked up as any other thing on the ground.
- **A car that drives over it goes on with flat tyres**: about half its pull,
  less grip, and far more drag, so it limps rather than stops. The driver is
  told. How much is in the rules `tune.flat_grip`, `tune.flat_pull` and
  `tune.flat_drags`.
- **A repair kit, a garage or a set of better tyres mends them.** Nothing is
  taken from the car's strength.
- **Flat tyres are one bit of the stage of the tyres** that cars have since
  0151. So saves, servers that hand cars over and the driver's own machine,
  which works out ahead how the car goes, have them with no change of format.

## Consequences

- Everything in traffic goes flat too, and goes on at `traffic.flat_tyres_m_s`
  for as long as it is out. The motorcycles and boats of players do not.
- All four tyres go at once. The wheels are drawn as before.
- An older build reads flat tyres as the best there are.
- Shots do not let tyres down: nothing a player fires is sharp.
