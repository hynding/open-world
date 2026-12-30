# 0691: Bodies, faces and clothes are put together from parts

Date: 2026-12-30. Status: accepted.

## Context

Bodies were made of fifteen rigid parts in one build, with one face. The plan asks for a body, a
face, hair and clothing that can be combined.

## Decision

- Each choice of a guise is a part or changes one, made in code: two trunks, with or without a
  belly; seven tops, with a collar, a hood or an open front; four things below; twelve cuts of
  hair; four beards; three hats; two pairs of glasses; two bags.
- Weight widens a part by its own shares and moves shoulders and hips apart (`Part::stretch`,
  `Frames::built`), so five builds need no meshes of their own.
- A skirt hangs from a joint of its own that turns with both thighs and is as deep as they are
  apart. On somebody who sits it lies flat.
- What is on a top is in the colours of its corners, so all tops of one cut share a mesh and a
  material in each colour.
- Eyes, lids and mouth are parts, drawn within 18 m.
- A uniform, a suit for the air, a costume and a helmet hide what would not go with them.

## Consequences

- A person near by is 18 to 26 parts, against 15 to 19.
- Prints have soft edges, about 1 cm wide.
- Nothing bends inside a part: a skirt does not fold and hair does not swing.
