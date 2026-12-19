# Open World Earth: Decision log
_Mirrored from the plan document at https://claude.ai/artifact/JEKgKHM9ZgdyMPGBuvPC42 on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Steve asked for the open questions in the plans to be decided using best judgement and the top recommendation. This log lists every decision in one place with its reason. Each one is also recorded in the plan it belongs to. Steve can reverse any of them by saying so; the last section lists the ones that cost the most to reverse later, and the few things that still need him. Part of the plan set indexed in [Architecture and roadmap](architecture-and-roadmap.md).

## Decisions Steve made himself

| Decision | Source |
| --- | --- |
| Bevy and every third-party library are used only in open-world-earth, each behind an extendable adapter, with the interfaces in open-world | Steve, 18 Dec |
| Pacific Palisades is shown as it was before the January 2025 fire, with layouts and models interchangeable so the fire and its aftermath can be used | Steve, 18 Dec |
| Only what is needed is loaded; draw distance is very far and wide; detail follows the hardware and the interface in use; models work from close up to many kilometres away | Steve, 18 Dec |
| The player controls a character with the full range of open world actions, with GTA V and Just Cause 4 as the capability bar, plus a world viewer that zooms out to the whole globe | Steve, 18 Dec |
| Physics and events are realistic yet customisable | Steve, 18 Dec |
| Nothing is ruled out up front; hundreds to thousands of models that also work as parts of larger assemblies and break apart like real objects | Steve, 18 Dec |

## Architecture and engineering

| Decision | Reason |
| --- | --- |
| open-world shipped code uses only the Rust standard library, with its own small maths crate and ports for parsing and parallelism. Test-only dependencies are allowed. Exceptions need a decision record approved by Steve | The strictest reading of Steve’s rule that every third-party library sits behind an adapter. It costs some extra code early and removes any future argument about which libraries are “small enough” |
| The core owns its entity interface and storage; Bevy’s ECS is used only inside the Bevy adapters | Bevy’s ECS is a third-party library like any other, and owning the interface is what makes the engine swappable |
| Hexagonal layout with one crate per domain in open-world and one crate per adapter in open-world-earth | Matches the domain-driven structure Steve asked for and keeps each library in one place |
| First adapters: Bevy 0.20 on wgpu, Rapier, glTF with a project-owned 3D Tiles reader, lightyear 0.31, Rhai, Kira, egui | The strongest open source choices today for a Rust project targeting native and web |
| Second adapters are built to prove the seams: Avian for physics, WebAssembly scripting and a viewer-only renderer, all in phase 7 | A seam that has never been swapped is only a hope |
| Eight phases with a measurable gate each, and gates run as automated scenarios | Keeps a very large scope shippable in slices |
| Gate targets stay as proposed: 60 frames per second native and 30 on the web on the minimum hardware, eight players at phase 6 | Ambitious but realistic for the first adapters |
| Detail bands stay as proposed: 0 to 150 m, 150 m to 1 km, 1 to 5 km, 5 to 30 km, 30 km to the horizon, each adjusted by the quality tier | They follow from screen-space error on common displays and are tuned by measurement in phase 1 |
| Nine AI agent roles, with Steve approving phase starts, merges to main, money, legal matters, sensitive content, scope changes, exceptions to standards and anything irreversible | Covers research, data, assets, performance and documentation, which four roles left without an owner |

## Licences, hosting and money

| Decision | Reason |
| --- | --- |
| Code in both repositories is MIT. open-world-earth gets an MIT licence file when building starts | open-world is already MIT, and one licence is simplest |
| Baked map data that contains OpenStreetMap or Overture buildings is published under ODbL with attribution, separate from the code | Required by those sources |
| Repository visibility is left as it is today | Changing it is Steve’s call and nothing in the plan depends on it |
| Tiles are hosted on S3-compatible storage, with Cloudflare R2 as the first choice. Steve creates the account | No fee for downloads suits a streaming world. It involves payment, so the account is his |
| No purchase budget is assumed. Models come from the project’s own work and CC0 or CC BY sources | Avoids committing Steve’s money |
| Paid libraries and paid data need Steve’s approval each time and live in a separate private crate | Money and licence terms are his decisions |
| City and county data sets are used only after their licence is confirmed | Terms vary by publisher |

## Platforms and performance

| Decision | Reason |
| --- | --- |
| Minimum native hardware: a GTX 1660 class graphics card, six processor cores and 16 GB of memory, or an Apple M1 | A common baseline that still allows a far draw distance |
| Web: WebGPU only, on Chrome, Edge, Safari 26 and Firefox where WebGPU is on by default. No WebGL 2 fallback | A second render path would double the rendering work for a shrinking audience |
| Touch for the world viewer in phase 2 and full touch play in phase 7 | The viewer suits touch early; character play needs the full control set first |
| No virtual reality within the eight phases; the camera and input ports leave room for it | Keeps the frame budget achievable |
| English first, Spanish second | Fits the region |

