# 1894: What a client was sent is gone through once

Date: 2027-01-02. Status: accepted.

## Context

A server remembers of every client what it was last sent of each entity. A client says several
times a second which parts of that it holds, and for each answer the server went through all of it.
With 32 players that took a sixteenth of a processor.

## Decision

- Answers are sorted by the part they are of, and what was sent is gone through once for all.
- How long an entry is gets measured in one buffer for the whole update.
- A snapshot is put in order before it is copied out of the world, not after.
- The world finds the components of a type by the type's own number, without hashing it again.

## Consequences

- What is sent is the same to the byte.
- Keeping each record in a box of its own was tried. Updates then took longer, for they do read
  nearly all of each record.
