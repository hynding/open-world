# 1380: A world says what its place is like, and a check keeps real places out of the framework

Status: accepted
Date: 2027-01-01

## Context

This repository is to serve any world, and open-world-earth is the first one. Over a hundred
changes had brought facts of southern California into it all the same: the climate of Santa Monica
by month, the line of the Californian coast for sea fog, the questions of a pub quiz and what tour
guides say about Santa Monica, and 209 phrases in Spanish and Arabic for its streets, missions and
landmarks. Another world would have carried them, and a correction to any of them would have been a
change to the framework.

## Decision

- The framework has the type and a plain sample, and the world gives the facts:
  - `PlayConfig::climate` and `EarthViewerConfig::climate` (`ow_weather::Climate`, with its `Coast`)
  - `PlayConfig::lore` (`ow_agents::Lore`: what guides say and what a quiz asks)
  - `Client::add_phrases`, which lays a world's own book of phrases over the one that is built in
- `ow-ci deps` reads `ci/places.txt`, a list of names of real places, and fails when shipped code or
  a book of phrases names one. Comments and tests may.

## Consequences

- A world that gives nothing has a mild sample climate, a quiz of three questions and no words of
  its own. Nothing else changes for it.
- A recording of play does not hold these facts. Whoever replays one gives the same climate, as with
  bus lines and places.
- Still here, because code that many use reads them as constants: the constituents of the tide at
  Santa Monica (`ow_ocean::TideRules`), where house numbers count from, and the tilt of the street
  grid in car parks. They are the next to move.
