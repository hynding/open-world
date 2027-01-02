# 1892: Corners that only cut trees had are dropped

Date: 2027-01-02. Status: accepted.

## Context

A tree beside a house is cut at the wall, so that no leaf is seen inside. Its triangles went, but the
corners of every leaf that was cut away stayed, a seventh of all corners of trees seen close up.

## Decision

- After a tree is cut at a wall, its corners that no triangle has are dropped.

## Consequences

- Trees close up take up to a tenth less graphics memory where a tile has few, and look the same.
  The mesh of a tile with very many was cut in pieces already, which dropped such corners too.
- That the trees of a tile are made again by a job, some in each step, was found and mended by two
  threads at once. The one in `earth/built/planting.rs` stands.
