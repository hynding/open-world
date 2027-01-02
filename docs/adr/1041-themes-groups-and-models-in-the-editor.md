# 1041: The editor's lists go from themes to groups to models

Date: 2026-12-31. Status: accepted. Takes the place of the groups of 0950.

## Context

A list in the game is chosen from with the digits, so it holds nine lines. Nine groups of nine
are 81 models, and 224 more were waiting.

## Decision

- The kit has eight themes, each theme up to nine groups and each group up to nine models. The
  ninth line of the first list stays people, or what came with the place.
- The 71 models from before keep their words and stay together, spread over the themes.
- The library's `lantern` is `hand-lantern` in the kit, as `lantern` was a model there already.
- Each theme, group and model is named in every phrase book, and a test holds it to that.

## Consequences

- One more key to press for each thing: theme, group, model.
- There is room for 648 models. Beyond that a list needs pages or a search by name.
- The library's 74 older models are not in the lists. A mod can use them with a `prop` line.
