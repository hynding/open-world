# 1691: A quarter loses what is broken in it until somebody mends it

Status: accepted
Date: 2027-01-01

## Context

Cars, explosions, wrenches, lightning, storms, earthquakes and burst pipes should all be able to take
the power, the water or the telephone from a quarter, and a crew or a player should bring it back.

## Decision

- The server looks at the record of damage, and a quarter whose yard, pumps or mast are destroyed
  there goes without (`play/server/supply.rs`). Whatever breaks things causes faults with no code of
  its own.
- Lightning, gusts, earthquakes, bursts and age fail a quarter directly (`ow_assembly::Utilities`,
  rules under `utilities`). The one switch for the whole map stays for the cuts of missions, scripts
  and scenarios.
- Whoever needs power or water asks for the place it is needed at (`has_power_at`, `has_water_at`,
  `grid`). Nobody asks for the map.
- A crew walks up when a fault is nearly due to be mended, works, and leaves. They appear only where
  nobody is near. A player with a wrench can stand at the fault for some seconds before that, or put
  together what was taken apart, and is paid.
- A quarter that is dark for three minutes runs dry, for its pumps have stopped.
- The server sends which quarters are dark and dry (`SupplyNews`) when that changes. The client dims
  lamps, windows, signs and signals by it.

## Consequences

- Play messages have one more kind. Crews are figures that already were drawn.
- Putting together what has been broken is paid only once it has been broken for a minute, so that
  nobody lives off taking it apart.
- Breaking a pole takes the power of its quarter, and no longer of the map.
