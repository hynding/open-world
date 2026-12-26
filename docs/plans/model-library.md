# Open World Earth: 3D model library
_Mirrored from the plan document at https://claude.ai/artifact/KSNCcF9dApSM2GvdXfEjeu on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The library is planned at roughly 3,500 unique models by phase 7, built from shared parts, materials and rules so that variety grows through data and not through one-off work. Every model can stand alone, form part of a larger model, carry moving parts, and come apart. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Target counts by category

The counts are proposed targets. The first playable slice at the end of phase 3 needs about 800 of them.

| Category | Examples | Models by phase 3 | Models by phase 7 |
| --- | --- | --- | --- |
| Building kit pieces | Walls, windows, doors, roofs, stairs, balconies, garages, awnings, in each local style | 250 | 700 |
| Landmark structures | Santa Monica Pier, lifeguard towers, civic buildings | 8 | 40 |
| Street furniture and infrastructure | Street lights, signals, signs, benches, hydrants, poles, bus stops, barriers, bins, utility boxes | 120 | 350 |
| Plants | Trees, palms, shrubs, grasses, flowers, kelp, each with growth stages | 60 | 200 |
| Natural objects | Rocks, boulders, driftwood, shells, logs | 30 | 100 |
| Vehicles | Cars, trucks, buses, two-wheelers, boats, aircraft, rail | 12 | 150 |
| People parts | Bodies, heads, hair, clothing and accessories that combine | 120 | 500 |
| Animals | Mammals, birds, marine life, reptiles, insects | 10 | 70 |
| Interior furniture and fixtures | Seating, tables, shelving, appliances, lighting, plumbing fixtures, shop fittings | 60 | 500 |
| Handheld items and equipment | Tools, gear, phones, food, sports equipment, traversal gear | 40 | 300 |
| Props and clutter | Boxes, crates, bottles, bags, toys, beach gear, signs, cones | 80 | 400 |
| Machines and mechanical | Cranes, generators, air conditioning units, pumps, rides, vending machines | 10 | 150 |
| Total |  | About 800 | About 3,460 |

Colour, trim, wear and part swaps multiply these. A car body with five paint options, three wheel sets and two trims gives thirty visible variants from one model.

## Three kinds of model

| Kind | What it is | Example |
| --- | --- | --- |
| Static | One rigid object | A rock, a bench, a bottle |
| Assembly | Parts joined by connections, some of which move | A car, a door in a frame, a crane, a ceiling fan |
| Kit-built | A larger object generated from kit pieces by rules | A house, a shopfront, a fence run |

Any model of any kind can be a part inside another. A wheel is a static model, a car is an assembly that contains four of them, and a car carrier holds several cars. Assemblies and how they come apart are described in the assemblies and deconstruction plan.

## What every model carries

Each model is a glTF file plus a definition file. The definition holds everything the simulation needs.

| Field | Purpose |
| --- | --- |
| Identity | A stable name such as `vehicle/car/sedan_compact_a`, a version, tags |
| Detail levels | Four to five meshes from full detail to a flat stand-in, generated automatically |
| Collision | Simple convex shapes for physics, separate from the visible mesh |
| Materials | References to a shared material library, each with physical properties |
| Mass | Calculated from volume and material density, with an override |
| Parts and connections | The part tree, joint types, limits and strengths |
| Sockets | Named points where other models attach, such as a seat, a hand grip or a tow hook |
| Affordances | The actions the model offers, such as open, sit, carry or switch on |
| Break data | Pre-computed fracture pieces and the failure mode of each material |
| States | Variants such as clean, worn, wet, damaged and burnt |
| Sounds | Which sound set plays on impact, use and movement |
| Provenance | Author, source and licence, checked on every build |

The Khronos Group is extending glTF with interactivity and physics data; the [interactivity extension](https://www.khronos.org/news/press/gltf-interactivity-extension-submitted-for-ratification) has been submitted for ratification. The definition file is designed so its contents can move into those standard extensions as they settle.

## Size budgets

Proposed triangle budgets at full detail. The web tier loads from the second detail level down.

| Class | Triangles at full detail | Largest texture |
| --- | --- | --- |
| Small prop | 300 to 3,000 | 512 px |
| Furniture and street furniture | 1,000 to 8,000 | 1,024 px |
| Building kit piece | 200 to 4,000 | Shared tiling materials |
| Tree | 5,000 to 25,000 | 2,048 px atlas |
| Person, assembled | 30,000 to 60,000 | 2,048 px |
| Vehicle | 60,000 to 150,000 | 2,048 px |
| Landmark | 100,000 to 1,000,000, streamed in pieces | Several 2,048 px |

## Where models come from

| Source | Use | Note |
| --- | --- | --- |
| Open libraries under CC0, such as [Poly Haven](https://polyhaven.com), Kenney, Quaternius and ambientCG | Props, materials, plants, base meshes | Free for any use; style varies between libraries |
| Procedural generators in the pipeline | Building kits, fences, roads, rocks, plants | Unlimited variants from rules |
| Models made for the project in Blender | Vehicles, landmarks, anything the style needs | Blender is connected on Steve’s computer and can be driven by the agents |
| Purchased packs | Gaps where making is slower than buying | Licence must allow redistribution inside a game |
| Scans | Rocks, bark, ground surfaces | Needs clean-up to meet budgets |

## Pipeline and checks

A command line tool in `open-world-earth` takes each source model through the same steps.

1. Import and convert to glTF with metre units and a standard pivot and axis.
2. Validate naming, scale, triangle budget, closed meshes for breakable parts, and the licence field.
3. Generate detail levels by quadric error simplification, following [Garland and Heckbert](https://www.cs.cmu.edu/~garland/quadrics/quadrics.html).
4. Generate collision shapes by convex decomposition.
5. Generate fracture pieces for breakable materials.
6. Bake the flat far-distance stand-in.
7. Compress geometry and textures, and render a thumbnail.
8. Store the result by content hash, so unchanged models are never rebuilt or re-downloaded.

A build fails if any model lacks a licence, a collision shape or a detail chain.

## Delivery by phase

| Phase | Models delivered |
| --- | --- |
| 0 | The definition format, the validator, ten test models covering all three kinds |
| 2 | Building kits, street furniture, plants, natural objects, first landmarks |
| 3 | People parts, the first car, props, first interiors |
| 4 | Vehicles of every class, equipment, animals, interior sets |
| 5 | Break data and damaged and burnt states for everything breakable |
| 7 | Scale-up to the full targets and a second architectural region |

## Edge cases

- A model missing a detail level falls back to the nearest one and is reported.
- Two models with the same name fail the build.
- A save that refers to a removed model loads a placeholder and logs it.
- Very large models are split into streamed pieces so they obey the memory budget.
- Open or self-intersecting meshes cannot be fractured, so the validator rejects them for breakable parts.

## Decisions

- **Visual style.** Grounded realism: real proportions and physically based materials at a consistent mid level of detail. Scan-grade photorealism is not the target, because it cannot be kept consistent across thousands of models or run in a browser.
- **Purchased models.** No purchase budget is assumed. Open libraries and models made for the project come first, and any proposed purchase is raised with its cost when a real gap appears.
- **AI-generated models.** Allowed as starting meshes only. Each must pass the validator, be reviewed by the QA agent for quality and likeness to protected designs, and record the tool and its licence terms.
