# 0206: Tsunami advisories, and phones without a signal

Date: 2026-12-26. Status: accepted.

## Context

The events plan lists a tsunami advisory among the ground events and a mobile outage
among the failures of the town's networks. A storm surge already moves the level of the
sea, and phones call cabs and tell the weather.

## Decision

- A tsunami is another way for the sea to leave its level (`ow_ocean::Tsunami`). People
  are warned first; then the sea draws back and comes up, several times, lower each time.
  A script's `tsunami(metres)` or a tool's `TsunamiWave` asks for one, and it follows an
  earthquake of magnitude 7.5 or more. That is a rare disaster, and as the plan has it,
  such earthquakes start only from a scenario.
- The people out on the street run as the first wave begins. Nobody is hurt by the water
  itself: it lifts them, as a surge does.
- Phones have no signal for a while after a strong earthquake, when everyone calls at
  once, and when a power cut has outlasted the batteries of the masts
  (`ow_assembly::Masts`). They then tell no weather and call neither a cab nor the
  player's car. The sun, moon and tides and the messages kept still work.

## Consequences

- One surge or tsunami at a time: the sea has to be back at its level before the next.
- There is no current with the waves yet; a swimmer is lifted and set down.
