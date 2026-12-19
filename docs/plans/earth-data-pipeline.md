# Open World Earth: Earth data pipeline
_Mirrored from the plan document at https://claude.ai/artifact/7vX8QcXvjb1gDCzTTaFGSf on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The pipeline is a command line tool in `open-world-earth` that turns open data into streamable tiles for a region, repeatably, with every source pinned to a version and a licence. A new region is a new region file and a pipeline run. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Sources for the first region

| Layer | Source | Licence | Used for |
| --- | --- | --- | --- |
| Terrain height | USGS 3DEP elevation models and lidar | US public domain | Ground surface, building and tree heights from lidar |
| Imagery | USDA NAIP | US public domain | Ground colour and material classification |
| Land cover | USGS National Land Cover Database | US public domain | Habitats and ground materials |
| Buildings | [Overture Maps buildings](https://docs.overturemaps.org/guides/buildings) | ODbL | Footprints, heights, parts |
| Roads, paths, land use, water | OpenStreetMap, and Overture transportation and base layers | ODbL | Road graph, paths, parks, coastline |
| Points of interest | [Overture Maps places](https://docs.overturemaps.org/guides/places) | CDLA Permissive 2.0 and Apache 2.0 | Shop types, services, stations, landmarks |
| Addresses | Overture addresses | Varies by source | Search and building addresses |
| Sea floor | NOAA coastal elevation models | US public domain | Bathymetry and shoreline |
| Tides | NOAA tide predictions | US public domain | Tide heights by date |
| Climate | NOAA climate normals | US public domain | Monthly weather tables |
| Population | US Census American Community Survey | US public domain | Ages, households, occupations, commuting |
| Street trees and city assets | City and county open data portals | To confirm per dataset in phase 1 | Tree species and positions, street furniture |
| Parcels and building age | County assessor open data | To confirm in phase 1 | Building class, year built, style choice |

Global layers for the world viewer, their sources and their licence limits are in the world viewer plan.

## The pre-fire snapshot

The base world shows Pacific Palisades before January 2025. Each source is pinned to a release dated 2024 or earlier where the fire changed the data: buildings, places, imagery and land cover. The later state is built as separate cell states from current data, and is only used by scenarios.

## Region file

A region is described by one file: its name, boundary polygon, the sources and versions to use, the architectural styles and habitats that apply, the climate table, and the list of hand-built landmarks. The pipeline needs nothing else.

## Steps

1. Read the region file.
2. Download each source, verify it, and record version, date and licence in the manifest.
3. Reproject everything to the Earth-centred frame with a local flat frame per cell.
4. Reconcile sources: snap the coastline to the height data, merge duplicate buildings, attach places and addresses to buildings.
5. Build terrain tiles with ground materials.
6. Generate buildings from footprint, height, class and style, and substitute hand-built landmarks.
7. Generate roads, markings, signs, signals, the lane graph and the navigation data.
8. Infer utility networks along roads.
9. Place plants and small objects by habitat and records.
10. Build ocean, beach and sea floor.
11. Generate population, schedules and shop assignments as data tables.
12. Bake far-distance meshes for each block and each level of the quadtree.
13. Write tiles with collision, navigation, semantic tags and each cell state.
14. Validate and publish.

## Validation

| Check | Fails the build when |
| --- | --- |
| Licence manifest | Any source or asset lacks a licence or attribution text |
| Seams | Neighbouring tiles differ at their shared edge |
| Budgets | A tile exceeds its triangle, texture or file size budget |
| Coverage | A mapped building or road has no generated counterpart |
| Navigation | A building entrance or road cannot be reached |
| Inference rate | The share of inferred attributes exceeds a set level, which signals a data problem |
| Visual check | The top-down render differs from the imagery beyond a tolerance |

## Outputs and hosting

- Tiles are 3D Tiles with glTF content, plus data tables, one set per region and cell state.
- Tiles are stored by content hash, so a rebuild uploads only what changed and clients re-download only what changed.
- Tiles live in object storage behind a delivery network, never in git. The repository holds only small test fixtures.
- Each tile set publishes its attribution text, which the client shows in the map screen and credits.

## Rebuilds

The pipeline is incremental: each step caches its result by the hash of its inputs. Changing a building rule regenerates buildings and what depends on them, not terrain. A full region build runs in CI on a schedule and on demand.

## Edge cases

- A source is unavailable: the build uses the cached copy and reports it.
- A source changes format: its adapter is versioned, and the old version stays pinned until updated.
- Sources disagree: a fixed priority per layer decides, and every override is logged.
- Features cross the region boundary: they are clipped cleanly and marked so a neighbouring region can join them.
- Data errors, such as a building in the sea: validation rules reject or flag them for a manual override file.

## Decisions

- **Hosting.** S3-compatible object storage with a delivery network. Cloudflare R2 is the first choice because it does not charge for downloads; pricing is confirmed when phase 1 starts. Steve creates the account, since it involves payment details.
- **Data licence.** Generated tiles are published under ODbL with attribution, because they derive from OpenStreetMap data. Code stays under MIT.
- **City and county data.** Used only after the Data engineer confirms each dataset’s licence allows redistribution.
