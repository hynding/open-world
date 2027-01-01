# 1600: The letter board types whole sentences

Date: 2027-01-01. Status: accepted. Adds to 1450.

## Context

Played in a browser at the size of a phone, the mission maker asks for things people say. The board
of letters on the screen had no capital, no question mark and no apostrophe, and a keyboard typed
none either, for Shift was not looked at. Each tap on a letter also pressed the round button that
lay hidden under it, which typed a second letter.

## Decision

- The client types what a key gives with Shift: a capital, `!`, `&`, `(`, `)`, `?` and `:`. A
  search ignores Shift, for it finds both.
- The board has a key "Aa", for names and sentences, which makes the next letter a capital. A
  gamepad has it on Select. The last keys of two rows change with what is written: `/` is there only
  for what is said, where it begins something asked of the server.
- The board sends Shift round such a letter, so that typing goes one way for every device.
- While the board is up the round buttons under it are not there for a tap either, and the offers
  and bars it would lie over are not drawn.
- The line being typed says what is asked for, such as "What they say", and not always "Words".

## Consequences

- Letters go by where a key is on a keyboard with the United States layout. Somebody with another
  layout types other letters than the caps show.
- The caps are Latin ones in Arabic too.
