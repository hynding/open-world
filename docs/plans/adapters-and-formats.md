# Open World Earth: Adapters and formats
_Mirrored from the plan document at https://claude.ai/artifact/GshAn1JN2B6nNNyHvVuTqg on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

This plan covers the project goal of supporting “a variety of graphics, physics and model engines, libraries and formats” through adapter interfaces. It lists every port, the first adapter, the alternatives that the port is designed to accept later, and the file formats supported at each stage. Part of the plan set indexed in [Architecture and roadmap](architecture-and-roadmap.md).

## Rules for every adapter

- The port (a set of Rust traits and plain data types) lives in open-world and uses only the Rust standard library.
- Each adapter is its own crate in open-world-earth and is the only place its third-party library is named. No library type crosses a port.
- Every port ships a null adapter (does nothing, for headless runs and tests) and a conformance suite that any adapter must pass.
- Adapters are chosen at start-up from configuration. Two adapters of the same port can be built into one binary so they can be compared.
- Each adapter states its capabilities (for example ray tracing, continuous collision detection, compute shaders). The core asks for capabilities and never checks which adapter is running.
- Swapping an adapter is tested: a second adapter is built for the highest-risk ports (physics, scripting and a viewer-only renderer) by the end of phase 7, so that the seams are proven and not assumed.

## Port and adapter matrix

| Port | First adapter | Designed to accept later | Second adapter built |
| --- | --- | --- | --- |
| Rendering scene | Bevy 0.20 renderer on wgpu | A project-owned wgpu renderer; Unreal or Unity through a bridge; a paid renderer | Phase 7: thin wgpu renderer for the world viewer only |
| Windowing and input devices | Bevy (winit, gilrs) | SDL3; platform-native layers; console kits | Not planned |
| Entity storage | Project-owned storage in open-world, mirrored into Bevy ECS by the render adapter | flecs; hecs | Not needed: the core owns it |
| Physics | Rapier | Avian; Jolt; PhysX; Havok (paid) | Phase 7: Avian |
| Vehicle and flight models | Project-owned models in the core, using the physics port | Paid vehicle middleware | Not planned |
| Animation | Bevy animation with project-owned inverse kinematics and motion matching in the core | Paid animation middleware | Not planned |
| Audio | Kira | Bevy audio; FMOD or Wwise (paid); Steam Audio for propagation | Not planned |
| Networking transport | lightyear 0.31 (UDP, WebTransport, WebSocket, Steam) | renet; a project-owned transport; platform relay services | Phase 6: loopback and recorded-session transports for tests |
| Scripting | Rhai | Lua (mlua); WebAssembly components (wasmtime, and the browser’s own engine on web) | Phase 7: WebAssembly components |
| Interface drawing | egui for tools and debug; Bevy UI for the player interface | A web page layer on the web build; paid interface middleware | Not planned |
| Asset decoding (codec port) | gltf, image, ktx2 and basis decoders, serde with RON and JSON | Any decoder; see the formats below | As formats are added |
| Geodata reading | Project-owned 3D Tiles reader; GDAL in the offline pipeline only | Other tile schemes | Not planned |
| Storage and download | Local files; HTTP range requests; browser Origin Private File System | Any S3-compatible host; content delivery networks | Both local and HTTP from phase 1 |
| Tasks and parallelism | Bevy task pools; web workers on the web build | rayon; tokio for the server | Server adapter in phase 6 |
| Navigation | Project-owned road graph and navigation mesh queries in the core; mesh building by a Recast-style adapter | Paid navigation middleware | Not planned |
| Telemetry and profiling | Tracy and tracing | Any collector | Not planned |
| Speech and language (optional) | None in the first release | Local or hosted language models for dialogue, text to speech | Not planned |

PhysX and Jolt are open source and Havok is the paid option. The earlier library table listed all three as paid, which was wrong and has been corrected in the index.

## Graphics back ends and hardware acceleration

| Platform | Back end through wgpu | Notes |
| --- | --- | --- |
| Windows | Direct3D 12, Vulkan | Hardware ray tracing and upscaling where the card supports them |
| Linux | Vulkan |  |
| macOS | Metal | Apple silicon is the reference |
| Web | WebGPU | No WebGL 2 fallback; unsupported browsers get a clear message and the list of supported ones |
| Server and tests | None (null renderer) | Headless |

Details are in [Rendering and performance engineering](rendering-and-performance.md).

## Model and scene formats

