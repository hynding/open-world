# 0680: What is new is heard from what is shown already

Date: 2026-12-30. Status: accepted.

## Context

Between 12-25 and 12-30 buildings learnt to fall, vehicles to come apart,
people to slide, roll and hang from edges, and waves to run up the sand. All
of it was silent, or borrowed a sound of something else: a house came down
with the noise of one wall. Decision 0102 has clients work out what goes on
and the server say only what happened.

## Decision

- Sixteen sounds are added to `ow-sound`, made and measured like the rest.
- **From what is shown.** What hangs loose or is gone from a vehicle comes with
  its figure, so `play::sound::worn` has bumpers scrape, panels knock and rims
  grind by its speed. What a person is drawn as says when they swing, roll,
  climb and slide. A truck that moves against the way it faces beeps. A car
  under the sea gives off air for 25 seconds and its engine is silent.
- **From the energy.** Timber or masonry that breaks with 300 kJ or more is a
  building and not a piece of one, and sounds like it
  (`Noise::voicings`). A section of wall falls with some 75 kJ, the smallest
  house with 600 kJ. The dust it raises already goes by the same number.
- **The edge of the water.** `SwashLayer::run_up` tells where the edge of the
  drawn wave is nearest and how fast it goes. The hiss rises and dies with it,
  so what is heard is the wave that is seen.
- **Said by the server** are only four kinds of noise that no client could
  work out: `Creak` as walls bear more than they can for long, `Ratchet` of a
  wrench, and `Says` and `Asks` when somebody speaks to a player.

## Consequences

- A client that does not know the four kinds loses the message they come in,
  so the version of the play messages goes up.
- A mod that adds a building or a vehicle of a known kind gets the sounds
  without doing anything.
- Landslides, and landmarks that break with as much energy, sound like a
  building coming down too.
