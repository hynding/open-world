# open-world

An engine-free framework for large 3D open-world simulations, written in Rust.

This repository holds only the project's own code: the simulation core, the
port interfaces, null adapters, a conformance suite and the runtime that wires
them together. It uses the Rust standard library and nothing else. Engines,
renderers, physics libraries and every other third-party crate live in adapter
crates in [open-world-earth](https://github.com/hynding/open-world-earth),
which builds the first world on top of this one.

## Layout

```
crates/
  core/          the simulation: maths, entities, time, replication, ...
  ports/         one crate per port: traits and plain data, no library types
  adapter-kit/   ow-null (a null adapter per port), ow-conformance and
                 ow-tile-store (tiles from any storage port)
  runtime/       ow-runtime: server and client halves wired to adapters
tools/ow-ci/     the dependency policy and layering check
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
3. Pass it to `ServerPorts` or `ClientPorts` in place of the null adapter.

## Status

Phase 0 (foundations) of the roadmap in `docs/plans/`. See `docs/adr/` for the
decisions taken so far.

## Licence

MIT. See `LICENSE`.
