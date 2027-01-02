# Open World Earth: rendering and performance engineering
_Mirrored from the plan document at https://claude.ai/artifact/7HGgcKGfD6VVvEFcfvG75u on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Performance is designed in through fixed budgets, measured on every change, and built on published techniques from shipped open-world games. The core sets the budgets and the adapters meet them. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Quality tiers

Proposed tiers. The hardware probe picks one, and the governor adjusts within it.

| Tier | Typical device | Frame target | Features |
| --- | --- | --- | --- |
| Web | A laptop browser with WebGPU | 30 per second | Standard lighting, short full-detail range, reduced crowds, compressed textures at half size |
| Low | Older or integrated graphics | 30 to 60 | As web, with longer range |
| Medium | Mid-range graphics card | 60 | Full detail chain, volumetric clouds, full crowds |
| High | High-end graphics card | 60 or more | Virtualised geometry, longer ranges, denser plants and props |
| Ultra | High-end card with ray tracing | 60 with upscaling | Ray-traced lighting through Bevy’s Solari, DLSS |

## Frame budget

A proposed split of a 16.7 millisecond frame on the medium tier.

| Work | Budget, ms |
| --- | --- |
| Simulation: people, animals, traffic, events | 3.0 |
| Physics | 2.5 |
| Streaming and detail selection | 1.0 |
| Animation | 1.5 |
| Render preparation | 2.5 |
| Graphics card time | Runs in parallel, 14.0 |
| Audio and other | 1.0 |
| Spare | 5.2 |

## Techniques

| Area | Technique | Source |
| --- | --- | --- |
| Drawing many objects | The graphics card culls and draws from one large scene buffer | [Haar and Aaltonen, GPU-Driven Rendering Pipelines](https://advances.realtimerendering.com/s2015/aaltonenhaar_siggraph2015_combined_final_footer_220dpi.pdf) |
| Dense geometry | Clusters of triangles chosen per pixel error, streamed on demand | [Karis, Nanite virtualised geometry](https://advances.realtimerendering.com/s2021/Karis_Nanite_SIGGRAPH_Advances_2021_final.pdf) |
| Terrain | Quadtree height tiles that blend between levels | [Strugar, CDLOD](https://github.com/fstrugar/CDLOD) |
| Detail level generation | Quadric error simplification | [Garland and Heckbert](https://www.cs.cmu.edu/~garland/quadrics/quadrics.html) |
| Far buildings | One baked mesh per block; flat stand-ins for trees | Standard practice in open-world games |
| Plants and small objects | Placement computed on the graphics card from density maps | [van Muijden, Horizon Zero Dawn](https://www.guerrilla-games.com/read/gpu-based-procedural-placement-in-horizon-zero-dawn) |
| Sky | Precomputed scattering tables | [Hillaire](https://diglib.eg.org/handle/10.1111/cgf14050) |
| Clouds | Ray-marched volumes at reduced resolution | [Schneider](https://advances.realtimerendering.com/s2015/index.html) |
| Ocean | Wave spectrum by fast Fourier transform | [Tessendorf](https://jtessen.people.clemson.edu/reports/papers_files/coursenotes2004.pdf) |
| Large coordinates | Floating origin with integer cells | [Thorne, floating origin](https://en.wikipedia.org/wiki/Floating_origin) |
| Cloth, rope and soft parts | Position-based constraints | [Macklin, Müller and Chentanez, XPBD](https://matthias-research.github.io/pages/publications/XPBD.pdf) |
| Crowds | Animation baked to textures for distant people; shared skeleton updates | Standard practice |
| Animation quality | Motion matching | [Holden and others](https://www.theorangeduck.com/page/learned-motion-matching) |

## Hardware acceleration

Each kind of acceleration is used when the device reports it and never required.

| Hardware feature | Used for | Without it |
| --- | --- | --- |
| Ray tracing | Lighting and reflections on the ultra tier | Standard lighting with baked and screen-space methods |
| Mesh shaders | Dense geometry on the high tier | Conventional detail levels |
| Upscalers such as DLSS and FSR | Higher frame rates at high resolution | Native resolution or simple scaling |
| Compute shaders | Culling, plant placement, ocean waves, particles, crowd animation | Processor versions at lower counts |
| Multiple processor cores | Parallel simulation, streaming, physics | Reduced crowd and physics budgets |
| Vector instructions | Physics, animation and geometry maths, natively and in WebAssembly | Scalar code paths |
| Fast storage | Larger read-ahead and shorter streaming delay | Smaller caches and earlier requests |
| Graphics memory size | Texture and geometry budgets | Lower resolution levels |

The render and platform adapters report these in the startup probe, and the tier table maps them to settings.

## Engineering rules

- **Data laid out for the processor.** Entities are stored in tightly packed arrays by type, and systems run in parallel where they do not share data.
- **Nothing blocks a frame.** File reading, decompression and mesh building run on worker threads, or in web workers in a browser.
- **Budgets are hard limits.** Memory, draw count, active physics bodies, people and sounds each have a cap per tier, and systems degrade instead of exceeding it.
- **Compression everywhere.** Geometry with meshoptimizer, textures with Basis Universal, files with general compression.
- **Shaders prepared early.** Shaders are compiled during loading or in the background, since compiling on first use causes stutter, most of all in browsers.
- **Sleep what is still.** Physics bodies, animations and behaviours stop updating when nothing changes.
- **Occlusion.** Objects hidden behind buildings and hills are not drawn or animated.

## Measurement

- A fixed set of camera paths, including the flight from the pier to the hills and the zoom from space, runs on every change in CI and records frame times and memory.
- A change that slows a path by more than a set margin fails the check.
- A live display in the client shows time per system, memory per budget and streaming queues.
- Each phase gate includes the frame targets for every tier.

## Web specifics

- Download size is kept small by loading code and data in stages, so the first view appears quickly.
- Threads in browsers need special page headers; the client works without them at reduced crowd sizes.
- Browser memory limits are lower than native, so the web tier has smaller caches.
- Mesh shaders and ray tracing are not available in browsers, so the web tier never depends on them.

## Edge cases

- The graphics device can be lost when a laptop sleeps or a driver resets; the client rebuilds its resources and continues.
- When memory runs out, caches are emptied and detail drops before anything fails.
- A hot laptop slows down, and the governor follows it.
- A browser tab in the background is paused by the browser; on return the simulation catches up from the server or the clock.
- Very large displays raise pixel counts sharply, so rendering resolution scales independently of the window.

## Decisions

- **Lowest native device.** A six-core processor, 16 GB of memory and a graphics card of roughly GeForce GTX 1660 class, or an Apple M1. This is the low tier at 30 frames per second. The medium tier assumes roughly GeForce RTX 3060 class, and ultra needs a ray tracing card.
- **Browsers.** 30 frames per second is the requirement on the web tier, with 60 on devices that can hold it. Supported at launch: Chrome and Edge on Windows and macOS, Safari 26 on macOS, and Firefox where it ships WebGPU.
