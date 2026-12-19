# Open World Earth: weather, sky, climate and time
_Mirrored from the plan document at https://claude.ai/artifact/Fic9KnuPJhNGYTyDQ6sNcg on 2026-12-18. The Claude Doc is the source; edit it there and re-export._

Time, sky and weather form one model that every other system reads: the date sets the sun and season, the season and location set the climate, the climate drives the weather, and the weather changes grip, visibility, behaviour, fire and sound. This document is one part of the [architecture and roadmap](architecture-and-roadmap.md).

## Features

| Feature | Sub-features | Phase |
| --- | --- | --- |
| Clock and calendar | Date, time, time zone, daylight saving, adjustable speed, pause and skip | 1 |
| Sun and moon | True positions for the date and place, moon phases, eclipses when they occur | 1 |
| Stars and planets | Night sky from a star catalogue, light pollution over the city | 2 |
| Atmosphere | Sky colour, sunsets, haze, the same model from the ground and from space | 1 |
| Clouds | Layered volumetric clouds by type and cover, cloud shadows on the ground | 2 |
| Weather states | Clear, partly cloudy, overcast, marine layer, fog, drizzle, rain, storm, heat wave, Santa Ana wind | 4 |
| Transitions | Fronts that move across the map; weather that builds and clears gradually | 4 |
| Wind | A wind field with gusts, shaped by hills and buildings, read by plants, flight, fire, waves and sound | 4 |
| Rain | Falling rain, splashes, wet surfaces, puddles, runoff | 4 |
| Lightning and thunder | Strikes, flashes, thunder delayed by distance, strike damage as a rare event | 4 |
| Temperature and humidity | Daily cycle by season and distance from the coast, felt by people, plants and fire | 4 |
| Seasons | Day length, plant growth and flowering, tourist numbers, sea temperature | 4 |
| Smoke and air quality | Smoke plumes that follow the wind, haze, ash fall | 5 |
| Forecast | An in-world forecast people react to | 4 |
| Live weather | Optional real conditions for the real place, through an adapter | 4 |

## Local character

The model includes the patterns that define this coast.

- **Marine layer.** Low cloud and fog that sits over the coast on late spring and early summer mornings and burns off by afternoon.
- **Santa Ana winds.** Hot, dry, gusty winds from the desert in autumn and winter that raise fire danger sharply.
- **Rainy season.** Most rain falls between December and March, often in a few heavy storms.
- **Coast and canyon difference.** The beach is cooler and more humid than the canyons a few kilometres inland.

## What the weather changes

| System | Effect |
| --- | --- |
| Vehicles | Wet roads reduce grip; wind pushes aircraft, boats and tall vehicles; fog cuts sight distance |
| Character | Wind affects wingsuit, parachute and jetpack; heat and cold drain stamina; rain makes surfaces slippery |
| People | Fewer on the beach in rain; umbrellas and coats appear; outdoor events are cancelled |
| Animals | Activity shifts with temperature and light; birds shelter in storms |
| Plants | Sway in wind, dry out in heat, grow after rain |
| Fire | Spread rate rises with wind, heat and low humidity |
| Ocean | Wind raises waves; storms bring swell and surge |
| Sound | Rain and wind mask sounds; thunder carries; fog deadens |
| Light | Cloud cover and haze change light level and colour for every renderer |

## Design

- **Climate tables per region.** Monthly averages and extremes for each region come from public climate records. Weather is generated from them with a seed, so a given date is repeatable.
- **One weather state, many readers.** The core holds wind, temperature, humidity, cloud, rain and visibility as fields over the map. Other systems query those fields.
- **Sky is computed, not painted.** Sun position and atmosphere are calculated, so any date, time and place on the globe looks right.
- **Weather follows the globe.** The same model supplies cloud cover for the view from space.

## References

| Topic | Source |
| --- | --- |
| Atmosphere | [Hillaire, A Scalable and Production Ready Sky and Atmosphere Rendering Technique](https://diglib.eg.org/handle/10.1111/cgf14050) |
| Clouds | [Schneider, The Real-time Volumetric Cloudscapes of Horizon Zero Dawn](https://advances.realtimerendering.com/s2015/index.html) |
| Fire and weather | [Rothermel, A mathematical model for predicting fire spread in wildland fuels](https://www.fs.usda.gov/rm/pubs_int/int_rp115.pdf) |

## Realism and customisation

The default is the real climate on the real calendar. The rule set can fix the time or weather, change the speed of time, set how often each weather state occurs, and scale wind and rain.

## Edge cases

- Skipping time must advance weather, tides, plant growth and schedules consistently, not freeze them.
- Weather stops at doors: interiors are dry and quiet, but windows show and sound the weather outside.
- Underwater, rain is heard and seen only on the surface above.
- In multiplayer every client must see the same weather, so it is generated from the server’s seed and clock.
- The globe view shows several time zones at once, so the day and night line is computed, not assumed.
- Daylight saving changes create one short and one long day each year, and schedules must handle both.

## Decisions

- **Live weather.** Off by default; the seeded climate model is the default and live conditions are opt-in.
- **Day length.** Real time by default, to match the realistic preset. Quick controls offer 6 times and 30 times speed, and the Arcade preset uses 30 times, which gives a 48-minute day.
