# 1894: What each client was sent is kept in boxes of their own

Date: 2027-01-02. Status: accepted.

## Context

A server remembers of every client what it was last sent of each entity. Several times a second it
goes through all of them for the few that a client has compared. With many players that took a
sixteenth of a processor, for nearly all of it was reading past what it did not need.

## Decision

- `PeerView` keeps each `Sent` in a box, so that looking through the numbers reads only numbers.
- How long an entry is gets measured in one buffer for the whole update.
- A snapshot is put in order before it is copied out of the world, not after.
- The world finds the components of a type by the type's own number, without hashing it again.

## Consequences

- What is sent is the same to the byte.
