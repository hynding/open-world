# 2131: One search finds places, kinds of places and help

Date: 2027-01-02. Status: accepted.

## Context

The search took a name and led to the first place that began with it. Whoever typed "hospital" or
"food" without knowing a name got nothing, a wrong match could not be told from a right one before
setting out, and the same search stood in the menu twice under two names.

## Decision

`earth/seek.rs` answers while one types: kinds of places first ("the nearest place to eat"), then
things to do, shops and places by name with how far each is, then topics of the handbook. The arrows
choose and Enter leads there. On a touch screen or a gamepad the answers open as a numbered list.
An empty search opens the kinds of places. A shop's sign says what sort it is (`PlaceSort`), and the
world that is put together gives the places that have no sign of their own, such as hospitals.

Streets come after places that fit, unless their whole name was typed: "pier" is looked for more
often than Pier Avenue. Well-known places are given too, so that a pilot finds them from afar.

Words are compared in the player's language as well as in the world's, without accents.

## Consequences

- A new sort of place is one more `PlaceSort` and a line in `by_sort`.
- "Find a place" stands in the menu once, with the way to stop being led.
