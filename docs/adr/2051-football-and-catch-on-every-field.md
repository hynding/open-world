# 2051: Football, and catch where a field is too small

Status: accepted
Date: 2027-01-02

## Context

Football fields stood empty, and so did diamonds that the map has too small or cut short for
nine players.

## Options

1. Stretch the fields until a full game fits.
2. A game of fewer players, and something smaller where not even that fits.

## Decision

The second. On football fields six play six, a touch stops whoever has the ball, each side has
four tries, and seven points are had for a touchdown (`football.*`). On a diamond a full
baseball game is played where its corner and fences leave room, which is looked for from the
corner of the field as well as from its middle. Where there is none, four friends stand in a
ring and throw a ball (`catch.*`). A player joins either.

## Consequences

- `GameCourt` says how wide the ring is, if there is one, in `ring_m`.
- Diamonds whose home plate was guessed wrong are drawn where the game is played now.
- There is no kicking, no tackling to the ground, and no score once everybody near has left.
