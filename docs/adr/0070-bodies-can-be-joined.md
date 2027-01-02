# 0070: Bodies can be joined

Date: 2026-12-25. Status: accepted.

## Context

A body that falls limb by limb, and later a trailer, a door or a crane,
needs two bodies held together at a point. The physics port had none.

## Decision

- `PhysicsPort::create_joint` joins two bodies at a point given in each
  one's own frame; `remove_joint` lets them go. A joint goes with either of
  its bodies.
- Two kinds: a ball that swings from an axis by so much and twists about it
  by so much, and a hinge with a least and a most angle. Angles are zero when
  the two bodies are turned the same way.
- Bodies that are joined do not collide with each other.
- An adapter says whether it can in `PhysicsCapabilities::joints`; one that
  cannot answers `Unsupported`, as the null adapter does.
- `ow-conformance` hangs, swings, twists and bends joined bodies on every
  adapter that says it can.

## Consequences

- Motors, springs and joints that break are left for what first needs them.
