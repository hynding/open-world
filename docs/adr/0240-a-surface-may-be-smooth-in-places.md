# 0240: A surface may be smooth in places

Date: 2026-12-27. Status: accepted.

## Context

Walls are drawn with a picture that has their windows in it, but the whole
wall had one roughness. Glass was as matt as the stucco round it, and no
window ever mirrored the sky or flashed in the sun.

## Decision

A material of the render port may name a third image, `roughness_texture`,
whose green channel is multiplied into the roughness. That is where glTF
keeps it too. The pictures of walls come with one: glass keeps about an
eighth of the wall's roughness, a blind behind glass a third.

A renderer that cannot do this draws the surface with its one roughness, as
the small wgpu adapter does.

## Consequences

- Windows mirror the sky, most of all along a street, and flash in low sun.
- The picture takes 5 MB more of the memory of the graphics card.
- What is mirrored is the renderer's own affair (open-world-earth 0027).
