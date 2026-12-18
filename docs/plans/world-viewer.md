# Open World Earth: world viewer from globe to street
_Mirrored from the plan document at https://claude.ai/artifact/4DygrvCjsKXMLDbTBA56VM on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

The world viewer is one continuous camera that runs from the whole globe seen from space down to the street, built on the same tile tree and streaming rules as the game. It is a mode of the client, not a separate program. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## What is shown at each height

| Camera height | What is drawn | Open data to start | Licence |
| --- | --- | --- | --- |
| Space, whole globe | The globe with imagery, atmosphere, clouds, the day and night line, stars | NASA Blue Marble imagery, Natural Earth borders and labels | Public domain |
| Continent to region | Sharper imagery, terrain relief, country and city labels | [Copernicus DEM](https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM) at 90 m, [Sentinel-2 cloudless 2016](https://eox.at/2025/03/sentinel-2-cloudless-2024/) | Free with attribution; CC BY 4.0 |
| Metropolitan area | Terrain at 30 m, roads, place names | Copernicus DEM at 30 m, [Protomaps OpenStreetMap basemap](https://docs.protomaps.com/basemaps/downloads) | Free with attribution; ODbL |
| Neighbourhood | The game’s own terrain, buildings and roads at reduced detail | The Earth data pipeline | As the main plan |
| Street | The playable world | The Earth data pipeline | As the main plan |

The whole planet is viewable from the start. Only built regions, first Santa Monica and Pacific Palisades, can be entered and played. Areas outside them show the coarse global data.

Two licence limits apply. Sentinel-2 cloudless mosaics from 2018 onward are non-commercial unless licensed from EOX, so the plan starts with the 2016 release. The Protomaps planet file is about 120 GB and must be copied to the project’s own storage.

## Viewer features

| Feature | Description | Phase |
| --- | --- | --- |
| Globe | Orbit, tilt and zoom from space to the ground with no loading screen | 1 |
| Map mode | A flat top-down map with satellite, street and terrain layers | 2 |
| Labels and symbols | Place names, roads and points of interest that appear by zoom level | 2 |
| Minimap | A small live map in the play view, drawn by the same code | 3 |
| Search | Find a place or address and fly to it | 4 |
| Routes | Directions for walking, driving or flying, using the traffic road graph | 4 |
| Markers and measuring | Drop pins, measure distance and height | 4 |
| Enter the world | Pick a point in a built region and start playing there | 3 |
| Time and state | Change the time of day, season, weather or world state, such as before or after the fire | 4 |
| Other players | See players and events on the map | 6 |

## Design

- **A round Earth from the first commit.** `ow-geo` uses the real ellipsoid and 64-bit coordinates, and the floating origin keeps them exact at any height. The local play area is a small flat frame on that surface.
- **One tile tree.** The globe is the root of the same quadtree the game streams. The pixel-error rule from the main plan picks the detail at every height, so zooming is only a camera move.
- **Rendering needs at planet scale.** The render port adds three requirements: depth precision across metres to thousands of kilometres, culling of tiles beyond the horizon, and atmosphere seen from outside as well as inside.
- **Map mode is data and rules.** The core crate `ow-viewer` decides which features and labels show at each zoom. The render adapter draws them.
- **Global data stays outside the game tiles.** Global layers are served as separate tile sets through the geodata port, so a paid source such as Google Photorealistic 3D Tiles can replace any layer.
- **Web tier.** Browsers get the same viewer with smaller budgets. The globe and map mode are light enough to run well there.

## Decisions

- **Hosting.** Global tiles sit in the same object storage and delivery network as the game tiles, described in the Earth data pipeline plan.
- **Unbuilt areas.** The player can fly over unbuilt areas at coarse detail. People, traffic, interiors and ground play exist only in built regions, and the map shows the boundary.
- **Standalone viewer.** Not a goal for now. The viewer is a mode of the client, and its separation in `ow-viewer` keeps an embeddable version possible later.
