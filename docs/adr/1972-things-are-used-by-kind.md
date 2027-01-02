# 1972: What a thing can be used for goes by its kind

Date: 2027-01-02. Status: accepted.

## Context

There are about 2,100 models. Code for each of them would never be done.

## Decision

- `ow_built::use_of` says what a model is good for, if for anything: to drink, to eat, to buy a snack, to play,
  to ring, to train, to bounce, to read, to wash, to get warm, to weigh oneself, to ask for one's money, or to
  try out. It serves halls and the street alike.
- Each use has one offer in words, one sound and one effect, in `play/server/uses.rs`.
- What somebody looks at within reach goes before a seat beside it. Anything else is offered only when nothing
  other is to be done there.
- A use that needs power or water says so when there is none.

## Consequences

- A new model is made usable by naming it in one list.
- Uses change a player's body, purse or bag and nothing about the thing, so there is nothing to keep or send.
- Seats, games, telescopes and the like keep rules of their own and are not in the list.
