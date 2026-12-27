# 0231: A live material can change its colour and its roughness

Date: 2026-12-27. Status: accepted.

## Context

A wet street is darker than a dry one and shines. All streets are drawn with one
material, made once. The render port could only make another, and then every tile would
have had to be placed again, as often as the street dries a little.

## Decision

- The render port has `set_material_look`: another base colour and another roughness for
  a material that is in use. Everything drawn with it changes with it.
- Only these two can change. Pictures, ripples, sway and grain decide in the adapters how
  a material is drawn at all, and stay as they were made.
- Streets follow the wetness of the ground in 24 steps, so that nothing is sent to the
  renderer while nothing can be seen to change.

## Consequences

- Every render adapter has one more call, and the conformance checks cover it.
- Grass, sand and roofs still look the same wet and dry: each tile of terrain has its own
  material.
