# 1510: What can be used is told with the player's status

Status: accepted
Date: 2027-01-01

## Context

A new player does not see what `E` would act on until the words come up, and the words do not say
which of two doors is meant. An outline of the model's own shape needs a pass of its own in both
renderers.

## Decision

- **The server says what is offered**: `PlayerStatus.offered` names the thing that `E`
  acts on now, or for a part of the surroundings (a door, a bench) its place, heading and size. Only the server knows that, since it makes the offer.
- **The client draws the corners of its box in the world**, as thin bars that keep their thickness
  on the screen, turned as the thing is and going with it when it moves. They are an ordinary mesh,
  so each renderer shows them, and they are thicker with a dark ground behind text.
- It is shown **with the first steps, always or never**; the first is what a new player gets.

## Consequences

- Play messages become version 126. What is offered costs a few bytes, and only while something is.
- A thing whose place the server cannot give (a whole beach, a call) has words and no corners.
- The box does not follow the shape, and what stands in front of it hides it.
