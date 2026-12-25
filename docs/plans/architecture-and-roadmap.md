# Open World Earth: architecture and roadmap
_Mirrored from the plan document at https://claude.ai/artifact/SCNaq8LfFq9aHgf1YYYzFK on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

## Summary

The simulator is planned as a ports-and-adapters Rust workspace split across the two repositories, delivered in eight gated phases that start with a streamed terrain slice of Santa Monica and Pacific Palisades. Nothing is built yet, and building starts only when Steve gives the go-ahead. The open questions have been decided on his behalf, as he asked, and are listed with reasons in the decision log.

The decisions to review:

- **Repository split.** `open-world` holds only the project’s own code: the core, the port interfaces and an adapter kit. `open-world-earth` holds every third-party library, each wrapped in its own adapter crate, plus the data pipeline, regional content and the native, web and server apps.
- **Core rule.** `open-world` depends on no engine, renderer, physics or network library, Bevy included. A library is replaced by writing one new adapter crate against the same interface.
- **First adapters.** Bevy 0.20 on wgpu for rendering, Rapier for physics, glTF and 3D Tiles for models, lightyear for networking, Rhai for scripting. All are MIT or Apache licensed.
- **Load only what is needed.** The world streams in cells around the player, with detail levels that run from full models up close to coarse terrain many kilometres away. Draw distance and detail are set from the hardware or browser in use.
- **Open data first.** Terrain from USGS 3DEP, imagery from NAIP, buildings and roads from Overture Maps and OpenStreetMap. Paid sources such as Google Photorealistic 3D Tiles plug in later through the same geodata port.
- **Pacific Palisades before the fire.** The base world shows the area before January 2025. Layouts and models are swappable states, so a fire and its aftermath can be played as scenarios.
- **Web is a real target with a lower fidelity tier.** Ray tracing, mesh shaders and multithreading are native-only today, so quality tiers are designed in from phase 0.
- **Nine agent roles.** Planner, Architect, Builder and QA work each phase as a loop, supported by five specialist roles. Steve approves phase starts, port changes and merges.

Games like Grand Theft Auto and Just Cause are built by teams of hundreds over many years. This plan targets a vertical slice that proves every system on two neighbourhoods, then widens the area.

## Plan documents

This document is the index. Each feature area has its own short plan, so a person or an agent working on one area reads only that plan and this one.

