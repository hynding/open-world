# 0210: Umbrellas are put up by the client

Date: 2026-12-26. Status: accepted.

## Context

People walked about in the rain as in the sun. A thing in someone's hand that the server
sends is an entity of its own, and rain would add one for most of the people in sight.

## Decision

- The client draws an umbrella over whoever it sees walk while it rains, two people in
  three, each in a colour that goes with who they are. It is a part of the figure, and the
  right arm holds it.
- Whoever stands where they were when the rain began has none up: they may be under a
  roof. Nor has the player, or anybody with something else in their hand.

## Consequences

- Nothing is sent, and rain costs the server nothing.
- Another player who walks in the rain may be seen with one up that they do not know of.
- The wind does not pull at it.
