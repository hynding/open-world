# 1590: What happens at once is told by the server, and what goes on is worked out from what is shown

Date: 2027-01-01. Status: accepted.

## Context

The features of 1 January came without sounds of their own or borrowed others: a tree that fell
over a road was wood that broke, twice; the saw of a fire crew was a hammer; flaps, barriers,
cameras, air horns and animals at odds were silent. Each can be made known to a player in two
ways: the server says that something was heard, or the client works it out from the figures,
the status and the map it has anyway.

## Decision

- What happens in one moment, and only the server knows when or how hard, is a `NoiseKind`:
  wheels on a runway, a bike that lands, a tree that gives way and one that comes down, a saw
  (said anew each second), an air horn, and the voices of animals that meet a rival. The play
  messages change for it.
- What goes on for a while is worked out by each client: the motor of the flaps and the hook of
  the wheels from how the aeroplane is rigged, the motor of a barrier from its arm that turns,
  cowbells and cameras from who stands by an arch or a carpet, and fans, pumps, vanes and hens
  from what stands near by.
- The engine of a bike is not told of: it races because its front is up or its wheels are off
  the ground, which everybody sees.
- The energy of a splash counts where it is given. Something that falls off a dock sounds as
  large as it is, and a coin in a fountain hardly at all. A splash without one sounds as before.

## Consequences

- A server without the new kinds cannot be joined, as with every change of the play messages.
- Animals are heard only when one of them strays. Neighbours who hold their own ground side by
  side would otherwise never be quiet.
- Everything that has a place goes through the head for headphones by itself. What the player
  does with their own craft has none and stays in the middle.
