# 1652: The server says what a picture is of

Status: accepted
Date: 2027-01-01

## Context

The phone's pictures are made and kept by the client. A mission needs to know what is in one.

## Decision

- **The client sends that it took a picture and how wide its lens was**, never what is in it.
- **The server works out** whether a sight, an object or a person was in the frame, large enough, and
  with nothing in front of it. Something that stands in the line close to the middle of a sight is taken
  for the sight itself.

## Consequences

- Play messages take a new number. The picture itself still never leaves the player's machine.
- A sight is a point with a size, so anything on the map can be one without a model of its own.
