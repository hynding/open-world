# 0228: Gas that has gathered goes off, and leaves a crater

Date: 2026-12-26. Status: accepted. Changes ADR 0213, which had no explosion.

## Context

The plan has explosives whose pressure falls off with distance, and craters in the ground.
Gas mains leak and burn (0213), and gas that gathers in drains is what blows up in a
street. The game has no weapons that explode, and this adds none.

## Decision

- Gas that has leaked for `blast.gathers_after_s` when it is lit goes off, the harder the
  longer it leaked, up to about 3 kg of TNT. Sooner than that it only burns, as before.
- The pressure follows from the energy and the distance by Sadovsky's formula for a blast
  on the ground. One pressure each breaks shop windows (about 40 metres off at most),
  knocks people over (15 metres) and brings down posts, fences and small trees (7 metres).
  Cars and loose things are pushed away, and cars are dented.
- Whoever is knocked over goes down as from a car: thrown outward, hurt, and up again. It
  never takes the last of anyone's health. People farther off run from it.
- A crater is left in the road round the flame, with drivers and walkers going round it,
  and is filled in some time after everybody has left.
- The noise says where it was and how large. Clients make the flash, the clods, the cloud
  and the sound from that. The ground shakes for a moment as in an earthquake.

## Consequences

- Noises have a new number, so play messages are version 51.
- A crater is a figure on the ground, as a dug hole is: wheels do not drop into it.
- Nothing is in the way of the pressure: a window round a corner breaks as one in sight.
- Posts and trees are only looked at near players and cars, so one that is near the blast
  and far from all of them stands. Walls hold. Cars in traffic are not pushed.
- `blast.enabled` 0 has gas only burn, as before.
