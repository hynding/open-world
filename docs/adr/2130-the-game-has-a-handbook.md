# 2130: The game has a handbook

Date: 2027-01-02. Status: accepted.

## Context

A great many things can be done in the world, and each had been told where it was built: a
hint the first time, a line in the list for the key H, a prompt beside the thing. Nobody could look
up what there is, and some of it was told nowhere until one stood in front of it.

## Decision

`ow-runtime/src/handbook.text` holds every topic once: eight themes of at most eight topics of at
most six lines. A line is words, or words and the key that does it, and is shown with what the
player holds: a key, a button of a gamepad or one on the screen. A line whose control is not there
is left out. "How to play" in the menu opens it, the list for H leads to the topic of what the
player is at, and the search finds topics by their names and by other words for them.

Tests hold it to the sizes, to every way of going about, to every key of play and to both books of
phrases.

## Consequences

- Something new to do gets a line in `handbook.text` and its words in both books.
- The list for H stays short: it has what is needed at the moment, and the handbook has the rest.
- The sizes are what a phone shows without turning a page.
