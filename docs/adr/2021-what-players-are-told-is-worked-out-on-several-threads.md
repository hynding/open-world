# 2021: What players are told is worked out on several threads

Status: accepted
Date: 2027-01-02

## Context

A server steps its world on one thread. With 32 busy players who are far apart, working out which
things each of them sees and what of them changed took 7 ms of a step of 33, and the server fell a
tenth behind.

## Decision

- **`telling.rs` shares the players out among up to four threads** of `std::thread::scope` once the
  step is over. Nothing changes in the world meanwhile, and each player's view is its own, so the
  messages are the same to the byte as from one thread, and they are sent in the same order.
- Where there are few players, or no thread is to be had, as in a page, one thread does it.
- **What takes long asks for distance first.** Which lanes are shut by something broken, what
  gaps there are in the streets and how high a step is are asked of the boxes round things before
  the things.

## Consequences

- That part of a step takes 2 to 3 ms. 32 players who try everything are kept at 30 steps a second
  by four cores that also run the players.
- Past that it is the world's own step that takes the time, and no single part of it.
