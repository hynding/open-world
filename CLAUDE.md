# Working in open-world

Read `docs/plans/architecture-and-roadmap.md` first, then the one area plan for
your task. Decisions are in `docs/adr/`.

## Rules that are enforced

- **Standard library only.** No third-party crate in shipped code, and none in
  `Cargo.lock`. `ow-ci deps` fails otherwise. An exception needs a decision
  record approved by Steve.
- **Dependencies point inward.** runtime → adapter-kit → ports → core, and core
  crates follow `ci/layers.txt`. A new core crate is added to that file with a
  decision record.
- **No real place is named in shipped code.** What a world is like (climate,
  coast, lore, places, phrases) is given by whoever makes it. `ow-ci deps` checks
  the names in `ci/places.txt`.
- **No unsafe, no panics.** `unsafe` is forbidden. `unwrap`, `expect`, `panic!`,
  `todo!` and `dbg!` are denied outside tests. Return typed errors.
- **Everything public is documented**, with units for every number. SI units:
  metres, kilograms, seconds, radians.
- **Time and randomness** come only from `ow_time` and `ow_math::SeededRng`.
  Never read the system clock or a system random source in simulation code.
- **Ports speak plain data.** No library type crosses a port. Every port has a
  null adapter in `ow-null` and checks in `ow-conformance`; extend both when a
  port changes.

## Before you finish

Run `ci/check.sh`. It is the whole of CI; there are no hosted workflows, by
Steve's instruction. Do not skip or weaken a failing test.

## Conventions

- Folders are domains. A domain crate grows `model/`, `rules/`, `ports.rs` and
  `tests/` as it needs them.
- A file or function that holds several things is cut by what they are, into a
  folder beside it: `craft.rs` with `craft/plane.rs`, `craft/afloat.rs`.
- Local frames are right-handed with Y up; cameras and vehicles face -Z.
- World positions are 64-bit (`DVec3`, `Transform::translation`). Narrow to 32
  bits only after subtracting a nearby origin.
- Tunable values live in rule sets or named constants with units, never as bare
  numbers in logic.
- Commit messages say what changed and why, in the imperative.
