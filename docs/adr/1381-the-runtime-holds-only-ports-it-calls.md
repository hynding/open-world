# 1381: The runtime holds only the ports it calls

Status: accepted
Date: 2027-01-01

## Context

`ServerPorts` and `ClientPorts` had places for every port of the plan. Five of them were never
called: storage, navigation and data decoding on the server, storage and animation on the client.
Whoever put an adapter there saw it start and do nothing, and could not tell why.

## Decision

A port has a place in those two sets when the runtime calls it. The five are taken out. The port
crates, their null adapters and their conformance checks stay, so that an adapter can be written
and tested first, and the place comes back with the code that calls it.

Storage is used in many places, but there is no one store: saves, settings, pictures and runs are
each given theirs, as with `Client::keep_settings`.

## Consequences

- An adapter that is put in place is used.
- Code that set one of the five has to drop that line.
