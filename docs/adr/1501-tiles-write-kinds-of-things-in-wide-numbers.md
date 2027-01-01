# 1501: Tiles write kinds of things in wide numbers

Date: 2027-01-01. Status: accepted. Replaces the last consequence of 1360.

## Context

A built tile wrote what a thing outdoors is in one byte, after the 33 kinds along streets. Room was
left for eight more.

## Decision

The kind is a number as long as it needs to be: one byte below 128 and two below 16,384. Codes are
16 bits wide in memory.

## Consequences

- Tiles of earlier versions are still read.
- A tile grows by one byte for each thing with a kind of 128 or more, which is about 0.2 % for a whole town.