| Document | Covers |
| --- | --- |
| [Feature catalogue](feature-catalogue.md) | All 169 features in 16 areas, each with sub-features, phase and plan |
| [Decision log](decision-log.md) | Every decision with its reason, the ones that are costly to reverse, and what still needs Steve |
| [Player character and traversal](player-character-and-traversal.md) | Walking, climbing, swimming, diving, parachute, wingsuit, jetpack, grappling hook, cameras |
| [Vehicles](vehicles.md) | Cars, two-wheelers, boats, helicopters, planes, submersibles and rail |
| [Interaction, equipment, people and shops](interaction-equipment-people-and-shops.md) | Using objects and props, inventory, shops, interiors, activities, conflict |
| [Controls, interface and accessibility](controls-interface-and-accessibility.md) | Default controls for every mode, devices, displays, menus, accessibility |
| [World viewer from globe to street](world-viewer.md) | The globe from space, map mode, search, routes, global data |
| [Terrain, ground and water](terrain-ground-and-water.md) | Height, ground materials, cliffs, tunnels, beaches, ocean, surf, tides, underwater, flooding |
| [Weather, sky, climate and time](weather-sky-climate-and-time.md) | Calendar, sun and stars, atmosphere, clouds, weather states, wind, seasons |
| [Plants, animals and ecosystems](plants-animals-and-ecosystems.md) | Habitats, local plant and animal species, behaviour, populations |
| [People, behaviour and society](people-behaviour-and-society.md) | Population, schedules, needs, crowds, occupations, emergency services, rules |
| [Structures and the built environment](structures-and-the-built-environment.md) | Buildings, interiors, landmarks, roads, transit, utilities, street furniture |
| [3D model library](model-library.md) | About 3,460 planned models, what each carries, budgets, sources, pipeline |
| [Assemblies, moving parts and deconstruction](assemblies-moving-parts-and-deconstruction.md) | Connections, working mechanisms, taking apart, breaking, collapse, debris |
| [Realistic and customisable physics and events](physics-and-events.md) | Rule sets, physical systems, tests that keep them accurate |
| [Events and world patterns](events-and-world-patterns.md) | Daily to yearly rhythms, the event catalogue, chains, emergency response, pacing |
| [Scenarios and missions](scenarios-and-missions.md) | Scenario types, triggers and stages, mission patterns, headless experiments, scenarios as tests |
| [Audio](audio.md) | Positioned sound, ambience, physical and vehicle sound, voices, music |
| [Rendering and performance engineering](rendering-and-performance.md) | Quality tiers, hardware acceleration, frame budgets, techniques with sources, measurement |
| [Multiplayer, saves and persistence](multiplayer-saves-and-persistence.md) | Authority, prediction, interest management, world changes, saves |
| [Adapters and formats](adapters-and-formats.md) | Every port with its first and later adapters, graphics back ends, model, texture, geodata and audio formats |
| [Earth data pipeline](earth-data-pipeline.md) | Sources and licences, pipeline stages, cell packages, hosting |
| [Tools, modding and extensibility](tools-modding-and-extensibility.md) | Seven extension points, packages, scripting interface, tools, future ports |
| [Engineering standards](engineering-standards.md) | Clean code rules, the standard-library-only core, testing, reviews, continuous integration |
| [AI agents and workflow](ai-agents-and-workflow.md) | The nine agent roles, their hand-offs, and what needs Steve’s approval |
| [Edge cases and resilience](edge-cases-and-resilience.md) | Cross-cutting failure cases and their handling |
| [Research references](research-references.md) | Papers, talks and open projects behind each design |

Together these plan the mechanics of a modern open-world action game and the living world around them. The mechanics are finite and each has a phase. The amount of content built on them, such as models, interiors and missions, is what grows with effort. Nothing in the catalogue is ruled out up front; features that arrive late still have their data formats and ports defined early, so adding them does not force rework.

When building starts, each plan is also saved as a Markdown file under `docs/plans/` in the repositories, so the agents read them alongside the code.

## Current state of the repositories

Both repositories are empty starting points with a single initial commit each, so the plan has no existing code to preserve.

