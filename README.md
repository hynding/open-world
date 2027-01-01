# open-world

An engine-free framework for large 3D open-world simulations, written in Rust.

This repository holds only the project's own code: the simulation core, the
port interfaces, null adapters, a conformance suite and the runtime that wires
them together. It uses the Rust standard library and nothing else. Engines,
renderers, physics libraries and every other third-party crate live in adapter
crates in [open-world-earth](https://github.com/hynding/open-world-earth),
which builds the first world on top of this one. No real place is named in the
code here: a world says what it is like
([1380](docs/adr/1380-a-world-says-what-its-place-is-like.md)).

## Layout

```
crates/
  core/          the simulation: maths, entities, time, replication, ...
  ports/         one crate per port: traits and plain data, no library types
  adapter-kit/   ow-null (a null adapter per port), ow-conformance and
                 ow-tile-store (tiles from any storage port)
  runtime/       ow-runtime: server and client halves wired to adapters
tools/ow-ci/     the check of dependencies, layers and place names
ci/check.sh      the whole of continuous integration, run locally
docs/adr/        architecture decision records
docs/plans/      the feature plans
.claude/agents/  the nine agent roles
```

Dependencies point inward: runtime, then adapter kit, then ports, then core.
The core crates follow the fixed order in `ci/layers.txt`.

## Checks

```
ci/check.sh         # format, dependency policy, lints, tests, docs, wasm build
ci/check.sh quick   # skip the docs and wasm builds
```

There are no hosted workflows. A change is ready when `ci/check.sh` exits 0.

## Writing an adapter

1. Pick the port crate under `crates/ports/` and implement its trait in a new
   crate in another repository.
2. Run the matching `ow_conformance::check_*` function against it in a test and
   unwrap `Report::into_result()`.
3. Pass it to `ServerPorts` or `ClientPorts` in place of the null adapter. Both
   hold only ports that the runtime calls.

Which adapters there are for each port is listed in
[open-world-earth](https://github.com/hynding/open-world-earth/blob/main/docs/ports-and-adapters.md).

## Status

Much of the plan in `docs/plans/` is built, and some things beyond it.
The plans say what was meant; where they and the code differ, the
decision records in `docs/adr/` say why.

## Licence

MIT. See `LICENSE`.
