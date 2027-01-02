# Open World Earth: tools, modding and extensibility
_Mirrored from the plan document at https://claude.ai/artifact/BHoC5qHmgTdARqzDVRmnaV on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The project is built to be extended at seven defined points, from a changed number in a rule set to a whole new region or library, and the same tools the agents use to build the world are the tools others use to extend it. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Extension points

| Point | What can be added or changed | Skill needed | Where it lives |
| --- | --- | --- | --- |
| Rule sets | Constants, material properties, presets, event frequencies | Editing a data file | A package |
| Definitions | Items, vehicles, animals, plants, occupations, shops, event types | Editing data files | A package |
| Models and sounds | New models with parts and break data; new sound sets | 3D or audio authoring | A package |
| Scripts | New behaviours, activities, missions, interface panels | Rhai scripting | A package |
| Scenarios and world states | Saved sets of events, cell states and starting conditions | The scenario editor | A package |
| Regions | A new part of the Earth, or another planet | Running the pipeline with a region file | `open-world-earth` or a sibling repository |
| Adapters | A different renderer, physics library, data source, network service, voice or dialogue service | Rust | A crate that passes the conformance suite |

## Packages

A package is a folder with a manifest that names its version, the interface version it needs, its dependencies and its permissions.

- **Load order and overrides.** Packages load in dependency order, and a later one can override a named definition from an earlier one. Conflicts are reported, not silently resolved.
- **Sandboxed scripts.** Scripts see only the scripting interface. Each package declares what it needs, such as reading the world, changing the world, or drawing interface, and has processor and memory limits.
- **Multiplayer.** The server lists the packages and versions in use, and clients load the same set before joining.
- **The base game is a package.** Everything the project ships uses the same format, which keeps the format honest.

## Scripting interface

| Area | What scripts can do |
| --- | --- |
| Events | Listen for and raise events; define new event types |
| Entities | Find, create, change and remove entities and their parts |
| World | Query ground, water, weather, time, navigation and cell state |
| People and animals | Give goals, set schedules, start conversations |
| Player | Read intents, grant items, show prompts, move the camera |
| Interface | Add panels, markers and notifications |
| Storage | Save and load the package’s own data with a save |

The interface is versioned. A change that would break existing scripts raises the major version and is announced one release ahead.

## Tools

| Tool | Purpose | Phase |
| --- | --- | --- |
| Earth pipeline | Builds tiles for a region from source data | 1 |
| Model pipeline and validator | Converts, checks and optimises models | 0 |
| Headless runner | Runs the simulation without graphics for tests, servers and batch experiments | 0 |
| Debug console and inspectors | Inspect and change any entity, port and budget while running | 1 |
| Performance display and capture | Time per system, memory per budget, recorded camera paths | 1 |
| Free camera and teleport | Move anywhere, any time of day and weather | 1 |
| World state and scenario editor | Place events, swap cell states, set conditions, save as a scenario | 4 |
| Rule set editor | Change values with live effect and range checks | 4 |
| Replay viewer | Step through the event log | 4 |
| Package tool | Create, check, version and bundle packages | 4 |
| Region builder | A guided setup for a new region | 7 |
| Documentation generator | Builds reference pages from port, definition and scripting interfaces | 0 |

## Planned ports beyond the first set

The port list is expected to grow. Each of these is optional and has a null adapter.

| Port | Purpose |
| --- | --- |
| Dialogue | Scripted trees first; language models later |
| Voice | Recorded lines, speech generation, voice chat |
| Accounts and social | Sign-in, friends, invitations |
| Cloud storage | Saves and packages across devices |
| Haptics | Controller rumble, wheels, other devices |
| Extended reality | Headsets and hand controllers |
| Telemetry | Opt-in performance and crash reports |
| Live data | Real weather, tides, traffic, flights |

## Reuse beyond Earth

`open-world` assumes nothing about the planet. The ellipsoid size, gravity, atmosphere, day length and data sources are all parameters, so the same framework can run a fictional world or another planet with a different product repository.

## Stability rules

- Ports, definition formats and the scripting interface follow semantic versioning.
- Every format carries a version, and migrations upgrade old data on load.
- Deprecated features keep working for at least one major version and log a warning.
- The conformance suite is the definition of a port. An adapter that passes it is supported.

## Edge cases

- Two packages that override the same definition are flagged, and the player chooses.
- A save that uses a missing package loads with placeholders and a clear warning.
- A script that exceeds its limits is stopped and reported without stopping the world.
- A package built for an older interface version runs through a compatibility layer or is refused with a reason.

## Decisions

- **Sharing packages.** Packages are shared as folders or files outside the client at first. An in-client browser is a later addition on the cloud storage port.
- **Building mode.** A phase 7 extension, built on the assembly connections and the scenario editor.
