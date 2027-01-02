# 2001: Shoals of fish draw birds and dolphins

Date: 2027-01-02. Status: accepted.

## Context

Birds, dolphins and sea lions shared the bay and took no notice of each other.

## Decision

- A shoal of small fish comes up off the coast now and then. Where and when follows from the place and the
  clock alone (`shoals_near`), so the server, every player and the sound agree without a message.
- On each client it is a dark patch that shivers and splashes, a wheel of birds over it, and, from under
  water, a ball of fish (`earth/shoals.rs`).
- On the server gulls, pelicans, dolphins and sea lions that are within reach go to it, each with a lot of its
  own, so that some stay where they are. No bird is called at night.

## Consequences

The wheel of birds is drawn by each client and is not the server's animals. Those that come are added to
it. A shoal lasts a few minutes, so a boat can reach one that is seen from the beach.
