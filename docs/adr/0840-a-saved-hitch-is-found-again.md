# 0840: What was hitched when a game was saved is hitched when it goes on

Date: 2026-12-30. Status: accepted.

## Context

A game keeps where its vehicles stand and how they are, and not what hangs on what. Whoever saved
with a trailer behind the car found it standing loose behind the car afterwards. A list of hitches
in the save would need a new version of the format.

## Decision

- When the vehicles of a saved game are put back, the server looks at those that can pull and at
  what stands behind them. What stands where a hitch would hold it, to within 0.35 m, is hitched
  again, without anybody asking.
- This is done once, as a vehicle is put back, so nothing is hitched that drives up later.
- How far apart two ends are is measured over the ground, since a hung car's end is off it.

## Consequences

- Saves made before this get their hitches back too.
- A trailer somebody unhitched and left without moving the car is hitched again. It costs them
  one more press.
- What crosses to a neighbouring server still lets go.
