# Open World Earth: terrain, ground and water
_Mirrored from the plan document at https://claude.ai/artifact/9gUoXhEUmpBjoHnW9guPrP on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The ground and the water are simulated surfaces with physical properties, not scenery: every square metre has a material, a wetness and a height that players, vehicles, animals and weather all read and change. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Terrain features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Height surface | Streamed quadtree of height tiles, smooth blending between detail levels, no cracks at tile edges | 1 |
| Ground materials | Sand, soil, rock, grass, gravel, asphalt, concrete, mud; each with friction, sound, footprint and dust behaviour | 2 |
| Fine detail | Small stones, cracks, kerbs, tyre marks and stains added near the camera | 2 |
| Cliffs and overhangs | Separate rock meshes where a height surface cannot represent the shape, such as the Palisades bluffs | 2 |
| Tunnels, underpasses and caves | Openings cut in the height surface with modelled interiors, such as the McClure Tunnel | 2 |
| Beaches | Dry and wet sand, the tide line, dunes, seaweed wrack, groomed and ungroomed areas | 2 |
| Canyons and trails | Dirt trails, fire roads, creek beds, such as Temescal, Rustic and Santa Monica canyons | 2 |
| Surface marks | Footprints, tyre tracks, skid marks, scorch marks that fade over time | 4 |
| Deformation | Craters, ruts, sand piles, limited digging | 5 |
| Slope failure | Landslides and mudflows on steep or burnt slopes after heavy rain | 5 |
| Geology layers | Soil depth and rock type under the surface, for digging and slides | 7 |

## Water features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Open ocean | Waves from a wind-driven spectrum, swell direction, whitecaps | 2 |
| Shoreline | Waves that shoal, break and run up the beach; foam; wet sand | 2 |
| Tides and currents | Tide height from date and time; longshore and rip currents | 3 |
| Buoyancy and wakes | Objects float by displaced volume; wakes, splashes and spray | 3 |
| Surfable waves | Breaking waves with a rideable face | 4 |
| Underwater | Light falloff with depth, visibility, caustics, particles, kelp forest, reefs, sea floor from depth data | 4 |
| Pools, fountains and reservoirs | Still water with the same buoyancy and splash rules | 4 |
| Creeks and storm drains | Flow that depends on recent rain; dry most of the year | 4 |
| Rain on the ground | Wetness, puddles in low spots, runoff downhill and along kerbs | 4 |
| Flooding | Shallow moving water over streets in extreme rain or a main break | 5 |
| Water as a tool | Hydrants, hoses, sprinklers, firefighting drops from aircraft | 5 |

## Design

- **One height query.** The core answers the question of ground height, material and wetness at a point. Physics, people, vehicles and plants all use that answer, so they agree.
- **One ocean function.** Wave height at a place and time is a pure function of the weather and a seed. The renderer and physics evaluate the same function, and so does every multiplayer client.
- **Layers over a base.** Marks, deformation and wetness are stored as changes over the base tile, which keeps tiles shareable and changes small to save.
- **Materials from data.** The pipeline classifies ground material from land cover data and imagery, then fixes road and beach surfaces from map data.
- **Detail by distance.** Near the camera the surface gains geometry and small objects. Far away it is a height tile and a colour.

## References

| Topic | Source |
| --- | --- |
| Terrain detail levels | [Strugar, continuous distance-dependent level of detail](https://github.com/fstrugar/CDLOD); [Losasso and Hoppe, geometry clipmaps](https://hhoppe.com/proj/geomclipmap/) |
| Ocean waves | [Tessendorf, Simulating Ocean Water](https://jtessen.people.clemson.edu/reports/papers_files/coursenotes2004.pdf) |
| Boats and floating bodies | [Kerner, Water interaction model for boats in video games](https://www.gamedeveloper.com/programming/water-interaction-model-for-boats-in-video-games-part-2) |
| Placing small objects on terrain | [van Muijden, GPU-based procedural placement in Horizon Zero Dawn](https://www.guerrilla-games.com/read/gpu-based-procedural-placement-in-horizon-zero-dawn) |

## Realism and customisation

Defaults follow the real coast: real tide times, wave heights typical of Santa Monica Bay, sea water at 1,025 kg/m³. The rule set can scale wave height, fix the tide, change water density, and switch marks and deformation on or off.

## Edge cases

- Height data and coastline data disagree by a few metres in places, so the pipeline snaps the shoreline to the height data.
- Where a tunnel passes under terrain, the surface above must stay solid and the opening must not leak water or light.
- The camera crossing the water surface switches fog, sound and lighting in one frame without a visible seam.
- Slopes too steep to walk make the character slide; slopes too steep for a height surface use cliff meshes.
- Tide height changes what the pier pilings and rocks expose, and collision follows it.
- Fast aircraft can outrun terrain loading, so a coarse height tile is always in memory for collision.
- Deformation near a tile edge must match on both sides.

## Decisions

- **Digging.** Marks, craters, ruts and piles everywhere; digging with tools on soft ground such as sand and soil. Free reshaping of terrain is not planned, because it breaks tile sharing and navigation.
- **Surfing.** A full activity with its own controls, in phase 5 with the other activities. Rideable waves are simulated from phase 4.
