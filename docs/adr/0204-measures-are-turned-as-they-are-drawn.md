# 0204: Measures are turned into feet and miles as they are drawn

Date: 2026-12-26. Status: accepted.

## Context

The controls plan asks for metric or imperial units. Lines with a measure in them are
written in many places: the display, the guide, lists from the server, people's
directions. The server sends finished lines and never hears of a player's settings, and
two players of one session may want different units.

## Decision

- Every line is written in metric units, wherever it is made.
- Settings, Screen has a choice of units. For feet, miles, pounds and Fahrenheit the
  client finds each number followed by a unit in a line and turns it, just before the
  line is drawn (`settings::Units::line`). A length of 1,000 feet or more is in miles.
- What people say to each other, names in the world and the readings of photo mode are
  left alone.

## Consequences

- A new line needs nothing but a number, a space and a unit (`m`, `km`, `m/s`, `km/h`,
  `kg`, `C`, `metres`, `square metres`). A new unit is added to `units.rs`.
- Translations, when they come, need the numbers apart from the words, and this can then
  be done on the numbers.
