# 1900: Letters of another script have a key on the board

Date: 2027-01-02. Status: accepted.

## Context

On a touch screen and with a gamepad, words are typed on a board of keys that the game draws itself.
It had the Latin letters alone. Whoever played in Arabic could read the game and not write in it: no
question to a townsperson, no name for a mission, no line to a friend. A keyboard has typed Arabic
since decision record 1117, by the place of its keys.

## Decision

- **A key changes the letters**, where the language has others than the Latin ones. It says the
  other letters' first ones, and is the key that changes them on a keyboard: the left Alt.
- **The Arabic board follows the order of the alphabet's usual keyboard**, in rows of up to twelve.
- **Digits and marks stay where they were.** The question mark is the Arabic one.
- **The mark of a gamepad goes to the nearest key** of a row of another length.
- **Whoever plays in Spanish or English sees the board as it was.**

## Consequences

- A further script is a further `Alphabet`, with its rows in `devices/board.rs`.
- Letters with marks over them, such as the Spanish ñ, are not on the board.