| Format | Role | Stage |
| --- | --- | --- |
| glTF 2.0 and GLB, with meshopt and Draco compression | The only runtime model format | Phase 0 |
| 3D Tiles 1.1 (glTF content, implicit tiling) | Streamed terrain, buildings and far models | Phase 1 |
| Blender files | Authoring source for the model library; exported to glTF by the pipeline | Phase 2 |
| OpenUSD | Import through Blender in the pipeline; direct import adapter later for exchange with film and paid engines | Pipeline phase 4; adapter phase 7 |
| FBX and OBJ | Import through Blender in the pipeline only | Phase 2 |
| CityGML and CityJSON | Import of city models where a city publishes them | Phase 7 |
| IFC | Import of detailed building models | Phase 7, if a source appears |
| LAS, LAZ and COPC point clouds | Pipeline input for terrain, tree and roof extraction | Phase 1 |
| VRM | Optional character import for player avatars | Phase 7 |

Keeping one runtime format means every engine adapter needs to read only glTF. Everything else is converted offline, so adding an input format never touches the runtime.

## Textures, materials and images

| Format | Role |
| --- | --- |
| KTX2 with Basis Universal (UASTC and ETC1S) | Runtime textures, transcoded to the format the graphics card supports (BC7, ASTC, ETC2) |
| PNG, JPEG, WebP, AVIF | Pipeline inputs and interface images |
| OpenEXR and HDR | Sky and lighting captures in the pipeline |
| glTF physically based materials with the common extensions (clearcoat, transmission, emissive strength, texture transform) | Runtime material model |
| MaterialX | Import through Blender; considered for a direct adapter in phase 7 |

## Geodata formats

| Format | Role |
| --- | --- |
| GeoTIFF and Cloud Optimized GeoTIFF | Elevation, imagery and land cover inputs |
| GeoParquet | Overture buildings, places, roads and addresses |
| OpenStreetMap PBF | Road, path, land use and point details |
| PMTiles and Mapbox Vector Tiles | The map layer in the world viewer |
| GeoJSON, Shapefile, GeoPackage | City and county open data inputs |
| NetCDF and GRIB2 | Weather and ocean inputs for presets and optional live weather |
| Project cell packages | The baked output: 3D Tiles plus a cell manifest with states, navigation, spawn rules and audio zones |

Sources and licences are in [Earth data pipeline](earth-data-pipeline.md).

## Audio, animation and other formats

| Format | Role |
| --- | --- |
| Ogg Opus and Ogg Vorbis | Runtime music, ambience and speech |
| WAV and FLAC | Sources, and short runtime effects |
| glTF animation | Skeletal and morph animation at runtime |
| BVH and FBX motion capture | Pipeline inputs for motion libraries |
| RON | Definitions written by people: rule sets, object and vehicle definitions, scenarios |
| JSON | Manifests and anything exchanged with tools or the web |
| A compact binary format owned by the project, versioned | Saves, replays and network snapshots |
| WGSL | Shaders, with Bevy’s shader imports inside the render adapter only |
| Rhai scripts, later WebAssembly components | Scenario and package logic |

## How a new adapter or format is added

1. The Architect writes a decision record naming the port, the library or format, its licence and why it is needed.
2. If the port lacks something, the port is extended first with a default so existing adapters keep working, and the conformance suite gains tests.
3. The Builder writes the adapter crate in open-world-earth and runs the conformance suite and the benchmark scenarios against it.
4. QA compares it with the current adapter on the same scenarios and records the differences.
5. The adapter is listed here with its capabilities, and the default changes only by a further decision.

For paid libraries the same steps apply, plus Steve’s approval because money and licence terms are involved. Paid adapters live in a separate private crate so the open source build never depends on them.

## Versioning and compatibility

- Ports follow semantic versioning. A breaking port change needs a decision record and a migration note.
- Every file the project writes carries a format version. Readers accept the current and the previous major version, and the pipeline can re-bake older cells.
- Engine upgrades (for example a new Bevy release) are done inside the adapter crates. The target is that a Bevy upgrade changes no file in open-world.

## Edge cases

- An adapter lacks a capability the content asks for: the content declares a fallback (for example baked lighting where ray tracing is missing) and the validator rejects content with no fallback.
- Two adapters give different physical results: scenarios state tolerances, and saved games record which physics adapter made them.
- A library is abandoned or changes licence: the port and conformance suite allow replacement; the dependency audit in continuous integration flags licence changes.
- A format file is malformed or hostile: decoders run with size and time limits, never trust lengths in the file, and are fuzz tested.
- A browser lacks a feature that the native build has (threads, large memory, file access): the adapter reports the lower capability and the quality tier adjusts.

## Decisions

- glTF 2.0 is the single runtime model format and KTX2 the single runtime texture format; all other formats are converted in the pipeline.
- WebGPU only on the web, with no WebGL 2 fallback.
- Second adapters are built for physics (Avian, phase 7), scripting (WebAssembly, phase 7) and a viewer-only renderer (phase 7) to prove the seams.
- Paid adapters need Steve’s approval and live in a separate private crate.
- Language model dialogue and speech are left as an optional port with no adapter in the first release.
