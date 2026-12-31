# 1117: Arabic is typed by where the keys are

Date: 2026-12-31. Status: accepted.

## Context

The game can be played in Arabic, but a line to a townsperson could only be typed in Latin letters,
as the input port gives keys and not letters.

## Decision

- While a line is typed by somebody who plays in Arabic, a key writes the letter it has on the
  Arabic 101 keyboard. The left Alt key changes to Latin letters and back, and the line says so.
- Names and links are typed in Latin letters as before.
- `ow_agents::asking` knows the words for each question in Arabic, without the article and in the
  usual spellings.
- `Key` gets the semicolon and the quote, which have letters there.

## Consequences

- Somebody whose keyboard has the letters in other places finds them in the wrong ones.
- Another alphabet needs a table of its own and its own words, and nothing else.