## Player, vehicles and interaction

| Decision | Reason |
| --- | --- |
| First and third person cameras both, third person by default | Third person suits traversal and vehicles; first person is cheap to add once the camera port exists |
| Customisable character from phase 4, starting from CC0 assets | Enough for the first playable slice without blocking on art |
| Vehicles are generic invented designs with no real makes or models | Avoids trademark and licensing issues |
| Vehicle order: compact sedan first, then motorcycle, speedboat, helicopter and light aeroplane | One of each handling family early proves each model |
| Flight uses a game-style model with a realistic option in the rule set | Approachable by default, in line with “realistic yet customisable” |
| A full conflict system arrives in phase 5 with teen-level limits by default, adjustable by rule set | Needed to meet the GTA V and Just Cause 4 bar; the default keeps the world welcoming |
| Shops and businesses use invented names placed where real businesses are | Real place data gives the pattern; invented names avoid implying endorsement |
| Dialogue is scripted first, with language models left as an optional port | Works offline, costs nothing to run and is predictable |
| First activities, in phase 5: surfing, cycling, pier amusements, beach volleyball and fishing | They are what the area is known for |

## World, living things and events

| Decision | Reason |
| --- | --- |
| Limited digging and terrain change, with larger changes through cell states | Full voxel terrain conflicts with streamed real terrain |
| Surfing is a full activity, arriving in phase 5 with the other activities | It is central to the coast being simulated |
| Day length is real time by default with 6 times and 30 times options | Realistic by default, customisable as asked |
| Live weather is off by default and offered as an option | The simulator must work offline and replay the same way |
| No hunting; fishing is catch and release; a pet dog arrives in phase 5 | Suits the place and keeps animal behaviour the focus |
| People are depicted respectfully; hardship is left out of the first release; no children are simulated; law enforcement responds in proportion | Real neighbourhoods are being shown |
| No real people and no named private homes, in the world or in any scenario | Privacy and respect for residents |
| Eight classes of building can be entered; the rest have dressed frontages | Interiors for everything are not affordable early |
| Landmark order: the pier, lifeguard towers, Palisades Park and the California Incline, the Promenade, the airport, Will Rogers | Most recognisable first |
| Rare disasters happen only in scenarios; ambient events are a minor one every two to three minutes and a notable one about every ten | Keeps free play lively without constant catastrophe |
| The Palisades fire and aftermath cell states are supported by the engine, but the historical fire scenario is built only on Steve’s explicit request | Steve asked for the ability; depicting a recent real disaster deserves a deliberate choice |
| Structural destruction arrives in phase 5 for objects and small structures and in phase 7 for large buildings | Follows the cost of simulating it |
| Repair in phase 5 and a building mode in phase 7 | Repair reuses the assembly system; free building needs the tools first |

## Models, audio, multiplayer and tools

| Decision | Reason |
| --- | --- |
| Grounded realistic art style | Matches real imagery and terrain |
| About 800 models by phase 3 and about 3,460 by phase 7 | Enough variety for each phase’s gate |
| AI-generated meshes are used only as starting meshes reviewed and reworked by the Asset maker | Quality and licence certainty |
| glTF 2.0 is the only runtime model format and KTX2 the only runtime texture format | One runtime path; every other format is converted offline |
| In-world radio with original or openly licensed music; text before recorded speech | No music licensing costs |
| Each server hosts its own world; anyone may run a server; no accounts are required at first | Simple, open and cheap to operate |
| Full saves arrive in phase 5; before that the game saves position and settings | Saves need the object and event state to be stable |
| Packages are shared as files, signed and sandboxed, with no central store at first | No service to run or moderate |
| At the edge of a built region, flying continues over coarse global terrain and ground play is turned back with a notice | Keeps the globe continuous without pretending unbuilt areas are detailed |
| In the Realistic rule set a death leads to waking at the nearest hospital | A familiar, gentle consequence |
| No standalone viewer app; the viewer is a mode of the simulator | One code path |

## Costly to reverse later

These are worth a look before building starts, because changing them afterwards means rework.

1. The standard-library-only rule for open-world. Relaxing it later is easy; tightening it later is not, which is why the strict form was chosen.
2. Bevy 0.20 as the first engine. The ports limit the damage, but the first adapters are the largest single body of code.
3. WebGPU only on the web.
4. Minimum hardware. Raising or lowering it changes model and texture budgets throughout the library.
5. One runtime model format and one texture format.
6. Real map data under ODbL, which sets how baked map data must be shared.

## Still needed from Steve

- The go-ahead to start phase 0. Nothing has been built or committed.
- A storage account for tiles when phase 1 begins, since it involves payment details.
- Any decision above that he wants changed.
