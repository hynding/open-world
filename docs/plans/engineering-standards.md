# Open World Earth: engineering standards
_Mirrored from the plan document at https://claude.ai/artifact/6xFx8kXYSTBgd2TdFazJU9 on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

These are the rules every change must meet before it merges. CI enforces the ones a machine can check, and the Architect and QA agents review the rest. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Dependency policy

| Repository | Allowed in shipped code | Enforced by |
| --- | --- | --- |
| `open-world` | The Rust standard library only. No third-party crate of any kind | A CI check on every crate’s dependency list |
| `open-world-earth` adapters | The one library the adapter wraps, plus what that library needs | Review, and a licence check on every dependency |
| `open-world-earth` apps and pipeline | Adapters and tooling libraries | Licence check |
| Both, for tests and tools only | Test and benchmark libraries | Kept out of shipped builds |

This is the strict reading of the rule that every third-party library sits behind an adapter. It has three consequences, each planned for:

- `open-world` has its own small maths crate, `ow-math`, for vectors, matrices and rotations in 64-bit and 32-bit forms.
- Reading and writing data files goes through a codec port. The parsers are adapters in `open-world-earth`.
- Parallel work goes through a task port, so the core describes jobs and an adapter schedules them.

An exception needs a decision record approved by Steve.

## Code rules

| Rule | Detail |
| --- | --- |
| Formatting | `rustfmt` with the default style; CI fails on any difference |
| Lints | `clippy` with warnings as errors |
| Unsafe code | Forbidden in `open-world`. In adapters, allowed only where the wrapped library requires it, with a comment explaining why it is sound |
| Errors | Typed error values. No panics in library code: no `unwrap` or `expect` outside tests |
| Naming | Domain words from the plans, used the same way everywhere. No abbreviations beyond common ones |
| Functions and modules | Small, single purpose. A file that needs a table of contents is split |
| Public items | Every public type, trait and function has a documentation comment with units for every number |
| Units | SI units throughout: metres, kilograms, seconds, radians. Unit types where a mix-up is likely |
| Comments | Explain why, not what. No commented-out code |
| Magic numbers | Tunable values live in rule sets or definitions, never in code |
| Time and randomness | Only through the clock and seeded random sources, never from the system directly |

## Structure rules

- Folders are domains. Each domain crate has `model/`, `rules/`, `ports.rs` and `tests/`.
- Dependencies point inward: apps to adapters to ports to core. Core crates depend only on other core crates lower in a fixed order.
- A domain owns its data. Other domains read it through that domain’s functions, not its fields.
- Systems are pure where possible: state in, state and events out.

## Testing

| Kind | What it covers | Runs |
| --- | --- | --- |
| Unit tests | Every rule and model in the core | Every change |
| Property tests | Maths, coordinates, tile addressing, save round trips | Every change |
| Conformance suite | Every adapter against its port | Every change to a port or adapter |
| Known-answer physics | Hand-calculable results under the Realistic rule set | Every change to physics or vehicles |
| Headless scenarios | Scripted play through each feature and its edge cases | Every change |
| Browser tests | The web client in a real browser through Playwright | Every change |
| Screenshot comparison | Fixed views against approved images, on native and web | Every change to rendering or content |
| Performance paths | Fixed camera paths with frame time and memory limits | Every change |
| Soak tests | Hours of simulated time for leaks and drift | Nightly |

A feature is done when its sub-features work on native and web, its edge cases have tests, and its plan is updated to match what was built.

## Change process

1. One task, one branch, one pull request, small enough to review in one sitting.
2. The pull request names its catalogue feature, its plan, and any decision record.
3. CI must pass in full. A failing or flaky test is fixed, never skipped.
4. The Architect agent reviews boundaries and the QA agent reviews behaviour.
5. Steve reviews and merges.
6. Commit messages say what changed and why, in the imperative.

## Decision records

A decision record is a short file in `docs/adr/` with the context, the options, the decision and its consequences. One is required for a new or changed port, a new dependency, a format change, and any exception to these standards.

## Versions and releases

- The Rust toolchain version is pinned in each repository.
- Third-party versions are pinned and upgraded in dedicated pull requests.
- `open-world` follows semantic versioning, and `open-world-earth` pins the version it builds against.
- Every data format carries a version number and a migration.

## Security and privacy

- No secrets in the repositories. Keys come from the environment.
- Scripts and packages run sandboxed with declared permissions.
- Telemetry is off unless the player opts in.
- Every dependency and asset has a recorded licence, and CI fails without one.
