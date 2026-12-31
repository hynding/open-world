# 0881: Words a player types change what is said and nothing else

Status: accepted. Builds on 0880.

## Context

Players want to ask in their own words. The game has a line to type in, for chat. A recording of
play holds the controls of each player and nothing they typed.

## Decision

- **While a player talks with somebody of the town, what they type is meant for that person.** The
  lobby hands it to the play server (`InTalk`, `SaidInTalk`) and shows it to the player alone.
  Commands, and lines to the player's group, go where they always went.
- **The words are made out by `ow_agents::understand`**: a list of words and turns of phrase in
  English and Spanish, and the names of places and shops near by. It is a function of the text, with
  no model and no service. What it does not make out gets an honest "I don't follow".
- **A typed line changes `said` and nothing else**: not the page, not the choices and not the
  world. Trade, work and gifts stay lines to choose. So a recording made without the words plays
  out the same.
- **Choosing "Say it in your own words" opens the line to type in** on the player's own side; the
  server does nothing.

## Consequences

- Arabic is not understood: the game's line takes Latin letters only. The list asks the same things.
- A player who talks with somebody cannot chat with everybody until they leave, except by `/g`.
