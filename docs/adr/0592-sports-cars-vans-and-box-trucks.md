# 0592: Sports cars, vans and box trucks

Date: 2026-12-30. Status: accepted.

## Context

The plan lists sports cars and trucks among the cars. The streets had neither, nor a van.

## Decision

- Three kinds more, each with paints of its own: a low sports car driven at the back, a
  delivery van, and a truck with a box behind its cab. Of 60 cars 4 are sports cars, 5 are
  vans and 2 are trucks.
- They stand at the kerb and drive in traffic like any car. A truck gets the kerb before and
  behind it to itself, and neither trucks nor vans stand side by side in a car park.
- A prompt names what is taken: this van, this truck, this SUV, this pickup, this sports car.
- Vans and trucks have a mesh of their own in `van_mesh.rs`, within the triangles a car may
  have, with the same parts that come off.

## Consequences

- Vans and trucks do not break down in traffic, since pushing one is no work for one person.
- The back of a van or truck holds nothing yet, and nobody works from one.
- Trailers, light trucks with a tipping bed and motorcycles of other kinds are not made.
