# 1322: The ground under the eye is asked for all at once

Status: accepted
Date: 2027-01-01

## Context

A tile was asked for once the one above it, half as fine, was there. Under somebody who stands in a
street that is fifteen tiles, one after the other, and each has to be fetched, made and handed over
before the next begins. In a page the ground under the player was among the last to come: after 20 s
of 22.

## Decision

The streamer walks down from the tile that holds the whole area to the finest one under the eye, and
asks for all of those and their neighbours in the same four at once. The coarser still go first.

## Consequences

- On the same machine the ground under the player is there after 10 s, and all there is to see after
  16 s. What is there in the end is the same.
- A tile may now come before the one above it. It waits unseen until that is there too.