| Repository | Contents today | Licence |
| --- | --- | --- |
| [hynding/open-world](https://github.com/hynding/open-world) | README with a title only, a Rust `.gitignore` | MIT |
| [hynding/open-world-earth](https://github.com/hynding/open-world-earth) | README with a title only, a Rust `.gitignore` | None yet |

`open-world-earth` gets an MIT licence file when building starts. Baked map data is published separately under ODbL, because OpenStreetMap-derived data carries share-alike terms (see Risks).

## Architecture

The architecture is hexagonal: an engine-free core defines what the simulation needs, and adapter crates supply it from specific libraries.

*Diagram: Every dependency points down to an engine-free core (architecture · 3 layers, dependencies point down)*

The apps choose which adapters to load, adapters implement the ports, and nothing in the core imports a library that could be swapped.

The rules that keep the design swappable:

- **Ports speak in plain data.** A port is a Rust trait plus simple message types such as `MeshHandle`, `BodyId` or `TileKey`. No Bevy, Rapier or wgpu type crosses a port.
- **Every port ships a null adapter on day one.** The null adapters let the simulation run headless, which gives fast tests and a dedicated server without a GPU.
- **A port is not called stable until it has two real adapters.** Avian as a second physics adapter and a paid geodata source are the first planned proofs.
- **The simulation runs as server and client halves, even in single player.** The network port starts with an in-process loopback adapter, so multiplayer later is an adapter change and not a rewrite.
- **Quality tiers are capabilities, not platform checks.** Each render adapter reports what it supports, and the core picks ray traced, standard or web tier from that report.
- **Dependency direction is enforced by CI.** A check fails the build when a core crate gains a dependency on an adapter or an engine.

Third-party libraries live only in `open-world-earth`. `open-world` carries no Bevy crate, not even `bevy_ecs`: it defines its own small entity and component interface, and the Bevy adapter maps that interface onto Bevy’s entity store. `open-world` also ships an adapter kit, which holds the null adapters and a conformance test suite that every adapter must pass. A new library is supported by writing one crate that passes that suite.

The rule is applied in its strictest form: the shipped code in `open-world` uses only the Rust standard library. It has its own small maths crate, file parsing goes through a codec port, and parallel work goes through a task port. Libraries used only by tests are allowed, and any exception needs a decision record that Steve approves. The reasoning is in [Engineering standards](engineering-standards.md), and every port with its adapters and file formats is listed in [Adapters and formats](adapters-and-formats.md).

## World streaming and draw distance

The client never loads the whole world. It holds only the cells near the player at full detail and progressively coarser stand-ins out to the horizon, and the amount it holds is set by the device.

The rules live in the core crate `ow-world`, so every renderer and data source follows them:

- **Cells in a quadtree.** The world is cut into square cells at several sizes. Each cell is a separate file with its own models, textures, collision and navigation data.
- **Detail chosen by screen error.** A cell is swapped for its more detailed children when its simplification would be visible as more than a set number of pixels. That pixel threshold is the main quality dial.
- **Prioritised, cancellable loading.** Requests are ordered by what is on screen, where the player is heading and how fast. Stale requests are cancelled, and loading never blocks a frame.
- **Fixed memory budgets.** Geometry and textures each have a budget. The least recently used cells are evicted first, and textures stream by resolution level.
- **Local caching.** Native clients cache tiles on disk and browsers cache them in browser storage, so a revisited area loads without the network.
- **Simulation follows the same rings.** Collision, physics and full behaviour run only near players. Distant traffic and wildlife are simulated as counts and flows.
- **Precision at any distance.** A floating origin keeps coordinates exact however far the player travels.

The detail chain, with default distances that scale with the quality tier:

| Distance from the player | What is drawn | What is simulated |
| --- | --- | --- |
| 0 to 150 m | Full models, props, interiors where they exist | Physics, destruction, full behaviour |
| 150 m to 1 km | Simplified models, merged props, flat stand-ins for trees | Simplified movement, no collision |
| 1 to 5 km | One merged, baked mesh per city block | Traffic and crowds as flows |
| 5 to 30 km | Terrain with building silhouettes and low-resolution imagery | Weather and time of day only |
| 30 km to the horizon | Coarse terrain, ocean and atmosphere | Weather and time of day only |

The farthest band matters here: on a clear day the Santa Monica Mountains, the downtown skyline and Catalina Island are all visible from the coast.

Detail is matched to the device in three steps:

1. **Probe at startup.** The render adapter reports the GPU, its memory limits and its features. In a browser the platform adapter adds the WebGPU limits, device memory and processor count.
2. **Pick a tier.** The core maps that report to a tier that sets the pixel threshold, the memory budgets and the distance bands. The player can override it.
3. **Adjust while running.** A governor watches frame time and memory, and tightens or relaxes the pixel threshold to hold the frame target.

Every cell is stored by location, layer and state. A state is a named version of the cell, such as before the fire, burning or aftermath, so a scenario swaps the affected cells without reloading anything else.

## Domain-driven structure

Each repository is a Cargo workspace whose top-level folders are domains, not technical layers. A domain folder holds its own model, rules, port traits and tests.

`open-world`, the framework:

```text
open-world/                Rust standard library only, no third-party code
  crates/
    core/
      ow-math/         vectors, matrices, quaternions, numerics
      ow-geo/          coordinates, ellipsoid maths, tile addressing
      ow-entity/       the project's own entity and component interface
      ow-world/        streaming cells, detail levels, budgets, tiers
      ow-viewer/       globe and map cameras, labels by zoom
      ow-time/         simulation clock, sun, moon, day and season
      ow-rules/        rule sets, presets, valid ranges
      ow-weather/      weather state, wind, transitions
      ow-ocean/        waves, tides, buoyancy queries
      ow-ecosystem/    vegetation, wildlife, populations
      ow-procgen/      rule-based placement of buildings, plants and props
      ow-character/    traversal modes, stats, camera rigs
      ow-vehicles/     land, air and water vehicle models
      ow-input/        input intents and control modes, device-free
      ow-ui/           interface model: prompts, menus, map and markers
      ow-interaction/  affordances, props, carrying
      ow-inventory/    items and equipment
      ow-economy/      money, shops, prices
      ow-agents/       people, traffic, behaviour, dialogue
      ow-nav/          road graph, navigation queries, routes
      ow-assembly/     parts, joints, mechanisms, taking apart
      ow-destruction/  damage, fracture rules, fire spread
      ow-conflict/     weapons, damage to people, limits by rule set
      ow-events/       event catalogue, chains, pacing
      ow-scenario/     scenarios, stages, triggers, measurements
      ow-audio/        sound events and zones, no playback
      ow-session/      players, authority, replication
      ow-save/         save format, versions, migration
      ow-packages/     package manifests, dependencies, validation
    ports/
      ow-port-render/    ow-port-physics/  ow-port-animation/
      ow-port-models/    ow-port-codec/    ow-port-geodata/
      ow-port-storage/   ow-port-net/      ow-port-script/
      ow-port-audio/     ow-port-ui/       ow-port-platform/
      ow-port-task/      ow-port-nav/      ow-port-telemetry/
      ow-port-dialogue/  ow-port-voice/
    adapter-kit/
      ow-null/         null adapter for every port
      ow-conformance/  test suite every adapter must pass
    runtime/
      ow-runtime/      wires ports to whichever adapters an app supplies
  docs/adr/            architecture decision records
  docs/plans/          the feature plans, one file per area
  .claude/agents/      the nine agent role definitions
```

`open-world-earth`, the product:

```text
open-world-earth/          all third-party libraries live here
  crates/
    adapters/
      earth-render-bevy/    earth-physics-rapier/  earth-physics-avian/
      earth-models-gltf/    earth-codec-serde/     earth-geodata-3dtiles/
      earth-storage-http/   earth-net-lightyear/   earth-script-rhai/
      earth-audio-kira/     earth-ui-egui/         earth-anim-bevy/
      earth-nav-recast/     earth-tasks-bevy/      earth-telemetry-tracy/
      earth-platform-native/                       earth-platform-web/
    earth-regions/     region definitions, starting with Santa Monica
                       and Pacific Palisades
    earth-sources/     one module per data source: 3DEP, NAIP,
                       Overture, OpenStreetMap, NOAA and others
    earth-pipeline/    command line tool: source data in, tiles out
    earth-assets/      model library pipeline: Blender sources in,
                       glTF and KTX2 out, budgets checked
    earth-content/     scenarios, world states and tuning per region
  packages/
    base/              the base content package: models, definitions,
                       rule sets, scenarios
  apps/
    client-native/     desktop build
    client-web/        WebAssembly build and its web page
    server/            headless dedicated server
  data/                small fixtures only; real tiles live in storage
  docs/adr/
  docs/plans/
  .claude/agents/
```

Within a domain crate the layout repeats: `model/` for types, `rules/` for behaviour, `ports.rs` for what the domain needs from outside, and `tests/`. `open-world-earth` consumes `open-world` as a pinned git dependency, so the framework can be versioned and reused for other worlds.

## Recommended libraries per adapter

Every first adapter is open source under MIT or Apache terms, and each port names the paid option it should accept later.

| Port | First adapter | Second adapter | Paid or premium swap later |
| --- | --- | --- | --- |
| Rendering and app host | [Bevy 0.20](https://bevy.org/news/bevy-0-20/) on wgpu, which targets Vulkan, Metal, DirectX 12 and WebGPU | A custom wgpu renderer, only if Bevy limits tile streaming | DLSS through Bevy’s `dlss_wgpu`, FSR |
| Large-world coordinates | [big\_space](https://github.com/aevyrie/big_space) integer grids with a floating origin | The core’s own origin shifting in `ow-geo` | None needed |
| Physics | [Rapier](https://github.com/dimforge/rapier), which runs standalone and has 64-bit builds | [Avian](https://docs.rs/avian3d) | Havok is the paid option. Jolt and PhysX are open source and can also be adapters |
| Models | glTF 2.0 with KTX2 and Basis textures | OpenUSD import in the offline pipeline | SpeedTree, Houdini, licensed model libraries |
| Geodata streaming | A 3D Tiles reader written for this project | Plain quadtree tiles from the pipeline | Google Photorealistic 3D Tiles, Cesium ion |
| Networking | [lightyear 0.31](https://github.com/cBournhonesque/lightyear), with UDP, WebTransport, WebSocket and Steam transports | bevy\_replicon with renet2 | Steam, Epic Online Services, managed server hosting |
| Scripting | Rhai, a pure Rust language that also runs in WebAssembly | Lua, or WebAssembly modules | None needed |
| Audio | Kira | Bevy’s built-in audio | Wwise, FMOD |
| Navigation and crowds | A Rust navmesh crate chosen in phase 4 | Recast through bindings | Commercial crowd middleware |
| Debug interface | egui | Bevy’s Feathers widgets | None needed |

Why these picks:

- **Bevy for rendering.** It is the most active Rust engine, and version 0.20 added mesh shaders, a faster real-time path tracer called Solari, and DLSS. It also brings atmosphere rendering, glTF loading and WebGPU output that would otherwise be months of work.
- **Rapier before Avian.** Rapier does not depend on Bevy, so it suits a neutral physics port and a headless server. Avian is built into Bevy’s ECS and becomes the second adapter that proves the port.
- **lightyear for networking.** It is current with Bevy 0.20 and covers prediction, rollback, interpolation and browser clients through WebTransport.
- **A project-owned 3D Tiles reader.** No mature Rust crate exists. The closest public effort is a [Bevy-based prototype](https://community.cesium.com/t/experimenting-with-a-mini-cesium-implementation-in-rust/46753) that its author calls very early stage and has not open sourced.

What the web tier loses today:

- WebGPU ships by default in Chrome on Windows, macOS and Android, in Safari 26, and in Firefox on Windows and macOS, per the [implementation status page](https://github.com/gpuweb/gpuweb/wiki/implementation-status). Firefox on Linux and Android does not ship it yet, and Chrome on Linux covers only some GPUs.
- Mesh shaders and Solari ray tracing are native-only.
- Browser builds run mostly on one thread, so the web tier needs lower draw distances and simpler crowds.

Versions confirmed on 18 December 2026 are Bevy 0.20 and lightyear 0.31. The pages I read list big\_space 0.13 for Bevy 0.19 and Avian 0.6 for Bevy 0.18, so phase 0 must confirm each has a Bevy 0.20 release before versions are pinned. Rhai, Kira, egui and the navigation options are recommended from prior knowledge and are also confirmed in phase 0.

## Earth data pipeline for Santa Monica and Pacific Palisades

The first region is generated offline from open datasets into streamable tiles, and the same tiles serve the native and web clients.

| Layer | Open source to start | Licence | Paid swap later |
| --- | --- | --- | --- |
| Terrain height | USGS 3DEP elevation and lidar | US public domain | Commercial high-resolution elevation |
| Ground imagery | USDA NAIP aerial imagery | US public domain | Nearmap, Maxar |
| Buildings | [Overture Maps buildings](https://docs.overturemaps.org/guides/buildings), which merge OpenStreetMap, Microsoft, Google and Esri footprints with heights | ODbL | Google Photorealistic 3D Tiles |
| Roads, paths, land use | OpenStreetMap | ODbL | HERE, TomTom |
| Sea floor and coastline | NOAA coastal elevation models | US public domain | None needed |
| Trees and street furniture | City open data portals, then procedural scatter | Varies by city | SpeedTree assets |

The pipeline in `earth-pipeline` runs these steps:

1. Read the region boundary from `earth-regions`.
2. Download each source and record its version, date and licence in a manifest.
3. Reproject everything into one Earth-centred frame, with a local flat frame per streaming cell.
4. Build terrain tiles as a quadtree of height meshes with imagery.
5. Generate buildings by extruding footprints to their heights and applying procedural roofs and facades.
6. Turn road centrelines into road meshes, sidewalks and a traffic graph.
7. Scatter vegetation and props from land use and tree records.
8. Add ocean, beach and sea floor.
9. Write 3D Tiles with glTF content, plus collision meshes, navigation data and semantic tags for each tile.
10. Validate tile budgets, seams between tiles, and the licence manifest.

Procedural buildings will look generic at street level. Landmarks such as the Santa Monica Pier need hand-made or licensed models, which phase 2 handles as a short list.

The base world shows Pacific Palisades before the January 2025 fire, which destroyed thousands of structures there. Open datasets mix records from before and after it, so the pipeline pins each source to a snapshot dated before the fire. The fire and its aftermath are built as alternative cell states that a scenario can switch on, as described under World streaming and draw distance.

## Phased roadmap

The work runs in eight phases, and each phase ends at a gate that must pass on both native and web before the next one starts.

*Diagram: A playable Santa Monica slice lands at the end of phase 3 (roadmap · 8 phases, first playable slice after phase 3)*

Phases 0 to 3 produce the first playable slice; phases 4 to 7 add life, destruction, other players and scale.

| Phase | Delivers | Exit gate |
| --- | --- | --- |
| 0 Foundations | Both workspaces, CI for native and WebAssembly builds, the dependency-direction check, every port with its null adapter, agent definitions, pinned versions, the first decision records | One test scene renders through the render port in a desktop window and in a browser tab, and the headless server ticks in CI |
| 1 Streamed terrain | `ow-geo`, pipeline steps 1 to 4, on-demand tile streaming with caching, the hardware probe and quality tiers, floating origin, sky and time of day, the globe view from space, a fly camera | A continuous zoom from the whole globe down to Santa Monica Pier and a flight to the Palisades hills show no seams or jitter, at 60 frames per second native and 30 on web |
| 2 City and coast | Buildings, roads, vegetation, ocean, the full detail chain out to the horizon, swappable cell states, a short list of landmark models, map mode with labels | Every mapped building and road in the region is present, street-level and aerial views hold the frame targets within the memory budget of each tier, and the view from the coast reaches the mountains and Catalina Island |
| 3 Physics and play | The physics port with Rapier, a character controller, one drivable car, surface swimming, basic object interaction, the minimap, collision that streams with tiles, basic audio, the scenario runner with free play and control tutorials | A player can walk, swim and drive anywhere in the region without falling through, and the same headless test passes on the null and Rapier adapters |
| 4 Living world | Three stages. First: aircraft, boats, two-wheelers, diving, parachute, wingsuit, jetpack and grappling hook. Second: people, equipment, shops, interiors, map search and routes. Third: weather, ecosystems, traffic, wildlife, the scripting port with Rhai, rule sets, scenarios and replays | A player goes from plane to freefall, wingsuit, parachute and sea in one unbroken run and buys an item in a shop, a simulated 24-hour day runs with weather changes and traffic, and a scripted scenario replays identically on the headless server |
| 5 Destruction | Breakable props and building classes, fire spread, vehicle damage, ragdoll, the conflict system, repair, submersibles, what-if event scenarios, full saves of world state | Damage survives a tile unloading and reloading, and a save and load |
| 6 Multiplayer | The lightyear adapter, a dedicated server, interest management, browser clients over WebTransport | Eight players on native and web share one session with 150 ms of simulated latency |
| 7 Scale out | Avian as a second physics adapter, one paid geodata adapter, greater Los Angeles, performance work | Both adapter swaps need no change to the core, and a second region builds from configuration alone |

The frame rates, player count and latency figure are kept as the targets, as recorded in the decision log. The plan sets no calendar dates, because pace depends on how much agent time and review time each phase gets.

## AI agent roles

Nine agent roles are defined as files in `.claude/agents/` in each repository, and each role has one job, a fixed output and limits on what it may change.

| Role | Job | Produces | May not |
| --- | --- | --- | --- |
| Planner | Breaks the current phase into small tasks with acceptance criteria and an order | A phase plan and one issue per task | Write code or change scope beyond the approved phase |
| Architect | Designs ports and crate boundaries, and reviews every change against the core rule | Decision records in `docs/adr/`, port trait definitions, boundary reviews | Implement features or approve its own designs |
| Builder | Implements one task at a time on a branch, with unit tests | A pull request that links its issue and decision record | Change a port trait or add a dependency without an Architect record |
| QA | Tests each pull request and each phase gate on native, web and headless | Test results, screenshot comparisons, performance numbers against the budgets | Fix the code it tests, or weaken a test to pass |

The loop for each phase:

1. The Planner drafts the phase plan from this roadmap. **Steve approves the plan.**
2. The Architect writes decision records for any new or changed port. **Steve approves changes to ports.**
3. The Builder implements tasks in order, one pull request each.
4. QA runs unit tests, headless simulation tests, browser tests through Playwright, and screenshot and performance checks.
5. The Architect reviews the boundary rules, and failures go back to the Builder.
6. **Steve reviews and merges each pull request.**
7. At the end of the phase, QA runs the exit gate and the Planner records what moves to the next phase.

The table shows the four core roles. Five specialist roles support them: Researcher, Data engineer, Asset maker, Performance engineer and Documentation keeper. Their definitions, the hand-offs between roles and the full list of what needs Steve’s approval are in the AI agents and workflow plan listed under Plan documents.

## Risks and decisions

The largest risk is scope, and the phase gates are the control for it.

| Risk | Effect | Mitigation |
| --- | --- | --- |
| Scope far beyond a small team | The project stalls before anything is playable | Two neighbourhoods only until phase 7, and every gate is a working build |
| Bevy releases break APIs about every four months | Adapter crates need regular rework | Only adapter crates touch Bevy, versions are pinned, and upgrades are their own tasks |
| Web performance | The browser build misses its frame target | A web quality tier from phase 0, and web checked at every gate |
| The render port leaks Bevy concepts | Swapping the renderer becomes impractical | The Architect reviews the port, and a minimal second renderer is tested in phase 7 if the port is in doubt |
| ODbL share-alike terms on map data | Generated tiles must be offered under ODbL with attribution | Code and data are licensed separately, and the pipeline writes a licence manifest |
| Multiplayer arrives in phase 6 | Late networking forces rework of earlier systems | Server and client halves and a loopback network adapter exist from phase 0 |
| No mature Rust 3D Tiles library | The geodata adapter takes longer than planned | Phase 1 starts with plain quadtree tiles, and 3D Tiles output follows in phase 2 |
| The core owns its entity interface instead of using Bevy’s | A slower start, and a copying cost where the Bevy adapter mirrors entities | The interface stays small, and phase 0 measures the mirroring cost before anything builds on it |
| Far draw distance on weak devices | Memory runs out or frames drop, most likely in browsers | Fixed memory budgets per tier, a running governor, and baked far-distance cells that cost little to draw |

Decided on Steve’s behalf on 18 December 2026, as he asked. Every decision and its reason is in the decision log listed under Plan documents:

- Both repositories carry MIT for code, and baked map data is published under ODbL. Repository visibility stays as it is.
- Tiles are hosted on S3-compatible storage, with Cloudflare R2 as the first choice. Steve creates the account when phase 1 begins.
- Minimum native hardware is a GTX 1660 class card, six cores and 16 GB of memory, or an Apple M1. The web build supports Chrome, Edge, Safari 26 and Firefox where WebGPU is on by default.
- The first playable slice has both first and third person cameras, with third person as the default.
- The gate targets stay at 60 frames per second native, 30 on the web, and eight players in phase 6.
- The detail distances stay as proposed and are tuned by measurement in phase 1.

Decided by Steve on 18 December 2026:

- Bevy and every other third-party library are used only in `open-world-earth`, behind interfaces defined in `open-world`.
- Pacific Palisades is shown before the fire, with the fire and aftermath as swappable states.
- The world loads on demand, with a long draw distance matched to the hardware or browser.
